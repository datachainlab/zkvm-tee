// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Test, Vm} from "forge-std/Test.sol";
import {ECDSA} from "openzeppelin-contracts/contracts/utils/cryptography/ECDSA.sol";
import {Verifier as Groth16Verifier} from "sp1-contracts/src/v6.1.0/Groth16Verifier.sol";
import {SP1Verifier as SP1VerifierGroth16} from "sp1-contracts/src/v6.1.0/SP1VerifierGroth16.sol";
import {ZkvmTeeTrustedRegistrarRegistry} from "../src/ZkvmTeeTrustedRegistrarRegistry.sol";
import {Sp1TeeVerifier} from "../src/Sp1TeeVerifier.sol";
import {Sp1ZkvmTeeVerifier} from "../src/Sp1ZkvmTeeVerifier.sol";
import {ZkvmTeeReceipt} from "../src/libraries/ZkvmTeeReceipt.sol";
import {ZkvmTeeSp1Claim} from "../src/libraries/ZkvmTeeSp1Claim.sol";
import {Fixtures} from "./utils/Fixtures.sol";
import {MockSp1Verifier} from "./utils/MockSp1Verifier.sol";
import {NitroDocumentBuilder as Builder} from "./utils/NitroDocumentBuilder.sol";

/// @dev What is SP1's own: the claim's known answer, the statement that a seal binds, the
/// zkvm-tee verifier's factors, and SP1's Groth16 proofs. The seal formats, unregistered signers,
/// peer time, revocation and the measurement policy are compared with the Rust models on Anvil
/// (`contracts/integration/tests/onchain.rs`); pausing is the registry's (`ZkvmTeeRegistry.t.sol`).
contract Sp1VerifiersTest is Test {
    /// @dev An SP1 proof of a statement.
    struct Sp1Proof {
        bytes32 programVKey;
        bytes publicValues;
        bytes proofBytes;
    }

    uint64 private constant ISSUED_MS = 1_800_000_000_000;
    uint64 private constant HOUR_MS = 3_600_000;
    /// @dev The time of a receipt that relies on no peer.
    uint64 private constant NO_PEERS = type(uint64).max;
    /// @dev `vk.bytes32()` of a Guest built with SP1 6.10.0.
    bytes32 private constant VKEY = 0x002f428c9dcfce45867e5a341537ab3384c41b710b7256ce291bd27aa6672103;
    bytes32 private constant OTHER_VKEY = bytes32(uint256(4));
    bytes private constant VALUES = "public values";
    bytes private constant OTHER_VALUES = "other public values";

    ZkvmTeeTrustedRegistrarRegistry private registry;
    Sp1TeeVerifier private teeVerifier;
    Sp1ZkvmTeeVerifier private zkvmTeeVerifier;
    MockSp1Verifier private mock;
    Vm.Wallet private enclave;

    function setUp() public {
        registry = new ZkvmTeeTrustedRegistrarRegistry(address(this), HOUR_MS, false);
        registry.grantRole(registry.POLICY_ROLE(), address(this));
        registry.grantRole(registry.REGISTRAR_ROLE(), address(this));
        teeVerifier = new Sp1TeeVerifier(registry);
        mock = new MockSp1Verifier(bytes4(0));
        zkvmTeeVerifier = new Sp1ZkvmTeeVerifier(registry, mock);

        enclave = vm.createWallet("enclave");
        Builder.Payload memory fields = Fixtures.payload(enclave.addr, ISSUED_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        vm.warp(ISSUED_MS / 1000);
        assertEq(registry.register(Builder.document(fields), ""), enclave.addr);
    }

    /// @dev `ZkvmTeeSp1Claim.digest` takes calldata.
    function claimDigest(bytes32 programVKey, bytes calldata publicValues) external pure returns (bytes32) {
        return ZkvmTeeSp1Claim.digest(programVKey, publicValues);
    }

    function test_ClaimAndSelectorAreZkvmTees() public view {
        assertEq(ZkvmTeeSp1Claim.TAG, keccak256("zkvm-tee.sp1.claim.v1"));
        // The Rust known answer (`zkvm_tee_sp1::claim_digest`).
        assertEq(this.claimDigest(VKEY, VALUES), 0x51234b7b9dc0bb3fc85924fc2f45d64d0274cb3452f2b585386325b47804fb60);
        // An `SP1VerifierGateway` routes TEE seals to the TEE verifier.
        assertEq(bytes4(teeVerifier.VERIFIER_HASH()), ZkvmTeeReceipt.SELECTOR);
    }

    // The arguments of a call that must revert are computed before `vm.expectRevert`: it would
    // take their precompile calls (`sha256`, `ecrecover`) for the call.

    function test_TeeVerifierAcceptsAnActiveSignersReceiptOfTheStatement() public {
        bytes memory seal = _seal(enclave, VKEY, VALUES);
        teeVerifier.verifyProof(VKEY, VALUES, seal);

        // Another program or other public values is another claim: the seal recovers another key.
        address otherProgram = _recovered(seal, OTHER_VKEY, VALUES);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.InactiveSigner.selector, otherProgram));
        teeVerifier.verifyProof(OTHER_VKEY, VALUES, seal);
        address otherValues = _recovered(seal, VKEY, OTHER_VALUES);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.InactiveSigner.selector, otherValues));
        teeVerifier.verifyProof(VKEY, OTHER_VALUES, seal);
    }

    function test_ZkvmTeeVerifierRequiresBothFactorsOfOneStatement() public {
        bytes memory tee = _seal(enclave, VKEY, VALUES);
        bytes memory proof = _mockProof(VKEY, VALUES);
        zkvmTeeVerifier.verifyProof(VKEY, VALUES, abi.encodePacked(tee, proof));

        // The SP1 proof of other public values or of another program, or for another verifier.
        bytes[2] memory others = [_mockProof(VKEY, OTHER_VALUES), _mockProof(OTHER_VKEY, VALUES)];
        for (uint256 i; i < others.length; ++i) {
            bytes memory seal = abi.encodePacked(tee, others[i]);
            vm.expectRevert(MockSp1Verifier.VerificationFailed.selector);
            zkvmTeeVerifier.verifyProof(VKEY, VALUES, seal);
        }
        bytes memory foreign = abi.encodePacked(tee, bytes4(0x01000000), VKEY, sha256(VALUES));
        vm.expectRevert(
            abi.encodeWithSelector(MockSp1Verifier.SelectorMismatch.selector, bytes4(0x01000000), bytes4(0))
        );
        zkvmTeeVerifier.verifyProof(VKEY, VALUES, foreign);
        // The enclave's seal of other public values, with the SP1 proof of these.
        bytes memory mixed = abi.encodePacked(_seal(enclave, VKEY, OTHER_VALUES), proof);
        vm.expectRevert(MockSp1Verifier.VerificationFailed.selector);
        zkvmTeeVerifier.verifyProof(VKEY, OTHER_VALUES, mixed);
        // A TEE seal alone, and an SP1 proof alone.
        vm.expectRevert(MockSp1Verifier.VerificationFailed.selector);
        zkvmTeeVerifier.verifyProof(VKEY, VALUES, tee);
        bytes memory bare = abi.encodePacked(proof, new bytes(17));
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.SealSelector.selector, bytes4(0)));
        zkvmTeeVerifier.verifyProof(VKEY, VALUES, bare);
    }

    /// @dev SP1 Groth16 proofs of SP1 6.10.0 (circuit v6.1.0) for SP1's own Solidity verifier, from
    /// `zkvm-tee-sp1-difftest zk-compare`: a leaf, and the root of a composition, whose children it
    /// verified as deferred proofs.
    function test_ZkvmTeeVerifierTakesSp1Groth16Proofs() public {
        SP1VerifierGroth16 groth16 = new SP1VerifierGroth16();
        Sp1ZkvmTeeVerifier verifier = new Sp1ZkvmTeeVerifier(registry, groth16);
        Sp1Proof[2] memory proofs = [_fixture("leaf"), _fixture("nested")];
        for (uint256 i; i < proofs.length; ++i) {
            Sp1Proof memory proof = proofs[i];
            groth16.verifyProof(proof.programVKey, proof.publicValues, proof.proofBytes);
            bytes memory tee = _seal(enclave, proof.programVKey, proof.publicValues);
            verifier.verifyProof(proof.programVKey, proof.publicValues, abi.encodePacked(tee, proof.proofBytes));
        }

        // Each factor binds its own statement.
        (Sp1Proof memory leaf, Sp1Proof memory nested) = (proofs[0], proofs[1]);
        bytes memory leafTee = _seal(enclave, leaf.programVKey, leaf.publicValues);
        bytes memory nestedProof = abi.encodePacked(leafTee, nested.proofBytes);
        vm.expectRevert(Groth16Verifier.ProofInvalid.selector);
        verifier.verifyProof(leaf.programVKey, leaf.publicValues, nestedProof);
        bytes memory otherTee = abi.encodePacked(_seal(enclave, leaf.programVKey, OTHER_VALUES), leaf.proofBytes);
        vm.expectRevert(Groth16Verifier.ProofInvalid.selector);
        verifier.verifyProof(leaf.programVKey, OTHER_VALUES, otherTee);
        bytes memory nestedTee = _seal(enclave, nested.programVKey, nested.publicValues);
        bytes memory nestedReceipt = abi.encodePacked(nestedTee, leaf.proofBytes);
        address recovered = _recovered(nestedTee, leaf.programVKey, leaf.publicValues);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.InactiveSigner.selector, recovered));
        verifier.verifyProof(leaf.programVKey, leaf.publicValues, nestedReceipt);
        // An SP1 proof alone, and the TEE-only verifier with one.
        bytes4 selector = bytes4(groth16.VERIFIER_HASH());
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.SealSelector.selector, selector));
        verifier.verifyProof(leaf.programVKey, leaf.publicValues, leaf.proofBytes);
        bytes memory both = abi.encodePacked(leafTee, leaf.proofBytes);
        vm.expectRevert(ZkvmTeeReceipt.TrailingSeal.selector);
        teeVerifier.verifyProof(leaf.programVKey, leaf.publicValues, both);
    }

    function _fixture(string memory name) private view returns (Sp1Proof memory) {
        string memory json = vm.readFile(string.concat(vm.projectRoot(), "/test/fixtures/sp1-groth16/", name, ".json"));
        return Sp1Proof({
            programVKey: vm.parseJsonBytes32(json, ".programVKey"),
            publicValues: vm.parseJsonBytes(json, ".publicValues"),
            proofBytes: vm.parseJsonBytes(json, ".proofBytes")
        });
    }

    /// @dev `MockSp1Verifier`'s proof of the statement.
    function _mockProof(bytes32 programVKey, bytes memory publicValues) private pure returns (bytes memory) {
        return abi.encodePacked(bytes4(0), programVKey, sha256(publicValues));
    }

    /// @dev The claim of the statement, as `ZkvmTeeSp1Claim.digest` computes it.
    function _claim(bytes32 programVKey, bytes memory publicValues) private pure returns (bytes32) {
        return keccak256(abi.encodePacked(keccak256("zkvm-tee.sp1.claim.v1"), programVKey, sha256(publicValues)));
    }

    /// @dev A receipt that relies on no peer.
    function _seal(Vm.Wallet memory wallet, bytes32 programVKey, bytes memory publicValues)
        private
        pure
        returns (bytes memory)
    {
        bytes32 message = ZkvmTeeReceipt.message(_claim(programVKey, publicValues), NO_PEERS);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(wallet.privateKey, message);
        return abi.encodePacked(ZkvmTeeReceipt.SELECTOR, NO_PEERS, r, s, v);
    }

    /// @dev The address that a seal without peers recovers for the claim of another statement.
    function _recovered(bytes memory seal, bytes32 programVKey, bytes memory publicValues)
        private
        pure
        returns (address)
    {
        bytes32 r;
        bytes32 s;
        assembly ("memory-safe") {
            r := mload(add(seal, 44))
            s := mload(add(seal, 76))
        }
        uint8 v = uint8(seal[76]);
        return ECDSA.recover(ZkvmTeeReceipt.message(_claim(programVKey, publicValues), NO_PEERS), v, r, s);
    }
}
