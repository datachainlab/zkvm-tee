// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {
    IRiscZeroVerifier,
    Receipt,
    ReceiptClaim,
    ReceiptClaimLib
} from "risc0-ethereum/contracts/src/IRiscZeroVerifier.sol";
import {IZkvmTeeRegistry} from "./IZkvmTeeRegistry.sol";
import {ZkvmTeeReceipt} from "./libraries/ZkvmTeeReceipt.sol";

/// @notice Validates a TEE signature over a RISC Zero claim against the signer registry.
/// @dev Verifies authentication and current registry policy; execution correctness relies on the
/// admitted enclave implementation. This contract does not verify a RISC Zero proof.
///
/// Use `Risc0ZkvmTeeVerifier` or an equivalent caller check to require a proof of the same claim
/// as well. Placing this contract next to a RISC Zero verifier in a router allows either factor
/// alone.
contract Risc0TeeVerifier is IRiscZeroVerifier {
    using ReceiptClaimLib for ReceiptClaim;

    IZkvmTeeRegistry public immutable REGISTRY;

    constructor(IZkvmTeeRegistry registry_) {
        REGISTRY = registry_;
    }

    /// @inheritdoc IRiscZeroVerifier
    function verify(bytes calldata seal, bytes32 imageId, bytes32 journalDigest) external view override {
        _verifyIntegrity(seal, ReceiptClaimLib.ok(imageId, journalDigest).digest());
    }

    /// @inheritdoc IRiscZeroVerifier
    function verifyIntegrity(Receipt calldata receipt) external view override {
        _verifyIntegrity(receipt.seal, receipt.claimDigest);
    }

    function _verifyIntegrity(bytes calldata seal, bytes32 claimDigest) private view {
        (bytes calldata receipt, bytes calldata inner) = ZkvmTeeReceipt.split(seal);
        if (inner.length != 0) revert ZkvmTeeReceipt.TrailingSeal();
        ZkvmTeeReceipt.requireActive(REGISTRY, receipt, claimDigest);
    }
}
