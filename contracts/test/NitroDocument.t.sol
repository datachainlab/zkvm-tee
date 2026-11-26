// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Test} from "forge-std/Test.sol";
import {NitroDocument} from "../src/libraries/NitroDocument.sol";
import {ZkvmTeeRegistrarRegistry} from "../src/ZkvmTeeRegistrarRegistry.sol";
import {Fixtures, NitroDocumentHarness} from "./utils/Fixtures.sol";
import {NitroDocumentBuilder as Builder} from "./utils/NitroDocumentBuilder.sol";

contract NitroDocumentTest is Test {
    NitroDocumentHarness private harness;
    ZkvmTeeRegistrarRegistry private registry;

    function setUp() public {
        harness = new NitroDocumentHarness();
        registry = new ZkvmTeeRegistrarRegistry(address(this), 1);
    }

    function test_ReadsZkvmTeeOwnDocuments() public view {
        NitroDocument.Evidence memory evidence = harness.parse(Fixtures.read(Fixtures.GENERATION));
        assertEq(evidence.timestampMs, Fixtures.ISSUED_MS);
        assertEq(registry.nitroMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2), Fixtures.MEASUREMENT);
        assertEq(evidence.kind, Fixtures.KEY_DOCUMENT);
        assertEq(evidence.signer, Fixtures.SIGNER);
    }

    function test_ReadsDocumentsOfProtocol2() public view {
        // Their report data is 64 bytes, a key binding and a challenge, whose first byte is no kind of
        // zkvm-tee's, so the registry refuses them.
        NitroDocument.Evidence memory evidence = harness.parse(Fixtures.read(Fixtures.HELLO));
        assertEq(abi.encode(evidence.kind, evidence.signer), abi.encode(uint8(0xbe), address(0)));
    }

    function test_IgnoresOtherPcrs() public view {
        // A locked user PCR, such as PCR16, changes nothing that zkvm-tee reads.
        Builder.Payload memory fields = _valid();
        fields.pcr16 = Fixtures.pcr(16);
        assertEq(
            abi.encode(harness.parse(Builder.document(fields))), abi.encode(harness.parse(Builder.document(_valid())))
        );
    }

    function test_AcceptsTheCoseTag() public view {
        bytes memory tagged = abi.encodePacked(hex"d2", Fixtures.read(Fixtures.GENERATION));
        assertEq(harness.parse(tagged).timestampMs, Fixtures.ISSUED_MS);
    }

    function test_AcceptsDefiniteLengthsAndUnknownFields() public view {
        bytes[] memory entries = Builder.entries(_valid());
        assertEq(harness.parse(Builder.cose(Builder.map(entries, false))).timestampMs, 1);
        bytes[] memory extended = new bytes[](10);
        for (uint256 i; i < 9; ++i) {
            extended[i] = entries[i];
        }
        // A field the NSM may add later: [{"k": 1}].
        extended[9] = abi.encodePacked(
            Builder.text("extra"), Builder.header(4, 1), Builder.header(5, 1), Builder.text("k"), Builder.header(0, 1)
        );
        assertEq(harness.parse(Builder.cose(Builder.map(extended, true))).timestampMs, 1);
    }

    function test_RejectsBrokenEnvelopes() public {
        bytes memory document = Fixtures.read(Fixtures.GENERATION);
        _rejects(_prefix(document, document.length - 1), NitroDocument.Reason.TruncatedString);
        _rejects(abi.encodePacked(document, hex"00"), NitroDocument.Reason.BytesAfterDocument);
        // Another tag, an array of three, {1: -36} for the protected header, and an empty array
        // for the unprotected header.
        _rejects(abi.encodePacked(hex"d1", document), NitroDocument.Reason.NotNsmEnvelope);
        _rejects(_patch(document, 0, 0x83), NitroDocument.Reason.NotNsmEnvelope);
        _rejects(_patch(document, 5, 0x23), NitroDocument.Reason.NotNsmEnvelope);
        _rejects(_patch(document, 6, 0x80), NitroDocument.Reason.NotNsmEnvelope);
        // The same CBOR in another envelope than the NSM's: the tag 18 in two bytes, the protected
        // header in a string with a one-byte length, and something in the unprotected header,
        // which is not signed.
        _rejects(abi.encodePacked(hex"d812", document), NitroDocument.Reason.NotNsmEnvelope);
        bytes memory payload = Builder.payload(_valid());
        _rejects(
            abi.encodePacked(hex"84", hex"5804a1013822", hex"a0", Builder.bstr(payload), Builder.bstr(new bytes(96))),
            NitroDocument.Reason.NotNsmEnvelope
        );
        _rejects(
            abi.encodePacked(
                hex"84", Builder.bstr(hex"a1013822"), hex"a10101", Builder.bstr(payload), Builder.bstr(new bytes(96))
            ),
            NitroDocument.Reason.NotNsmEnvelope
        );
        // The payload or the signature with its length in more bytes than needed, or of an
        // indefinite length, are the same CBOR too.
        bytes memory envelope = hex"8444a1013822a0";
        bytes memory signature = Builder.bstr(new bytes(96));
        _rejects(
            abi.encodePacked(envelope, hex"5a", uint32(payload.length), payload, signature),
            NitroDocument.Reason.NotNsmEnvelope
        );
        _rejects(
            abi.encodePacked(envelope, Builder.bstr(payload), hex"590060", new bytes(96)),
            NitroDocument.Reason.NotNsmEnvelope
        );
        _rejects(
            abi.encodePacked(envelope, hex"5f", Builder.bstr(payload), hex"ff", signature),
            NitroDocument.Reason.ReservedArgument
        );
        _rejects(
            abi.encodePacked(envelope, Builder.bstr(payload), hex"5f", signature, hex"ff"),
            NitroDocument.Reason.ReservedArgument
        );
        // `contracts/integration` expects these reasons by their numbers.
        assertEq(uint8(NitroDocument.Reason.NotNsmEnvelope), 1);
        assertEq(uint8(NitroDocument.Reason.ReservedArgument), 28);
        _rejects(hex"d2", NitroDocument.Reason.NotNsmEnvelope);
        _rejects(
            abi.encodePacked(
                hex"84", Builder.bstr(hex"a1013822"), hex"a0", Builder.bstr(payload), Builder.bstr(new bytes(95))
            ),
            NitroDocument.Reason.SignatureLength
        );
    }

    function test_RejectsPayloadsZkvmTeeCannotRead() public {
        Builder.Payload memory fields = _valid();
        fields.userData = "";
        _rejects(Builder.document(fields), NitroDocument.Reason.NoUserData);
        // `contracts/integration` expects this reason by its number.
        assertEq(uint8(NitroDocument.Reason.NoUserData), 24);
        // The kind is the first byte of the report data, and the signer the 20 bytes after it when
        // there are 21; neither `public_key` nor `nonce` is read.
        fields.publicKey = abi.encodePacked(Fixtures.SIGNER);
        fields.nonce = abi.encodePacked(bytes32(uint256(0x42)));
        address other = makeAddr("other");
        fields.userData = Fixtures.keyReportData(other);
        NitroDocument.Evidence memory evidence = harness.parse(Builder.document(fields));
        assertEq(abi.encode(evidence.kind, evidence.signer), abi.encode(Fixtures.KEY_DOCUMENT, other));
        fields.userData = abi.encodePacked(Fixtures.keyReportData(other), uint8(0));
        evidence = harness.parse(Builder.document(fields));
        assertEq(abi.encode(evidence.kind, evidence.signer), abi.encode(Fixtures.KEY_DOCUMENT, address(0)));
        // `public_key` has the form that `zkvm_tee_nitro::document` takes: null, or 1 to 1024 bytes.
        bytes[] memory entries = Builder.entries(_valid());
        bytes[2] memory badKeys = [bytes(hex"40"), Builder.bstr(new bytes(1025))];
        for (uint256 i; i < badKeys.length; ++i) {
            entries[6] = abi.encodePacked(Builder.text("public_key"), badKeys[i]);
            _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.ByteStringLength);
        }
        entries[6] = abi.encodePacked(Builder.text("public_key"), Builder.text("key"));
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.NotByteString);

        fields = _valid();
        fields.timestampMs = 0;
        _rejects(Builder.document(fields), NitroDocument.Reason.TimestampNotPositive);
        fields = _valid();
        fields.pcr2 = new bytes(47);
        _rejects(Builder.document(fields), NitroDocument.Reason.PcrLength);

        entries = Builder.entries(_valid());
        entries[1] = abi.encodePacked(Builder.text("digest"), Builder.text("SHA256"));
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.DigestNotSha384);
        entries = Builder.entries(_valid());
        entries[1] = entries[8];
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.FieldTwice);
        entries = Builder.entries(_valid());
        entries[3] = abi.encodePacked(
            Builder.text("pcrs"),
            Builder.header(5, 2),
            Builder.header(0, 0),
            Builder.bstr(Fixtures.pcr(1)),
            Builder.header(0, 1),
            Builder.bstr(Fixtures.pcr(2))
        );
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.MissingPcr);
        entries = Builder.entries(_valid());
        entries[3] = abi.encodePacked(
            Builder.text("pcrs"), Builder.header(5, 1), Builder.header(0, 32), Builder.bstr(Fixtures.pcr(1))
        );
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.PcrIndex);
        entries = Builder.entries(_valid());
        entries[5] = abi.encodePacked(Builder.text("cabundle"), Builder.header(4, 0));
        _rejects(Builder.cose(Builder.map(entries, true)), NitroDocument.Reason.EmptyCabundle);
    }

    function _valid() private pure returns (Builder.Payload memory) {
        return Fixtures.payload(Fixtures.SIGNER, 1);
    }

    function _rejects(bytes memory document, NitroDocument.Reason reason) private {
        vm.expectRevert(abi.encodeWithSelector(NitroDocument.MalformedDocument.selector, reason));
        harness.parse(document);
    }

    function _prefix(bytes memory data, uint256 length) private pure returns (bytes memory out) {
        out = new bytes(length);
        for (uint256 i; i < length; ++i) {
            out[i] = data[i];
        }
    }

    function _patch(bytes memory data, uint256 index, bytes1 value) private pure returns (bytes memory out) {
        out = _prefix(data, data.length);
        out[index] = value;
    }
}
