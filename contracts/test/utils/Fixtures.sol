// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Vm} from "forge-std/Vm.sol";
import {NitroDocument} from "../../src/libraries/NitroDocument.sol";
import {NitroDocumentBuilder} from "./NitroDocumentBuilder.sol";

/// @dev Calls `NitroDocument.parse` with calldata.
contract NitroDocumentHarness {
    function parse(bytes calldata document) external pure returns (NitroDocument.Evidence memory) {
        return NitroDocument.parse(document);
    }
}

/// @dev zkvm-tee's own Nitro documents (crates/nitro/tests/data) and the values Rust reads from
/// them.
library Fixtures {
    Vm private constant VM = Vm(address(uint160(uint256(keccak256("hevm cheat code")))));

    /// @dev The generation document of an enclave (`init --document`), and the values Rust reads
    /// from it (`crates/nitro/tests/enclave_documents.rs`).
    string internal constant GENERATION = "../crates/nitro/tests/data/nitro-generation.cbor";
    uint64 internal constant ISSUED_MS = 1_795_784_360_890;
    bytes32 internal constant MEASUREMENT = 0x981f743a6964afc1fa2a0b66992113411afe7406c82a7ca3d793adc359e3c84b;
    address internal constant SIGNER = 0xA416c7f667Da77be90357B1E41c2a5F0496E12fc;

    /// @dev The generation document of a debug enclave of the same EIF: PCR0, PCR1 and PCR2 are zeros
    /// (`init --document` with `nitro-cli run-enclave --debug-mode`).
    string internal constant DEBUG_GENERATION = "../crates/nitro/tests/data/nitro-debug-generation.cbor";
    uint64 internal constant DEBUG_ISSUED_MS = 1_795_784_370_036;
    address internal constant DEBUG_SIGNER = 0xD8c2309a592a4362cf0e655951Ad143b92BBC7a4;
    /// @dev The measurement of every debug enclave: `nitroMeasurement` of three zero PCRs.
    bytes32 internal constant DEBUG_MEASUREMENT = 0x32eb126dc2f652c267e5be3d6cfaf673791c8941a7c48b330033f0d8e8ce1e7e;

    /// @dev The generation document of a key that its enclave sealed with AWS KMS (`init --kms`),
    /// a sealed key's document, of an enclave of another build, and the values Rust reads from it
    /// (`crates/nitro/tests/enclave_documents.rs`).
    string internal constant SEALED_GENERATION = "../crates/nitro/tests/data/nitro-sealed-generation.cbor";
    uint64 internal constant SEALED_ISSUED_MS = 1_795_789_913_169;
    bytes32 internal constant SEALED_MEASUREMENT = 0xf965b28b640c547dc82a619b8ab089420feb37c46cce4a4ff25028dd73c35bc4;
    address internal constant SEALED_SIGNER = 0x94DD48f9CB0a038c898bceD53296258b88Dbf276;

    /// @dev A document of protocol 2, with 64 bytes of report data (a key binding and a challenge):
    /// `NitroDocument.parse` reads it, and registration refuses it, as it is no key document.
    string internal constant HELLO = "../crates/nitro/tests/data/nitro-hello.cbor";

    /// @dev The kinds of the report data of a key document and of a sealed key's document.
    uint8 internal constant KEY_DOCUMENT = 1;
    uint8 internal constant SEALED_KEY_DOCUMENT = 2;

    function read(string memory path) internal view returns (bytes memory) {
        return VM.readFileBinary(path);
    }

    function pcr(uint8 fill) internal pure returns (bytes memory value) {
        value = new bytes(48);
        for (uint256 i; i < 48; ++i) {
            value[i] = bytes1(fill);
        }
    }

    /// @dev The report data of a key document of `signer`: its kind, then the address.
    function keyReportData(address signer) internal pure returns (bytes memory) {
        return abi.encodePacked(KEY_DOCUMENT, signer);
    }

    /// @dev The report data of a sealed key's document of `signer`: its kind, then the address.
    function sealedKeyReportData(address signer) internal pure returns (bytes memory) {
        return abi.encodePacked(SEALED_KEY_DOCUMENT, signer);
    }

    /// @dev A synthetic key document of `signer`, with PCRs filled with 1, 2 and 3.
    function payload(address signer, uint64 issuedMs) internal pure returns (NitroDocumentBuilder.Payload memory) {
        return NitroDocumentBuilder.Payload({
            timestampMs: issuedMs,
            pcr0: pcr(1),
            pcr1: pcr(2),
            pcr2: pcr(3),
            pcr16: "",
            publicKey: "",
            userData: keyReportData(signer),
            nonce: ""
        });
    }

    /// @dev A payload to change and build again: the signer, issue time and PCR0–2 of the key
    /// document `evidence` was read from, and `payload`'s other fields, certificates among them.
    /// Its signature of zeros suits a registrar registry, which trusts its registrar for the
    /// document's signature; a nitro-validator registry checks the signature too.
    function payloadOf(NitroDocument.Evidence memory evidence)
        internal
        pure
        returns (NitroDocumentBuilder.Payload memory fields)
    {
        fields = payload(evidence.signer, evidence.timestampMs);
        (fields.pcr0, fields.pcr1, fields.pcr2) = (evidence.pcr0, evidence.pcr1, evidence.pcr2);
    }
}
