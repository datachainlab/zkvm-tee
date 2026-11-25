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
    uint64 internal constant ISSUED_MS = 1_795_057_430_928;
    bytes32 internal constant MEASUREMENT = 0xe798a33cc88d75e07a4d5ca153c0e946e6f9c4535e423f1123514ffe23b35775;
    address internal constant SIGNER = 0x1e8B0bA67e954bc30A3B0307B6410B52168A487a;

    /// @dev The generation document of a debug enclave of the same EIF: PCR0, PCR1 and PCR2 are zeros
    /// (`init --document` with `nitro-cli run-enclave --debug-mode`).
    string internal constant DEBUG_GENERATION = "../crates/nitro/tests/data/nitro-debug-generation.cbor";
    uint64 internal constant DEBUG_ISSUED_MS = 1_795_057_438_999;
    address internal constant DEBUG_SIGNER = 0x0dd867300992E690798146986751453561A8dE25;
    /// @dev The measurement of every debug enclave: `nitroMeasurement` of three zero PCRs.
    bytes32 internal constant DEBUG_MEASUREMENT = 0x32eb126dc2f652c267e5be3d6cfaf673791c8941a7c48b330033f0d8e8ce1e7e;

    /// @dev A document of protocol 2, with 64 bytes of report data (a key binding and a challenge),
    /// which zkvm-tee refuses.
    string internal constant HELLO = "../crates/nitro/tests/data/nitro-hello.cbor";

    /// @dev The report data of a key document.
    bytes32 internal constant KEY_DOCUMENT = keccak256("zkvm-tee.key-document.v1");

    function read(string memory path) internal view returns (bytes memory) {
        return VM.readFileBinary(path);
    }

    function pcr(uint8 fill) internal pure returns (bytes memory value) {
        value = new bytes(48);
        for (uint256 i; i < 48; ++i) {
            value[i] = bytes1(fill);
        }
    }

    /// @dev A synthetic key document of `signer`, with PCRs filled with 1, 2 and 3.
    function payload(address signer, uint64 issuedMs) internal pure returns (NitroDocumentBuilder.Payload memory) {
        return NitroDocumentBuilder.Payload({
            timestampMs: issuedMs,
            pcr0: pcr(1),
            pcr1: pcr(2),
            pcr2: pcr(3),
            pcr16: "",
            publicKey: abi.encodePacked(signer),
            userData: abi.encodePacked(KEY_DOCUMENT),
            nonce: ""
        });
    }

    /// @dev The payload `evidence` was read from, to change and build again (with a signature of zeros,
    /// which the registry does not check).
    function payloadOf(NitroDocument.Evidence memory evidence)
        internal
        pure
        returns (NitroDocumentBuilder.Payload memory)
    {
        return NitroDocumentBuilder.Payload({
            timestampMs: evidence.timestampMs,
            pcr0: evidence.pcr0,
            pcr1: evidence.pcr1,
            pcr2: evidence.pcr2,
            pcr16: "",
            publicKey: evidence.signer == address(0) ? bytes("") : abi.encodePacked(evidence.signer),
            userData: abi.encodePacked(evidence.reportData),
            nonce: ""
        });
    }
}
