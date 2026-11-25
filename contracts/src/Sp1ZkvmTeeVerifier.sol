// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {ISP1Verifier} from "sp1-contracts/src/ISP1Verifier.sol";
import {IZkvmTeeRegistry} from "./IZkvmTeeRegistry.sol";
import {ZkvmTeeReceipt} from "./libraries/ZkvmTeeReceipt.sol";
import {ZkvmTeeSp1Claim} from "./libraries/ZkvmTeeSp1Claim.sol";

/// @notice Requires both a TEE receipt and an SP1 proof of the same statement.
/// @dev `proofBytes` consists of the TEE seal followed by the SP1 proof. Registry policy and proof
/// verification must both succeed for the same program key and public values.
///
/// `INNER`, the ZK verifier, must be a fixed verifier, such as SP1's `SP1VerifierGroth16` for the
/// circuit of the enclave's SP1 version, never an `SP1VerifierGateway`, which may route the proof
/// to another verifier, `Sp1TeeVerifier` among them. This contract has no `VERIFIER_HASH`, so no
/// gateway routes to it: next to an SP1 verifier, the gateway would accept a bare SP1 proof,
/// bypassing the TEE requirement.
contract Sp1ZkvmTeeVerifier is ISP1Verifier {
    IZkvmTeeRegistry public immutable REGISTRY;
    ISP1Verifier public immutable INNER;

    constructor(IZkvmTeeRegistry registry_, ISP1Verifier inner_) {
        REGISTRY = registry_;
        INNER = inner_;
    }

    /// @inheritdoc ISP1Verifier
    function verifyProof(bytes32 programVKey, bytes calldata publicValues, bytes calldata proofBytes)
        external
        view
        override
    {
        (bytes calldata receipt, bytes calldata proof) = ZkvmTeeReceipt.split(proofBytes);
        ZkvmTeeReceipt.requireActive(REGISTRY, receipt, ZkvmTeeSp1Claim.digest(programVKey, publicValues));
        INNER.verifyProof(programVKey, publicValues, proof);
    }
}
