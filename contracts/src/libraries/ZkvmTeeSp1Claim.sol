// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

/// @dev The claim that a zkvm-tee receipt signs for an SP1 execution, matching
/// `zkvm_tee_sp1::claim_digest`:
///
///     claim = keccak256(TAG || programVKey || sha256(publicValues))
///
/// An SP1 proof of the same execution, with exit code 0, shows `programVKey` and `publicValues`
/// to `ISP1Verifier.verifyProof`; SP1's Groth16 verifier keeps 253 bits of
/// `sha256(publicValues)`, the claim all 256. The tag keeps SP1 claims apart from RISC Zero's, so
/// that both zkVMs share the receipt and seal formats.
library ZkvmTeeSp1Claim {
    /// @dev `keccak256("zkvm-tee.sp1.claim.v1")`.
    bytes32 internal constant TAG = keccak256("zkvm-tee.sp1.claim.v1");

    /// @dev The claim that the program of `programVKey` committed `publicValues`.
    function digest(bytes32 programVKey, bytes calldata publicValues) internal pure returns (bytes32) {
        return keccak256(abi.encodePacked(TAG, programVKey, sha256(publicValues)));
    }
}
