// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

/// @dev Answers `VERIFIER_HASH()` as an `SP1VerifierGroth16` does, with the value it is created
/// with, has no `VK_ROOT()`, and verifies nothing.
contract Sp1VerifierWithoutVkRoot {
    bytes32 public immutable VERIFIER_HASH;

    constructor(bytes32 verifierHash) {
        VERIFIER_HASH = verifierHash;
    }
}
