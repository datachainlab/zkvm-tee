// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {ISP1Verifier, ISP1VerifierWithHash} from "sp1-contracts/src/ISP1Verifier.sol";
import {IZkvmTeeRegistry} from "./IZkvmTeeRegistry.sol";
import {ZkvmTeeReceipt} from "./libraries/ZkvmTeeReceipt.sol";
import {ZkvmTeeSp1Claim} from "./libraries/ZkvmTeeSp1Claim.sol";

/// @notice Validates a TEE signature over an SP1 claim against the signer registry.
/// @dev Verifies authentication and current registry policy; execution correctness relies on the
/// admitted enclave implementation. This contract does not verify an SP1 proof.
///
/// `proofBytes` is a TEE seal, whose selector is the first four bytes of `VERIFIER_HASH()`, so that
/// an `SP1VerifierGateway` can route to this contract. Use `Sp1ZkvmTeeVerifier` or an equivalent
/// caller check to require an SP1 proof of the same statement as well. Routing to this contract
/// next to an SP1 verifier in a gateway allows either factor alone.
contract Sp1TeeVerifier is ISP1VerifierWithHash {
    IZkvmTeeRegistry public immutable REGISTRY;

    constructor(IZkvmTeeRegistry registry_) {
        REGISTRY = registry_;
    }

    /// @inheritdoc ISP1VerifierWithHash
    /// @dev `keccak256("zkvm-tee.secp256k1.v1")`, of which `ZkvmTeeReceipt.SELECTOR` is the first
    /// four bytes.
    function VERIFIER_HASH() external pure override returns (bytes32) {
        return keccak256("zkvm-tee.secp256k1.v1");
    }

    /// @inheritdoc ISP1Verifier
    function verifyProof(bytes32 programVKey, bytes calldata publicValues, bytes calldata proofBytes)
        external
        view
        override
    {
        (bytes calldata receipt, bytes calldata inner) = ZkvmTeeReceipt.split(proofBytes);
        if (inner.length != 0) revert ZkvmTeeReceipt.TrailingSeal();
        ZkvmTeeReceipt.requireActive(REGISTRY, receipt, ZkvmTeeSp1Claim.digest(programVKey, publicValues));
    }
}
