// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {ISP1Verifier} from "sp1-contracts/src/ISP1Verifier.sol";

/// @dev A stand-in for an SP1 verifier that names the statement it accepts:
/// `proofBytes = SELECTOR || programVKey || sha256(publicValues)`, as
/// `zkvm_tee_sp1_testkit::model::MockSp1Verifier`. It checks that both factors of
/// `Sp1ZkvmTeeVerifier` name the same statement; it is not a proof. SP1's own `SP1MockVerifier`
/// accepts an empty proof of any statement instead.
contract MockSp1Verifier is ISP1Verifier {
    bytes4 public immutable SELECTOR;

    error SelectorMismatch(bytes4 received, bytes4 expected);
    error VerificationFailed();

    constructor(bytes4 selector) {
        SELECTOR = selector;
    }

    /// @inheritdoc ISP1Verifier
    function verifyProof(bytes32 programVKey, bytes calldata publicValues, bytes calldata proofBytes)
        external
        view
        override
    {
        if (proofBytes.length != 68) revert VerificationFailed();
        bytes4 received = bytes4(proofBytes[:4]);
        if (received != SELECTOR) revert SelectorMismatch(received, SELECTOR);
        if (bytes32(proofBytes[4:36]) != programVKey || bytes32(proofBytes[36:]) != sha256(publicValues)) {
            revert VerificationFailed();
        }
    }
}
