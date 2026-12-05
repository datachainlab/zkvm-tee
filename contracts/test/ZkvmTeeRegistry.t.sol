// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Test, Vm, StdStorage, stdStorage} from "forge-std/Test.sol";
import {IAccessControl} from "openzeppelin-contracts/contracts/access/IAccessControl.sol";
import {ZkvmTeeRegistry} from "../src/ZkvmTeeRegistry.sol";
import {ZkvmTeeTrustedRegistrarRegistry} from "../src/ZkvmTeeTrustedRegistrarRegistry.sol";
import {NitroDocument} from "../src/libraries/NitroDocument.sol";
import {Fixtures, NitroDocumentHarness} from "./utils/Fixtures.sol";
import {NitroDocumentBuilder as Builder} from "./utils/NitroDocumentBuilder.sol";

contract ZkvmTeeRegistryTest is Test {
    using stdStorage for StdStorage;

    uint64 private constant HOUR_MS = 3_600_000;
    /// @dev The time of a receipt that relies on no peer.
    uint64 private constant NO_PEERS = type(uint64).max;

    ZkvmTeeTrustedRegistrarRegistry private registry;
    NitroDocumentHarness private harness;
    /// @dev The generation document, and a second document of its key, which no current zkvm-tee
    /// enclave produces: its payload issued a little later.
    bytes private generation;
    bytes private later;
    uint64 private constant LATER_ISSUED_MS = Fixtures.ISSUED_MS + 3;
    address private stranger = makeAddr("stranger");
    StdStorage private storageAccess;

    function setUp() public {
        registry = new ZkvmTeeTrustedRegistrarRegistry(address(this), HOUR_MS, false);
        registry.grantRole(registry.POLICY_ROLE(), address(this));
        registry.grantRole(registry.REGISTRAR_ROLE(), address(this));
        registry.grantRole(registry.REVOKER_ROLE(), address(this));
        harness = new NitroDocumentHarness();
        generation = Fixtures.read(Fixtures.GENERATION);
        NitroDocument.Evidence memory evidence = harness.parse(generation);
        Builder.Payload memory fields = Fixtures.payloadOf(evidence);
        fields.timestampMs = LATER_ISSUED_MS;
        later = Builder.document(fields);
        assertEq(registry.allowMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2), Fixtures.MEASUREMENT);
        _warpMs(LATER_ISSUED_MS);
    }

    function test_RegistersZkvmTeeOwnDocuments() public {
        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.SignerRegistered(Fixtures.SIGNER, Fixtures.MEASUREMENT, Fixtures.ISSUED_MS, generation);
        assertEq(registry.register(generation, ""), Fixtures.SIGNER);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        (bytes32 measurement, uint64 expiresAt, bool revoked) = registry.signers(Fixtures.SIGNER);
        assertEq(abi.encode(expiresAt, revoked), abi.encode(Fixtures.ISSUED_MS + HOUR_MS, false));
        assertEq(measurement, Fixtures.MEASUREMENT);

        // A key registers once: the same document again is refused, and so is another one.
        for (uint256 i; i < 2; ++i) {
            vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.AlreadyRegistered.selector, Fixtures.SIGNER));
            registry.register(i == 0 ? generation : later, "");
        }
        assertEq(_expiresAtMs(registry, Fixtures.SIGNER), Fixtures.ISSUED_MS + HOUR_MS);
    }

    function test_ARegistrarsProofIsEmpty() public {
        for (uint256 length = 1; length <= 32; length += 31) {
            vm.expectRevert(ZkvmTeeTrustedRegistrarRegistry.InvalidProof.selector);
            registry.register(generation, new bytes(length));
        }
        assertEq(registry.register(generation, ""), Fixtures.SIGNER);
    }

    function test_KeysAreActiveFromIssueUntilExpiry() public {
        registry.register(generation, "");
        uint64 expiry = Fixtures.ISSUED_MS + HOUR_MS;
        assertEq(_expiresAtMs(registry, Fixtures.SIGNER), expiry);
        vm.warp((expiry - 1) / 1000);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        _warpMs(expiry);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));

        // A document is refused before its issue time and from its expiry on.
        _warpMs(Fixtures.ISSUED_MS - 1000);
        vm.expectRevert(
            abi.encodeWithSelector(ZkvmTeeRegistry.IssuedInFuture.selector, Fixtures.ISSUED_MS, uint256(_nowMs()))
        );
        registry.register(generation, "");
        _warpMs(Fixtures.ISSUED_MS + HOUR_MS);
        vm.expectRevert(
            abi.encodeWithSelector(ZkvmTeeRegistry.Expired.selector, Fixtures.ISSUED_MS + HOUR_MS, uint256(_nowMs()))
        );
        registry.register(generation, "");
    }

    function test_ReceiptsAreAsFreshAsTheirOldestPeerEvidence() public {
        registry.register(generation, "");
        uint64 expiry = Fixtures.ISSUED_MS + HOUR_MS;
        // Peer evidence ten minutes older than the signer's expires ten minutes earlier.
        uint64 older = Fixtures.ISSUED_MS - 600_000;
        _warpMs(older + HOUR_MS - 1000);
        assertTrue(registry.isActive(Fixtures.SIGNER, older));
        _warpMs(older + HOUR_MS);
        assertFalse(registry.isActive(Fixtures.SIGNER, older));
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        // Newer peer evidence does not outlast the signer's own.
        uint64 newer = Fixtures.ISSUED_MS + 600_000;
        vm.warp(expiry / 1000);
        assertTrue(registry.isActive(Fixtures.SIGNER, newer));
        _warpMs(expiry);
        assertFalse(registry.isActive(Fixtures.SIGNER, newer));
    }

    function test_TheLargestLifetimeMeansNoExpiry() public {
        registry.setMaxAge(type(uint64).max);
        registry.register(generation, "");
        assertEq(_expiresAtMs(registry, Fixtures.SIGNER), type(uint64).max);
        // A century later, the key and its peer evidence are still valid.
        vm.warp(Fixtures.ISSUED_MS / 1000 + 36_500 days);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertTrue(registry.isActive(Fixtures.SIGNER, Fixtures.ISSUED_MS));

        // Only revocation, the measurement's withdrawal or a pause stops it.
        address[] memory revoked = new address[](1);
        revoked[0] = Fixtures.SIGNER;
        registry.revoke(revoked);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
    }

    function test_ALifetimeOfZeroIsRefused() public {
        vm.expectRevert(ZkvmTeeRegistry.InvalidMaxAge.selector);
        new ZkvmTeeTrustedRegistrarRegistry(address(this), 0, false);
        vm.expectRevert(ZkvmTeeRegistry.InvalidMaxAge.selector);
        registry.setMaxAge(0);
        assertEq(registry.maxAgeMs(), HOUR_MS);
    }

    function test_MaxAgeChangesApplyToLaterKeysAndToPeerEvidence() public {
        registry.register(generation, "");
        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.MaxAgeSet(HOUR_MS / 2);
        registry.setMaxAge(HOUR_MS / 2);
        // The registered key keeps its expiry, but the peers of its receipts are valid for the new
        // lifetime only.
        assertEq(_expiresAtMs(registry, Fixtures.SIGNER), Fixtures.ISSUED_MS + HOUR_MS);
        _warpMs(Fixtures.ISSUED_MS + HOUR_MS / 2);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertFalse(registry.isActive(Fixtures.SIGNER, Fixtures.ISSUED_MS));
        assertTrue(registry.isActive(Fixtures.SIGNER, Fixtures.ISSUED_MS + 1000));

        // A key registered afterwards takes the new lifetime.
        Vm.Wallet memory wallet = vm.createWallet("later");
        Builder.Payload memory fields = Fixtures.payload(wallet.addr, Fixtures.ISSUED_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        _warpMs(Fixtures.ISSUED_MS);
        registry.register(Builder.document(fields), "");
        assertEq(_expiresAtMs(registry, wallet.addr), Fixtures.ISSUED_MS + HOUR_MS / 2);
        // A longer lifetime later revives no key.
        _warpMs(Fixtures.ISSUED_MS + HOUR_MS / 2);
        assertFalse(registry.isActive(wallet.addr, NO_PEERS));
        registry.setMaxAge(3 * HOUR_MS);
        assertFalse(registry.isActive(wallet.addr, NO_PEERS));
    }

    function test_RevokedKeysStopForGood() public {
        registry.register(generation, "");
        Vm.Wallet memory other = vm.createWallet("other");
        Builder.Payload memory fields = Fixtures.payload(other.addr, Fixtures.ISSUED_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        registry.register(Builder.document(fields), "");

        // One call revokes a registered key and one not registered yet.
        Vm.Wallet memory leaked = vm.createWallet("leaked");
        address[] memory revoked = new address[](2);
        (revoked[0], revoked[1]) = (Fixtures.SIGNER, leaked.addr);
        for (uint256 i; i < revoked.length; ++i) {
            vm.expectEmit(address(registry));
            emit ZkvmTeeRegistry.SignerRevoked(revoked[i]);
        }
        registry.revoke(revoked);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        (bytes32 measurement, uint64 expiresAt, bool isRevoked) = registry.signers(Fixtures.SIGNER);
        assertEq(abi.encode(expiresAt, isRevoked), abi.encode(Fixtures.ISSUED_MS + HOUR_MS, true));
        assertEq(measurement, Fixtures.MEASUREMENT);
        // The other key goes on.
        assertTrue(registry.isActive(other.addr, NO_PEERS));

        // Neither key ever registers: not the revoked one, nor the one revoked in advance.
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.Revoked.selector, Fixtures.SIGNER));
        registry.register(later, "");
        fields.userData = Fixtures.keyReportData(leaked.addr);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.Revoked.selector, leaked.addr));
        registry.register(Builder.document(fields), "");
    }

    function test_TheAllowListGatesRegistrationAndAcceptance() public {
        registry.register(generation, "");
        address sibling = makeAddr("sibling");
        Builder.Payload memory fields = Fixtures.payloadOf(harness.parse(generation));
        fields.userData = Fixtures.keyReportData(sibling);
        registry.register(Builder.document(fields), "");

        Builder.Payload memory other = Fixtures.payload(stranger, Fixtures.ISSUED_MS);
        registry.allowMeasurement(other.pcr0, other.pcr1, other.pcr2);
        registry.register(Builder.document(other), "");
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertTrue(registry.isActive(sibling, NO_PEERS));
        assertTrue(registry.isActive(stranger, NO_PEERS));

        // A single policy change deactivates every key of this image, so their earlier receipts no
        // longer verify.
        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.MeasurementDisallowed(Fixtures.MEASUREMENT);
        registry.disallowMeasurement(Fixtures.MEASUREMENT);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertFalse(registry.isActive(sibling, NO_PEERS));
        assertTrue(registry.isActive(stranger, NO_PEERS));
        // Registration under another allowed measurement cannot rebind an existing key.
        other.userData = Fixtures.keyReportData(Fixtures.SIGNER);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.AlreadyRegistered.selector, Fixtures.SIGNER));
        registry.register(Builder.document(other), "");
        (bytes32 originalMeasurement,,) = registry.signers(Fixtures.SIGNER);
        assertEq(originalMeasurement, Fixtures.MEASUREMENT);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        fields.userData = Fixtures.keyReportData(makeAddr("unregistered"));
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.MeasurementNotAllowed.selector, Fixtures.MEASUREMENT));
        registry.register(Builder.document(fields), "");

        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertTrue(registry.isActive(sibling, NO_PEERS));
        assertTrue(registry.isActive(stranger, NO_PEERS));
        assertEq(_expiresAtMs(registry, Fixtures.SIGNER), Fixtures.ISSUED_MS + HOUR_MS);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.AlreadyRegistered.selector, Fixtures.SIGNER));
        registry.register(generation, "");
    }

    function test_ReallowingMeasurementDoesNotReviveRevokedOrExpiredKeys() public {
        registry.register(generation, "");
        registry.setMaxAge(2 * HOUR_MS);
        address revokedKey = makeAddr("revoked");
        address activeKey = makeAddr("active");
        Builder.Payload memory fields = Fixtures.payloadOf(harness.parse(generation));
        fields.userData = Fixtures.keyReportData(revokedKey);
        registry.register(Builder.document(fields), "");
        fields.userData = Fixtures.keyReportData(activeKey);
        registry.register(Builder.document(fields), "");

        registry.disallowMeasurement(Fixtures.MEASUREMENT);
        address[] memory revoked = new address[](1);
        revoked[0] = revokedKey;
        registry.revoke(revoked);
        _warpMs(Fixtures.ISSUED_MS + HOUR_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        assertFalse(registry.isActive(revokedKey, NO_PEERS));
        assertTrue(registry.isActive(activeKey, NO_PEERS));
    }

    function test_UnknownKeysRemainInactiveEvenIfTheDefaultMeasurementIsAllowed() public {
        // The API hashes PCRs, so it cannot practically allow digest zero. Exercise the default
        // storage value directly to ensure that measurement admission cannot replace registration.
        storageAccess.target(address(registry))
            .sig("isMeasurementAllowed(bytes32)")
            .with_key(bytes32(0))
            .checked_write(true);
        assertTrue(registry.isMeasurementAllowed(bytes32(0)));
        assertFalse(registry.isActive(stranger, NO_PEERS));
        assertFalse(registry.isActive(address(0), NO_PEERS));
    }

    function test_PausingStopsRegistrationAndAcceptance() public {
        address pauser = makeAddr("pauser");
        registry.grantRole(registry.PAUSER_ROLE(), pauser);
        bytes32 policy = registry.POLICY_ROLE();
        registry.register(generation, "");
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));

        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.Paused(pauser);
        vm.prank(pauser);
        registry.pause();
        assertTrue(registry.paused());
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        vm.expectRevert(ZkvmTeeRegistry.EnforcedPause.selector);
        registry.register(generation, "");
        vm.expectRevert(ZkvmTeeRegistry.EnforcedPause.selector);
        vm.prank(pauser);
        registry.pause();

        // The pauser cannot resume. The policy role can, and the key is active again at once.
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, pauser, policy)
        );
        vm.prank(pauser);
        registry.unpause();
        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.Unpaused(address(this));
        registry.unpause();
        assertFalse(registry.paused());
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        // Registration is open again: the document is refused only because its key registered.
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.AlreadyRegistered.selector, Fixtures.SIGNER));
        registry.register(generation, "");
        vm.expectRevert(ZkvmTeeRegistry.ExpectedPause.selector);
        registry.unpause();

        // To keep the key stopped, it is revoked before the policy role resumes; revocation works
        // while paused.
        vm.prank(pauser);
        registry.pause();
        address[] memory revoked = new address[](1);
        revoked[0] = Fixtures.SIGNER;
        registry.revoke(revoked);
        registry.unpause();
        assertFalse(registry.isActive(Fixtures.SIGNER, NO_PEERS));
    }

    function test_RefusesWhatThePolicyRefuses() public {
        // Only KEY_DOCUMENT and KMS_SEALED_KEY_DOCUMENT can register a key.
        Builder.Payload memory fields = Fixtures.payloadOf(harness.parse(generation));
        bytes[5] memory others = [
            abi.encodePacked(uint8(3), bytes32(0), uint64(0)),
            abi.encodePacked(uint8(4)),
            abi.encodePacked(uint8(3), Fixtures.SIGNER),
            abi.encodePacked(uint8(4), Fixtures.SIGNER),
            abi.encodePacked(uint8(0), Fixtures.SIGNER)
        ];
        for (uint256 i; i < others.length; ++i) {
            fields.userData = others[i];
            vm.expectRevert(ZkvmTeeRegistry.BindingMismatch.selector);
            registry.register(Builder.document(fields), "");
        }

        fields = Fixtures.payload(Fixtures.SIGNER, Fixtures.ISSUED_MS);
        bytes32 other = registry.nitroMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.MeasurementNotAllowed.selector, other));
        registry.register(Builder.document(fields), "");
    }

    function test_KmsSealedKeysRegisterOnlyWhereTheRegistryAcceptsThem() public {
        assertFalse(registry.ACCEPTS_KMS_SEALED_KEYS());
        NitroDocument.Evidence memory evidence = harness.parse(generation);
        Builder.Payload memory fields = Fixtures.payloadOf(evidence);
        fields.userData = Fixtures.kmsSealedKeyReportData(Fixtures.SIGNER);
        bytes memory kmsSealedKeyDocument = Builder.document(fields);
        vm.expectRevert(ZkvmTeeRegistry.KmsSealedKeyNotAccepted.selector);
        registry.register(kmsSealedKeyDocument, "");
        // The refusal comes after the signer's and before the time's, as in `Policy::admit`.
        fields.userData = Fixtures.kmsSealedKeyReportData(address(0));
        vm.expectRevert(ZkvmTeeRegistry.NoSigner.selector);
        registry.register(Builder.document(fields), "");
        fields.userData = Fixtures.kmsSealedKeyReportData(Fixtures.SIGNER);
        fields.timestampMs = LATER_ISSUED_MS + HOUR_MS;
        vm.expectRevert(ZkvmTeeRegistry.KmsSealedKeyNotAccepted.selector);
        registry.register(Builder.document(fields), "");

        ZkvmTeeTrustedRegistrarRegistry accepting = new ZkvmTeeTrustedRegistrarRegistry(address(this), HOUR_MS, true);
        accepting.grantRole(accepting.POLICY_ROLE(), address(this));
        accepting.grantRole(accepting.REGISTRAR_ROLE(), address(this));
        assertTrue(accepting.ACCEPTS_KMS_SEALED_KEYS());
        accepting.allowMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2);
        assertEq(accepting.register(kmsSealedKeyDocument, ""), Fixtures.SIGNER);
        assertTrue(accepting.isActive(Fixtures.SIGNER, NO_PEERS));
        // A key that stays in its enclave registers there as in any registry.
        fields = Fixtures.payloadOf(evidence);
        fields.userData = Fixtures.keyReportData(stranger);
        assertEq(accepting.register(Builder.document(fields), ""), stranger);
    }

    function test_RegistryChecksKmsSealingForAnAttestedKey() public {
        // The generation document of a key that its enclave sealed with AWS KMS.
        bytes memory kmsSealedGeneration = Fixtures.read(Fixtures.KMS_SEALED_GENERATION);
        NitroDocument.Evidence memory evidence = harness.parse(kmsSealedGeneration);
        assertEq(
            abi.encode(evidence.kind, evidence.signer, evidence.timestampMs),
            abi.encode(Fixtures.KMS_SEALED_KEY_DOCUMENT, Fixtures.KMS_SEALED_SIGNER, Fixtures.KMS_SEALED_ISSUED_MS)
        );
        _warpMs(Fixtures.KMS_SEALED_ISSUED_MS);
        assertEq(
            registry.allowMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2), Fixtures.KMS_SEALED_MEASUREMENT
        );
        vm.expectRevert(ZkvmTeeRegistry.KmsSealedKeyNotAccepted.selector);
        registry.register(kmsSealedGeneration, "");

        ZkvmTeeTrustedRegistrarRegistry accepting = new ZkvmTeeTrustedRegistrarRegistry(address(this), HOUR_MS, true);
        accepting.grantRole(accepting.POLICY_ROLE(), address(this));
        accepting.grantRole(accepting.REGISTRAR_ROLE(), address(this));
        accepting.allowMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2);
        assertEq(accepting.register(kmsSealedGeneration, ""), Fixtures.KMS_SEALED_SIGNER);
        assertTrue(accepting.isActive(Fixtures.KMS_SEALED_SIGNER, NO_PEERS));
    }

    function test_DebugEnclavesRegisterOnlyOnceTheirMeasurementIsAllowed() public {
        // A debug enclave of the same EIF as `GENERATION`: its PCR0 to PCR2 are zeros.
        bytes memory debug = Fixtures.read(Fixtures.DEBUG_GENERATION);
        NitroDocument.Evidence memory evidence = harness.parse(debug);
        bytes32 debugMeasurement = Fixtures.DEBUG_MEASUREMENT;
        bytes memory zero = new bytes(48);
        assertEq(registry.nitroMeasurement(zero, zero, zero), debugMeasurement);
        assertEq(registry.nitroMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2), debugMeasurement);
        _warpMs(Fixtures.DEBUG_ISSUED_MS);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.MeasurementNotAllowed.selector, debugMeasurement));
        registry.register(debug, "");

        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.MeasurementAllowed(debugMeasurement, zero, zero, zero);
        assertEq(registry.allowMeasurement(zero, zero, zero), debugMeasurement);
        assertEq(registry.register(debug, ""), Fixtures.DEBUG_SIGNER);
        assertTrue(registry.isActive(Fixtures.DEBUG_SIGNER, NO_PEERS));

        // Withdrawn, it admits no more debug enclaves and stops their registered keys.
        registry.disallowMeasurement(debugMeasurement);
        Builder.Payload memory fields = Fixtures.payloadOf(evidence);
        fields.userData = Fixtures.keyReportData(stranger);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.MeasurementNotAllowed.selector, debugMeasurement));
        registry.register(Builder.document(fields), "");
        assertFalse(registry.isActive(Fixtures.DEBUG_SIGNER, NO_PEERS));
    }

    function test_RefusesDocumentsWithoutASigner() public {
        Builder.Payload memory fields = Fixtures.payload(Fixtures.SIGNER, Fixtures.ISSUED_MS);
        registry.allowMeasurement(fields.pcr0, fields.pcr1, fields.pcr2);
        // A key document names its signer by the 20 bytes after its kind, which `public_key` does not
        // replace: not by nothing, fewer or more bytes, or the zero address.
        fields.publicKey = abi.encodePacked(Fixtures.SIGNER);
        bytes[4] memory reportData = [
            abi.encodePacked(Fixtures.KEY_DOCUMENT),
            abi.encodePacked(Fixtures.KEY_DOCUMENT, bytes19(bytes20(Fixtures.SIGNER))),
            abi.encodePacked(Fixtures.keyReportData(Fixtures.SIGNER), uint8(0)),
            Fixtures.keyReportData(address(0))
        ];
        for (uint256 i; i < reportData.length; ++i) {
            fields.userData = reportData[i];
            vm.expectRevert(ZkvmTeeRegistry.NoSigner.selector);
            registry.register(Builder.document(fields), "");
        }
    }

    function test_OnlyRolesChangeTheRegistry() public {
        bytes32 registrar = registry.REGISTRAR_ROLE();
        bytes32 policy = registry.POLICY_ROLE();
        bytes32 pauser = registry.PAUSER_ROLE();
        bytes32 revoker = registry.REVOKER_ROLE();
        address[] memory signers = new address[](1);
        signers[0] = Fixtures.SIGNER;
        vm.startPrank(stranger);
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, pauser)
        );
        registry.pause();
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, policy)
        );
        registry.unpause();
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, registrar)
        );
        registry.register(generation, "");
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, policy)
        );
        registry.disallowMeasurement(Fixtures.MEASUREMENT);
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, policy)
        );
        registry.setMaxAge(1);
        vm.expectRevert(
            abi.encodeWithSelector(IAccessControl.AccessControlUnauthorizedAccount.selector, stranger, revoker)
        );
        registry.revoke(signers);
        vm.stopPrank();
    }

    function _expiresAtMs(ZkvmTeeRegistry on, address signer) private view returns (uint64 expiresAtMs) {
        (, expiresAtMs,) = on.signers(signer);
    }

    function _nowMs() private view returns (uint64) {
        return uint64(vm.getBlockTimestamp() * 1000);
    }

    /// @dev Warp to the first second at or after `ms`.
    function _warpMs(uint64 ms) private {
        vm.warp((uint256(ms) + 999) / 1000);
    }
}
