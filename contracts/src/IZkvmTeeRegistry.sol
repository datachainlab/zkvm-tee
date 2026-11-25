// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

/// @dev The signer registry that the zkvm-tee verifiers consult.
interface IZkvmTeeRegistry {
    /// @dev Whether a receipt from `signer` is currently acceptable: the registry is not paused,
    /// the key is registered, unrevoked and unexpired, its measurement is allowed, and its peer
    /// evidence is within the current lifetime. `peersOldestMs` is the oldest peer document's issue
    /// time in Unix milliseconds; use `type(uint64).max` when there are no peers.
    function isActive(address signer, uint64 peersOldestMs) external view returns (bool);
}
