// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

/// @dev Answers `VERIFIER_HASH()` and `VK_ROOT()` as an `SP1VerifierGroth16` does, with the values
/// it is created with, and verifies nothing. SP1's Groth16 verifier of one verifying key for
/// other recursion circuits has the same `VERIFIER_HASH` and another `VK_ROOT`.
contract Sp1VerifierOfOtherCircuits {
    bytes32 public immutable VERIFIER_HASH;
    bytes32 public immutable VK_ROOT;

    constructor(bytes32 verifierHash, bytes32 vkRoot) {
        VERIFIER_HASH = verifierHash;
        VK_ROOT = vkRoot;
    }
}
