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
    uint64 internal constant ISSUED_MS = 1_795_697_435_375;
    bytes32 internal constant MEASUREMENT = 0xa475fc3f0e27ac5d40c609affa125d9fdcb8023048b2c6ac58f13613da33e7bc;
    address internal constant SIGNER = 0xAC22812942f5768B830E02D0E232861E41b12742;

    /// @dev The generation document of a debug enclave of the same EIF: PCR0, PCR1 and PCR2 are zeros
    /// (`init --document` with `nitro-cli run-enclave --debug-mode`).
    string internal constant DEBUG_GENERATION = "../crates/nitro/tests/data/nitro-debug-generation.cbor";
    uint64 internal constant DEBUG_ISSUED_MS = 1_795_697_444_359;
    address internal constant DEBUG_SIGNER = 0x033bc28F4B539F03eEfCF5C866929414220BEa8A;
    /// @dev The measurement of every debug enclave: `nitroMeasurement` of three zero PCRs.
    bytes32 internal constant DEBUG_MEASUREMENT = 0x32eb126dc2f652c267e5be3d6cfaf673791c8941a7c48b330033f0d8e8ce1e7e;

    /// @dev A document of protocol 2, with 64 bytes of report data (a key binding and a challenge):
    /// `NitroDocument.parse` reads it, and registration refuses it, as it is no key document.
    string internal constant HELLO = "../crates/nitro/tests/data/nitro-hello.cbor";

    /// @dev The kind of a key document's report data.
    uint8 internal constant KEY_DOCUMENT = 1;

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
