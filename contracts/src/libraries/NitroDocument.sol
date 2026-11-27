// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {SafeCast} from "openzeppelin-contracts/contracts/utils/math/SafeCast.sol";

/// @dev Parses Nitro attestation fields without authenticating the signature or certificate chain.
/// The registry's authentication mechanism must establish their validity before using these fields.
///
/// A document is `COSE_Sign1` in the envelope that the NSM writes and AWS specifies, under an
/// optional tag 18: `[{1: -35}, {}, payload, signature]` (ES384, nothing in the unprotected
/// header), encoded `84 44 a1 01 38 22 a0` up to the payload, then the payload and a 96-byte
/// signature as byte strings whose lengths take the fewest bytes. Only the protected header and
/// the payload are signed; with the rest fixed too, a document has one encoding besides its tag,
/// and base/nitro-validator finds the signed payload at the same offset. The payload map is read field by
/// field for the fields that `zkvm_tee_nitro::document` and `zkvm_tee_nitro::evidence` read:
/// `user_data` is the report data, its kind, one byte, then the kind's values, and PCR0, PCR1 and
/// PCR2 are present; other PCRs, `public_key` and `nonce` are checked for their form only. Maps and
/// arrays may have an indefinite length, as the NSM's payload map does; strings may not. The Rust
/// reader takes some encodings that the NSM does not write and this one refuses, and the reverse;
/// on a document that both take, they read the same values.
// A document counts only whole, so the parser reverts at its first fault, in a loop or not.
// forge-lint: disable-next-item(require-revert-in-loop)
library NitroDocument {
    /// @dev zkvm-tee's reading of a document.
    struct Evidence {
        /// @dev Issue time from the NSM, Unix milliseconds.
        uint64 timestampMs;
        /// @dev PCR0 (enclave image), PCR1 (kernel and bootstrap) and PCR2 (application), 48 bytes each.
        bytes pcr0;
        bytes pcr1;
        bytes pcr2;
        /// @dev The kind of the report data, `user_data`: its first byte.
        uint8 kind;
        /// @dev The 20 bytes after the kind when the report data is 21 bytes, as the signer of a
        /// key document or of a sealed key's document; zero otherwise.
        address signer;
    }

    /// @dev Largest document accepted. NSM documents are a few KiB.
    uint256 internal constant MAX_DOCUMENT = 16 << 10;

    /// @dev Not a document that zkvm-tee accepts; `reason` is the first rule it breaks.
    error MalformedDocument(Reason reason);

    /// @dev The rules a document can break. `parse` does not check them in this order.
    enum Reason {
        TooLarge, // more than 16 KiB
        NotNsmEnvelope, // not the NSM's: `84 44 a1 01 38 22 a0` after an optional `d2`, lengths in the fewest bytes
        SignatureLength, // not 96 bytes
        BytesAfterDocument,
        PayloadNotMap,
        BytesAfterPayload,
        DigestNotSha384, // `digest` is missing or not SHA384
        NoModuleId,
        NoTimestamp,
        NoPcrs,
        NoCertificate,
        NoCabundle,
        EmptyModuleId,
        TimestampNotPositive,
        EmptyCertificate,
        PcrsNotMap,
        PcrIndex, // not an integer below 32
        PcrTwice,
        PcrLength, // not 48 bytes
        CabundleNotArray,
        CabundleTooLong, // more than 8 certificates
        EmptyCabundleCertificate,
        EmptyCabundle,
        ByteStringLength, // `public_key`, `user_data` or `nonce` is empty or too long
        NoUserData, // no report data: `user_data` is absent or null
        MissingPcr, // PCR0, PCR1 or PCR2 is missing
        FieldTwice, // a payload field appears twice
        TruncatedItem,
        ReservedArgument, // an indefinite-length string, or a reserved argument
        TruncatedArgument,
        NotByteString,
        NotTextString,
        TruncatedString,
        TruncatedContainer,
        TooDeep // nested more than 16 levels
    }

    uint256 private constant MAX_BUNDLE = 8;
    uint256 private constant MAX_PUBLIC_KEY = 1024;
    uint256 private constant MAX_USER_DATA = 512;
    uint256 private constant MAX_NONCE = 512;
    uint256 private constant PCR_LENGTH = 48;
    uint256 private constant SIGNATURE_LENGTH = 96;
    uint256 private constant KEY_DOCUMENT_LENGTH = 21;
    /// @dev Nesting allowed in the fields that zkvm-tee does not read.
    uint256 private constant MAX_DEPTH = 16;
    /// @dev The CBOR tag of `COSE_Sign1`, which may precede a document.
    uint8 private constant COSE_SIGN1_TAG = 0xd2;
    /// @dev A document up to its payload: an array of four, the protected header `{1: -35}` in a
    /// 4-byte string, and the empty unprotected header.
    bytes7 private constant ENVELOPE = 0x8444a1013822a0;

    // CBOR major types, and the simple value `null`.
    uint256 private constant UINT = 0;
    uint256 private constant BYTES = 2;
    uint256 private constant TEXT = 3;
    uint256 private constant ARRAY = 4;
    uint256 private constant MAP = 5;
    uint256 private constant TAG = 6;
    uint256 private constant NULL = 0xf6;
    /// @dev The end of an indefinite-length map or array.
    uint256 private constant BREAK = 0xff;
    /// @dev `_header`'s argument for an indefinite-length map or array.
    uint256 private constant INDEFINITE = type(uint256).max;

    // Payload fields, by their bit in `Fields.seen`.
    uint256 private constant MODULE_ID = 0x001;
    uint256 private constant DIGEST = 0x002;
    uint256 private constant TIMESTAMP = 0x004;
    uint256 private constant PCRS = 0x008;
    uint256 private constant CERTIFICATE = 0x010;
    uint256 private constant CABUNDLE = 0x020;
    uint256 private constant PUBLIC_KEY = 0x040;
    uint256 private constant USER_DATA = 0x080;
    uint256 private constant NONCE = 0x100;

    /// @dev Where the payload fields that zkvm-tee reads lie in the document. Byte string fields
    /// are never empty, so a length of zero marks an absent (or `null`) field.
    struct Fields {
        uint256 seen;
        uint256 pcrsSeen;
        bool sha384;
        uint64 timestampMs;
        /// @dev PCR0, PCR1 and PCR2.
        uint256[3] pcrs;
        uint256 userData;
        uint256 userDataLength;
    }

    /// @dev Read `document`, or revert with `MalformedDocument` if zkvm-tee would not accept it.
    function parse(bytes calldata document) internal pure returns (Evidence memory) {
        uint256 end = document.length;
        if (end > MAX_DOCUMENT) revert MalformedDocument(Reason.TooLarge);
        uint256 offset = end != 0 && uint8(document[0]) == COSE_SIGN1_TAG ? 1 : 0;
        if (end < offset + 7 || bytes7(document[offset:offset + 7]) != ENVELOPE) {
            revert MalformedDocument(Reason.NotNsmEnvelope);
        }
        (uint256 payload, uint256 length, uint256 next) = _envelopeBytes(document, offset + 7, end);
        uint256 payloadEnd = payload + length;
        (, length, next) = _envelopeBytes(document, next, end);
        if (length != SIGNATURE_LENGTH) revert MalformedDocument(Reason.SignatureLength);
        if (next != end) revert MalformedDocument(Reason.BytesAfterDocument);
        return _evidence(document, _fields(document, payload, payloadEnd));
    }

    /// @dev The payload or the signature: a byte string whose length takes the fewest bytes, as the NSM
    /// writes it and signs the payload's. A document is at most 16 KiB, so a length takes at most two
    /// bytes.
    function _envelopeBytes(bytes calldata data, uint256 offset, uint256 end)
        private
        pure
        returns (uint256 start, uint256 length, uint256 next)
    {
        (start, length, next) = _string(data, offset, end, BYTES);
        if (start - offset != (length < 24 ? 1 : length < 256 ? 2 : 3)) {
            revert MalformedDocument(Reason.NotNsmEnvelope);
        }
    }

    function _fields(bytes calldata data, uint256 offset, uint256 end) private pure returns (Fields memory fields) {
        (uint256 major, uint256 entries, uint256 next) = _header(data, offset, end);
        if (major != MAP) revert MalformedDocument(Reason.PayloadNotMap);
        for (uint256 i = 0;; ++i) {
            bool more;
            (more, next) = _more(data, next, end, entries, i);
            if (!more) break;
            next = _field(data, next, end, fields);
        }
        if (next != end) revert MalformedDocument(Reason.BytesAfterPayload);
        if (!fields.sha384) revert MalformedDocument(Reason.DigestNotSha384);
        if (fields.seen & MODULE_ID == 0) revert MalformedDocument(Reason.NoModuleId);
        if (fields.seen & TIMESTAMP == 0) revert MalformedDocument(Reason.NoTimestamp);
        if (fields.seen & PCRS == 0) revert MalformedDocument(Reason.NoPcrs);
        if (fields.seen & CERTIFICATE == 0) revert MalformedDocument(Reason.NoCertificate);
        if (fields.seen & CABUNDLE == 0) revert MalformedDocument(Reason.NoCabundle);
    }

    function _field(bytes calldata data, uint256 offset, uint256 end, Fields memory fields)
        private
        pure
        returns (uint256 next)
    {
        uint256 start;
        uint256 length;
        (start, length, next) = _string(data, offset, end, TEXT);
        bytes32 key = keccak256(data[start:start + length]);
        if (key == keccak256("module_id")) {
            _once(fields, MODULE_ID);
            (, length, next) = _string(data, next, end, TEXT);
            if (length == 0) revert MalformedDocument(Reason.EmptyModuleId);
        } else if (key == keccak256("digest")) {
            _once(fields, DIGEST);
            (start, length, next) = _string(data, next, end, TEXT);
            fields.sha384 = keccak256(data[start:start + length]) == keccak256("SHA384");
        } else if (key == keccak256("timestamp")) {
            _once(fields, TIMESTAMP);
            uint256 major;
            uint256 value;
            (major, value, next) = _header(data, next, end);
            if (major != UINT || value == 0) revert MalformedDocument(Reason.TimestampNotPositive);
            // At most eight bytes, so it fits.
            fields.timestampMs = SafeCast.toUint64(value);
        } else if (key == keccak256("pcrs")) {
            _once(fields, PCRS);
            next = _pcrs(data, next, end, fields);
        } else if (key == keccak256("certificate")) {
            _once(fields, CERTIFICATE);
            (, length, next) = _string(data, next, end, BYTES);
            if (length == 0) revert MalformedDocument(Reason.EmptyCertificate);
        } else if (key == keccak256("cabundle")) {
            _once(fields, CABUNDLE);
            next = _cabundle(data, next, end);
        } else if (key == keccak256("public_key")) {
            // Not read, but of the type `zkvm_tee_nitro::document` accepts.
            _once(fields, PUBLIC_KEY);
            (,, next) = _optionalBytes(data, next, end, MAX_PUBLIC_KEY);
        } else if (key == keccak256("user_data")) {
            _once(fields, USER_DATA);
            (fields.userData, fields.userDataLength, next) = _optionalBytes(data, next, end, MAX_USER_DATA);
        } else if (key == keccak256("nonce")) {
            // Not read, but of the type `zkvm_tee_nitro::document` accepts.
            _once(fields, NONCE);
            (,, next) = _optionalBytes(data, next, end, MAX_NONCE);
        } else {
            // A field the NSM may add later carries nothing that zkvm-tee reads.
            next = _skip(data, next, end, MAX_DEPTH);
        }
    }

    function _pcrs(bytes calldata data, uint256 offset, uint256 end, Fields memory fields)
        private
        pure
        returns (uint256 next)
    {
        (uint256 major, uint256 entries, uint256 cursor) = _header(data, offset, end);
        if (major != MAP) revert MalformedDocument(Reason.PcrsNotMap);
        for (uint256 i = 0;; ++i) {
            bool more;
            (more, cursor) = _more(data, cursor, end, entries, i);
            if (!more) break;
            uint256 index;
            (major, index, cursor) = _header(data, cursor, end);
            if (major != UINT || index >= 32) revert MalformedDocument(Reason.PcrIndex);
            uint256 bit = 2 ** index;
            if (fields.pcrsSeen & bit != 0) revert MalformedDocument(Reason.PcrTwice);
            fields.pcrsSeen |= bit;
            uint256 start;
            uint256 length;
            (start, length, cursor) = _string(data, cursor, end, BYTES);
            if (length != PCR_LENGTH) revert MalformedDocument(Reason.PcrLength);
            if (index < 3) fields.pcrs[index] = start;
        }
        return cursor;
    }

    function _cabundle(bytes calldata data, uint256 offset, uint256 end) private pure returns (uint256 next) {
        (uint256 major, uint256 count, uint256 cursor) = _header(data, offset, end);
        if (major != ARRAY) revert MalformedDocument(Reason.CabundleNotArray);
        uint256 i = 0;
        for (;; ++i) {
            bool more;
            (more, cursor) = _more(data, cursor, end, count, i);
            if (!more) break;
            if (i >= MAX_BUNDLE) revert MalformedDocument(Reason.CabundleTooLong);
            uint256 length;
            (, length, cursor) = _string(data, cursor, end, BYTES);
            if (length == 0) revert MalformedDocument(Reason.EmptyCabundleCertificate);
        }
        if (i == 0) revert MalformedDocument(Reason.EmptyCabundle);
        return cursor;
    }

    /// @dev `null`, or a byte string of 1 to `max` bytes.
    function _optionalBytes(bytes calldata data, uint256 offset, uint256 end, uint256 max)
        private
        pure
        returns (uint256 start, uint256 length, uint256 next)
    {
        if (offset < end && uint8(data[offset]) == NULL) return (0, 0, offset + 1);
        (start, length, next) = _string(data, offset, end, BYTES);
        if (length == 0 || length > max) revert MalformedDocument(Reason.ByteStringLength);
    }

    /// @dev Apply zkvm-tee's rules to the fields and copy out what the registry needs.
    function _evidence(bytes calldata data, Fields memory fields) private pure returns (Evidence memory evidence) {
        uint256 start = fields.userData;
        if (fields.userDataLength == 0) revert MalformedDocument(Reason.NoUserData);
        evidence.kind = uint8(data[start]);
        if (fields.userDataLength == KEY_DOCUMENT_LENGTH) {
            evidence.signer = address(bytes20(data[start + 1:start + KEY_DOCUMENT_LENGTH]));
        }
        if (fields.pcrsSeen & 7 != 7) revert MalformedDocument(Reason.MissingPcr);
        evidence.timestampMs = fields.timestampMs;
        evidence.pcr0 = data[fields.pcrs[0]:fields.pcrs[0] + PCR_LENGTH];
        evidence.pcr1 = data[fields.pcrs[1]:fields.pcrs[1] + PCR_LENGTH];
        evidence.pcr2 = data[fields.pcrs[2]:fields.pcrs[2] + PCR_LENGTH];
    }

    function _once(Fields memory fields, uint256 field) private pure {
        if (fields.seen & field != 0) revert MalformedDocument(Reason.FieldTwice);
        fields.seen |= field;
    }

    /// @dev The major type and argument of the item at `offset`, and where its content starts. The
    /// argument of an indefinite-length map or array is `INDEFINITE`.
    function _header(bytes calldata data, uint256 offset, uint256 end)
        private
        pure
        returns (uint256 major, uint256 value, uint256 next)
    {
        if (offset >= end) revert MalformedDocument(Reason.TruncatedItem);
        uint256 initial = uint8(data[offset]);
        major = initial >> 5;
        value = initial & 0x1f;
        next = offset + 1;
        if (value < 24) return (major, value, next);
        if (value == 31 && (major == ARRAY || major == MAP)) return (major, INDEFINITE, next);
        if (value > 27) revert MalformedDocument(Reason.ReservedArgument);
        uint256 size = 2 ** (value - 24);
        if (size > end - next) revert MalformedDocument(Reason.TruncatedArgument);
        value = 0;
        for (uint256 i; i < size; ++i) {
            value = (value << 8) | uint8(data[next + i]);
        }
        next += size;
    }

    /// @dev A byte or text string: where its content starts, its length, and where it ends.
    function _string(bytes calldata data, uint256 offset, uint256 end, uint256 expected)
        private
        pure
        returns (uint256 start, uint256 length, uint256 next)
    {
        uint256 major;
        (major, length, start) = _header(data, offset, end);
        if (major != expected) {
            revert MalformedDocument(expected == BYTES ? Reason.NotByteString : Reason.NotTextString);
        }
        if (length > end - start) revert MalformedDocument(Reason.TruncatedString);
        next = start + length;
    }

    /// @dev Whether the `i`th entry of a map or array of `count` entries starts at `offset`. After the
    /// last entry of an indefinite-length container, `next` is past its break.
    function _more(bytes calldata data, uint256 offset, uint256 end, uint256 count, uint256 i)
        private
        pure
        returns (bool more, uint256 next)
    {
        if (count != INDEFINITE) return (i < count, offset);
        if (offset >= end) revert MalformedDocument(Reason.TruncatedContainer);
        if (uint8(data[offset]) == BREAK) return (false, offset + 1);
        return (true, offset);
    }

    /// @dev Where the item at `offset` ends.
    function _skip(bytes calldata data, uint256 offset, uint256 end, uint256 depth)
        private
        pure
        returns (uint256 next)
    {
        uint256 major;
        uint256 value;
        (major, value, next) = _header(data, offset, end);
        if (major == BYTES || major == TEXT) {
            if (value > end - next) revert MalformedDocument(Reason.TruncatedString);
            next += value;
        } else if (major == ARRAY || major == MAP || major == TAG) {
            if (depth == 0) revert MalformedDocument(Reason.TooDeep);
            // A tag's argument is its number; one item follows.
            uint256 count = major == TAG ? 1 : value;
            for (uint256 i = 0;; ++i) {
                bool more;
                (more, next) = _more(data, next, end, count, i);
                if (!more) break;
                next = _skip(data, next, end, depth - 1);
                if (major == MAP) next = _skip(data, next, end, depth - 1);
            }
        }
    }
}
