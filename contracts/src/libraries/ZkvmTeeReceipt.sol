// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {ECDSA} from "openzeppelin-contracts/contracts/utils/cryptography/ECDSA.sol";
import {IZkvmTeeRegistry} from "../IZkvmTeeRegistry.sol";

/// @dev TEE receipt encoding and signature verification, matching `zkvm_tee_types::receipt`.
/// A secp256k1 signature binds a claim digest and the time of its peer evidence.
///
///     message = keccak256(RECEIPT_DOMAIN || claimDigest || peersOldestMs)
///     seal    = SELECTOR || peersOldestMs || r || s || v || inner seal
///
/// `peersOldestMs` is the issue time of the oldest peer document, 8 bytes big-endian, Unix
/// milliseconds, `type(uint64).max` for a claim that relies on no peer. `v` is 27 or 28, and `s`
/// is low.
library ZkvmTeeReceipt {
    /// @dev `bytes4(keccak256("zkvm-tee.secp256k1.v1"))`, 0x08a691e6.
    // A selector is the hash's first four bytes.
    // forge-lint: disable-next-line(unsafe-typecast)
    bytes4 internal constant SELECTOR = bytes4(keccak256("zkvm-tee.secp256k1.v1"));
    bytes32 internal constant RECEIPT_DOMAIN = keccak256("zkvm-tee.receipt.v1");
    /// @dev The selector, the peer time and the signature, before the inner seal.
    uint256 internal constant PREFIX_LENGTH = 77;

    /// @dev The seal is shorter than the selector, the peer time and the signature.
    error SealLength();
    /// @dev The seal is not a secp256k1 TEE seal.
    error SealSelector(bytes4 selector);
    /// @dev A TEE-only seal carries an inner seal.
    error TrailingSeal();
    /// @dev The recovered signer is not active in the registry, or the peer evidence the receipt
    /// relies on no longer counts.
    error InactiveSigner(address signer);

    /// @dev The message that a TEE receipt signs.
    function message(bytes32 claimDigest, uint64 peersOldestMs) internal pure returns (bytes32) {
        return keccak256(abi.encodePacked(RECEIPT_DOMAIN, claimDigest, peersOldestMs));
    }

    /// @dev Split `seal` into the receipt (the peer time and the 65-byte signature) and the inner
    /// seal.
    function split(bytes calldata seal) internal pure returns (bytes calldata receipt, bytes calldata inner) {
        if (seal.length < PREFIX_LENGTH) revert SealLength();
        if (bytes4(seal[:4]) != SELECTOR) revert SealSelector(bytes4(seal[:4]));
        return (seal[4:PREFIX_LENGTH], seal[PREFIX_LENGTH:]);
    }

    /// @dev Revert unless `receipt` over `claimDigest` is by a signer of `registry` that is active
    /// for it. Recovery follows OpenZeppelin's `ECDSA.recover`: low-S and `v` in {27, 28}.
    function requireActive(IZkvmTeeRegistry registry, bytes calldata receipt, bytes32 claimDigest) internal view {
        uint64 peersOldestMs = uint64(bytes8(receipt[:8]));
        address signer = ECDSA.recover(
            message(claimDigest, peersOldestMs), uint8(receipt[72]), bytes32(receipt[8:40]), bytes32(receipt[40:72])
        );
        if (!registry.isActive(signer, peersOldestMs)) revert InactiveSigner(signer);
    }
}
