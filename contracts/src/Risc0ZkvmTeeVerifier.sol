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

/// @notice Requires both a TEE receipt and a RISC Zero proof for the same claim.
/// @dev The seal consists of the TEE receipt prefix followed by the ZK verifier's seal. Registry
/// policy and proof verification must both succeed for the identical claim digest.
///
/// `INNER`, the ZK verifier, must be a fixed verifier such as `RiscZeroGroth16Verifier`. Never register this
/// contract in a `RiscZeroVerifierRouter`: the router also accepts a bare RISC Zero seal,
/// bypassing the TEE requirement.
contract Risc0ZkvmTeeVerifier is IRiscZeroVerifier {
    using ReceiptClaimLib for ReceiptClaim;

    IZkvmTeeRegistry public immutable REGISTRY;
    IRiscZeroVerifier public immutable INNER;

    constructor(IZkvmTeeRegistry registry_, IRiscZeroVerifier inner_) {
        REGISTRY = registry_;
        INNER = inner_;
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
        (bytes calldata receipt, bytes calldata innerSeal) = ZkvmTeeReceipt.split(seal);
        ZkvmTeeReceipt.requireActive(REGISTRY, receipt, claimDigest);
        INNER.verifyIntegrity(Receipt({seal: innerSeal, claimDigest: claimDigest}));
    }
}
