// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {ZkvmTeeRegistry} from "./ZkvmTeeRegistry.sol";

/// @notice Registers enclave keys authenticated offchain by trusted registrars.
/// @dev Each holder of REGISTRAR_ROLE must verify the Nitro document's COSE signature and
/// certificate chain to the AWS Nitro root at its issue time, then submit it with an empty proof.
contract ZkvmTeeTrustedRegistrarRegistry is ZkvmTeeRegistry {
    /// @dev Holders can register keys from documents they verified offchain.
    bytes32 public constant REGISTRAR_ROLE = keccak256("zkvm-tee.registry.registrar");

    /// @dev The proof is not empty.
    error InvalidProof();

    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_)
        ZkvmTeeRegistry(admin, maxAgeMs_, acceptsKmsSealedKeys_)
    {}

    function _authenticate(bytes calldata, bytes calldata proof) internal view override {
        _checkRole(REGISTRAR_ROLE);
        if (proof.length != 0) revert InvalidProof();
    }
}
