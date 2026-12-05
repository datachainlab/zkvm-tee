// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Test, Vm} from "forge-std/Test.sol";
import {ECDSA} from "openzeppelin-contracts/contracts/utils/cryptography/ECDSA.sol";
import {
    Receipt as RiscZeroReceipt,
    ReceiptClaim,
    ReceiptClaimLib,
    VerificationFailed
} from "risc0-ethereum/contracts/src/IRiscZeroVerifier.sol";
import {ControlID} from "risc0-ethereum/contracts/src/groth16/ControlID.sol";
import {RiscZeroGroth16Verifier} from "risc0-ethereum/contracts/src/groth16/RiscZeroGroth16Verifier.sol";
import {RiscZeroMockVerifier} from "risc0-ethereum/contracts/src/test/RiscZeroMockVerifier.sol";
import {Risc0ZkvmTeeVerifier} from "../src/Risc0ZkvmTeeVerifier.sol";
import {ZkvmTeeTrustedRegistrarRegistry} from "../src/ZkvmTeeTrustedRegistrarRegistry.sol";
import {Risc0TeeVerifier} from "../src/Risc0TeeVerifier.sol";
import {ZkvmTeeReceipt} from "../src/libraries/ZkvmTeeReceipt.sol";
import {Fixtures} from "./utils/Fixtures.sol";
import {NitroDocumentBuilder as Builder} from "./utils/NitroDocumentBuilder.sol";

/// @dev What is RISC Zero's own: the receipt's known answer, the claim that a seal binds, and the
/// zkvm-tee verifier's factors. The seal formats, unregistered signers, expiry, peer time,
/// revocation and the measurement policy are compared with the Rust models on Anvil
/// (`contracts/integration/tests/onchain.rs`); pausing is the registry's (`ZkvmTeeRegistry.t.sol`).
contract Risc0VerifiersTest is Test {
    using ReceiptClaimLib for ReceiptClaim;

    uint64 private constant ISSUED_MS = 1_800_000_000_000;
    uint64 private constant HOUR_MS = 3_600_000;
    /// @dev The time of a receipt that relies on no peer.
    uint64 private constant NO_PEERS = type(uint64).max;
    bytes32 private constant IMAGE = bytes32(uint256(7));
    bytes32 private constant JOURNAL_DIGEST = bytes32(uint256(8));

    ZkvmTeeTrustedRegistrarRegistry private registry;
    Risc0TeeVerifier private teeVerifier;
    Risc0ZkvmTeeVerifier private zkvmTeeVerifier;
    RiscZeroMockVerifier private mock;
    Vm.Wallet private enclave;
    bytes32 private claim;

    function setUp() public {
        registry = new ZkvmTeeTrustedRegistrarRegistry(address(this), HOUR_MS, false);
        registry.grantRole(registry.POLICY_ROLE(), address(this));
        registry.grantRole(registry.REGISTRAR_ROLE(), address(this));
        teeVerifier = new Risc0TeeVerifier(registry);
        mock = new RiscZeroMockVerifier(bytes4(0));
        zkvmTeeVerifier = new Risc0ZkvmTeeVerifier(registry, mock);

        enclave = vm.createWallet("enclave");
        Builder.Payload memory fields = Fixtures.payload(enclave.addr, ISSUED_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        vm.warp(ISSUED_MS / 1000);
        assertEq(registry.register(Builder.document(fields), ""), enclave.addr);
        claim = ReceiptClaimLib.ok(IMAGE, JOURNAL_DIGEST).digest();
    }

    function test_SelectorAndDomainAreZkvmTees() public pure {
        assertEq(ZkvmTeeReceipt.SELECTOR, bytes4(0x08a691e6));
        assertEq(ZkvmTeeReceipt.RECEIPT_DOMAIN, keccak256("zkvm-tee.receipt.v1"));
        // The Rust known answer (`zkvm_tee_types::receipt`).
        assertEq(
            ZkvmTeeReceipt.message(
                bytes32(0x0909090909090909090909090909090909090909090909090909090909090909), 0x0102030405060708
            ),
            0x021e005bb396e653b64a6ceea3d201fe58c63d03421e86d601fe9973681bc396
        );
    }

    function test_TeeVerifierAcceptsAnActiveSignersReceipt() public view {
        bytes memory seal = _seal(enclave, claim);
        teeVerifier.verify(seal, IMAGE, JOURNAL_DIGEST);
        teeVerifier.verifyIntegrity(RiscZeroReceipt({seal: seal, claimDigest: claim}));
    }

    function test_TeeVerifierRefusesTheReceiptOfAnotherClaim() public {
        // A receipt over another claim recovers another address.
        bytes memory seal = _seal(enclave, claim);
        bytes32 otherJournal = bytes32(uint256(9));
        address recovered = ECDSA.recover(
            ZkvmTeeReceipt.message(ReceiptClaimLib.ok(IMAGE, otherJournal).digest(), NO_PEERS),
            _v(seal),
            _r(seal),
            _s(seal)
        );
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.InactiveSigner.selector, recovered));
        teeVerifier.verify(seal, IMAGE, otherJournal);
    }

    function test_ZkvmTeeVerifierRequiresBothFactors() public {
        bytes memory tee = _seal(enclave, claim);
        bytes memory zk = abi.encodePacked(bytes4(0), claim);
        zkvmTeeVerifier.verify(abi.encodePacked(tee, zk), IMAGE, JOURNAL_DIGEST);
        zkvmTeeVerifier.verifyIntegrity(RiscZeroReceipt({seal: abi.encodePacked(tee, zk), claimDigest: claim}));

        // The ZK factor for another claim.
        bytes32 other = ReceiptClaimLib.ok(IMAGE, bytes32(uint256(9))).digest();
        vm.expectRevert(VerificationFailed.selector);
        zkvmTeeVerifier.verify(abi.encodePacked(tee, bytes4(0), other), IMAGE, JOURNAL_DIGEST);
        // A TEE seal alone, and a RISC Zero seal alone.
        vm.expectRevert();
        zkvmTeeVerifier.verify(tee, IMAGE, JOURNAL_DIGEST);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeReceipt.SealSelector.selector, bytes4(0)));
        zkvmTeeVerifier.verify(
            abi.encodePacked(zk, new bytes(ZkvmTeeReceipt.PREFIX_LENGTH - zk.length)), IMAGE, JOURNAL_DIGEST
        );
    }

    /// @dev A Groth16 proof of RISC Zero 3.1.0 for its Solidity verifier, from
    /// `zkvm-tee-risc0-difftest zk-compare`: the root of a composition. The zkvm-tee verifier takes
    /// it with the TEE seal of its claim, and the proof verifies no other claim.
    function test_ZkvmTeeVerifierTakesRiscZeroGroth16Proofs() public {
        RiscZeroGroth16Verifier groth16 =
            new RiscZeroGroth16Verifier(ControlID.CONTROL_ROOT, ControlID.BN254_CONTROL_ID);
        Risc0ZkvmTeeVerifier verifier = new Risc0ZkvmTeeVerifier(registry, groth16);
        string memory json = vm.readFile(string.concat(vm.projectRoot(), "/test/fixtures/risc0-groth16/nested.json"));
        bytes32 image = vm.parseJsonBytes32(json, ".imageId");
        bytes32 journal = sha256(vm.parseJsonBytes(json, ".journal"));
        bytes memory proof = vm.parseJsonBytes(json, ".seal");
        bytes memory tee = _seal(enclave, ReceiptClaimLib.ok(image, journal).digest());
        verifier.verify(abi.encodePacked(tee, proof), image, journal);

        bytes32 other = sha256("other");
        tee = _seal(enclave, ReceiptClaimLib.ok(image, other).digest());
        vm.expectRevert(VerificationFailed.selector);
        verifier.verify(abi.encodePacked(tee, proof), image, other);
    }

    /// @dev The `ok` claim digests of the fixed vectors, against which the Rust tests check zkvm-tee's
    /// computation and the pinned RISC Zero release's `ReceiptClaim::ok`.
    function test_OkClaimDigestsAreThoseOfTheFixedVectors() public view {
        string memory json = vm.readFile(string.concat(vm.projectRoot(), "/test/fixtures/risc0-ok-claims.json"));
        string[] memory names = vm.parseJsonKeys(json, ".vectors");
        assertGt(names.length, 0);
        for (uint256 i = 0; i < names.length; i++) {
            string memory vector = string.concat(".vectors.", names[i]);
            bytes memory journal = vm.parseJsonBytes(json, string.concat(vector, ".journal"));
            bytes32 journalDigest = vm.parseJsonBytes32(json, string.concat(vector, ".journalDigest"));
            assertEq(sha256(journal), journalDigest, names[i]);
            bytes32 imageId = vm.parseJsonBytes32(json, string.concat(vector, ".imageId"));
            bytes32 claimDigest = vm.parseJsonBytes32(json, string.concat(vector, ".claimDigest"));
            assertEq(ReceiptClaimLib.ok(imageId, journalDigest).digest(), claimDigest, names[i]);
        }
    }

    /// @dev A receipt that relies on no peer.
    function _seal(Vm.Wallet memory wallet, bytes32 claimDigest) private pure returns (bytes memory) {
        bytes32 message = ZkvmTeeReceipt.message(claimDigest, NO_PEERS);
        (uint8 v, bytes32 r, bytes32 s) = vm.sign(wallet.privateKey, message);
        return abi.encodePacked(ZkvmTeeReceipt.SELECTOR, NO_PEERS, r, s, v);
    }

    function _r(bytes memory seal) private pure returns (bytes32) {
        return bytes32(_suffix(seal, 12));
    }

    function _s(bytes memory seal) private pure returns (bytes32) {
        return bytes32(_suffix(seal, 44));
    }

    function _v(bytes memory seal) private pure returns (uint8) {
        return uint8(seal[76]);
    }

    function _suffix(bytes memory data, uint256 start) private pure returns (bytes memory out) {
        out = new bytes(data.length - start);
        for (uint256 i; i < out.length; ++i) {
            out[i] = data[start + i];
        }
    }
}
