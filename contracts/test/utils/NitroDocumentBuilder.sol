// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

/// @dev Nitro attestation documents for tests: the form of an NSM document, any payload, and a
/// signature of zeros. The registry does not check signatures; registrars do, offchain.
library NitroDocumentBuilder {
    struct Payload {
        uint64 timestampMs;
        bytes pcr0;
        bytes pcr1;
        bytes pcr2;
        /// @dev PCR16, which a document carries once the enclave has locked it; empty for none.
        bytes pcr16;
        /// @dev Empty for `null`.
        bytes publicKey;
        /// @dev Empty for `null`.
        bytes userData;
        /// @dev Empty for `null`.
        bytes nonce;
    }

    function document(Payload memory fields) internal pure returns (bytes memory) {
        return cose(payload(fields));
    }

    /// @dev `[protected {1: -35}, unprotected {}, payload, 96 zero bytes]`, untagged, as the NSM writes it.
    function cose(bytes memory payloadBytes) internal pure returns (bytes memory) {
        return abi.encodePacked(hex"84", bstr(hex"a1013822"), hex"a0", bstr(payloadBytes), bstr(new bytes(96)));
    }

    /// @dev The payload as the NSM writes it: an indefinite-length map.
    function payload(Payload memory fields) internal pure returns (bytes memory) {
        return map(entries(fields), true);
    }

    /// @dev The encoded key-value entries of a payload, in the NSM's order.
    function entries(Payload memory fields) internal pure returns (bytes[] memory list) {
        list = new bytes[](9);
        list[0] = abi.encodePacked(text("module_id"), text("i-0123456789abcdef0-enc0123456789abcdef"));
        list[1] = abi.encodePacked(text("digest"), text("SHA384"));
        list[2] = abi.encodePacked(text("timestamp"), header(0, fields.timestampMs));
        list[3] = abi.encodePacked(
            text("pcrs"),
            header(5, fields.pcr16.length == 0 ? 3 : 4),
            header(0, 0),
            bstr(fields.pcr0),
            header(0, 1),
            bstr(fields.pcr1),
            header(0, 2),
            bstr(fields.pcr2),
            fields.pcr16.length == 0 ? bytes("") : abi.encodePacked(header(0, 16), bstr(fields.pcr16))
        );
        list[4] = abi.encodePacked(text("certificate"), bstr(hex"30"));
        list[5] = abi.encodePacked(text("cabundle"), header(4, 1), bstr(hex"30"));
        list[6] = abi.encodePacked(text("public_key"), optional(fields.publicKey));
        list[7] = abi.encodePacked(text("user_data"), optional(fields.userData));
        list[8] = abi.encodePacked(text("nonce"), optional(fields.nonce));
    }

    /// @dev A map of encoded entries, of indefinite or definite length.
    function map(bytes[] memory list, bool indefinite) internal pure returns (bytes memory out) {
        out = indefinite ? bytes(hex"bf") : header(5, list.length);
        for (uint256 i; i < list.length; ++i) {
            out = abi.encodePacked(out, list[i]);
        }
        if (indefinite) out = abi.encodePacked(out, hex"ff");
    }

    function header(uint8 major, uint256 value) internal pure returns (bytes memory) {
        uint8 kind = major << 5;
        if (value < 24) return abi.encodePacked(kind | uint8(value));
        if (value <= type(uint8).max) return abi.encodePacked(kind | 24, uint8(value));
        if (value <= type(uint16).max) return abi.encodePacked(kind | 25, uint16(value));
        if (value <= type(uint32).max) return abi.encodePacked(kind | 26, uint32(value));
        return abi.encodePacked(kind | 27, uint64(value));
    }

    function bstr(bytes memory value) internal pure returns (bytes memory) {
        return abi.encodePacked(header(2, value.length), value);
    }

    function text(string memory value) internal pure returns (bytes memory) {
        return abi.encodePacked(header(3, bytes(value).length), value);
    }

    function optional(bytes memory value) internal pure returns (bytes memory) {
        return value.length == 0 ? bytes(hex"f6") : bstr(value);
    }
}
