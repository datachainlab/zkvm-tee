// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {Test, console} from "forge-std/Test.sol";
import {CborDecode} from "nitro-validator/src/CborDecode.sol";
import {ICertManager} from "nitro-validator/src/ICertManager.sol";
import {ZkvmTeeRegistry} from "../src/ZkvmTeeRegistry.sol";
import {INitroValidator, ZkvmTeeNitroValidatorRegistry} from "../src/ZkvmTeeNitroValidatorRegistry.sol";
import {NitroDocument} from "../src/libraries/NitroDocument.sol";
import {Fixtures, NitroDocumentHarness} from "./utils/Fixtures.sol";

/// @dev `NitroValidatorParser`, with SHA-384, and nitro-validator's hint collector (`test/utils/NitroValidatorBuild.sol`).
interface INitroValidatorParser {
    function parse(bytes memory attestationTbs) external pure returns (INitroValidator.Ptrs memory);

    function sha384(bytes memory data) external pure returns (bytes memory);
}

interface IHintCollector {
    function collectCertSignatureHints(bytes memory certificate, bytes memory parentPubKey)
        external
        returns (bytes memory);

    function collectVerifyHints(bytes memory hash, bytes memory signature, bytes memory pubKey)
        external
        returns (bytes memory hints);
}

/// @dev `ZkvmTeeNitroValidatorRegistry` with zkvm-tee's own generation documents: nitro-validator's
/// contracts, deployed from their own build, verify the document and its certificate chain
/// onchain. The hints are collected in the EVM, as nitro-validator's tests do. The envelope, the
/// leaf's validity and the measurement policy are compared with the Rust model in
/// `contracts/integration/tests/nitro_validator.rs`.
contract ZkvmTeeNitroValidatorRegistryTest is Test {
    using CborDecode for bytes;

    uint64 private constant HOUR_MS = 3_600_000;
    uint64 private constant DAY_MS = 24 * HOUR_MS;
    uint64 private constant NO_PEERS = type(uint64).max;
    /// @dev EIP-7825's limit on one transaction, which the registration must stay within.
    uint256 private constant TX_CAP = 16_777_216;

    ICertManager private certManager;
    INitroValidator private validator;
    INitroValidatorParser private parser;
    IHintCollector private collector;
    ZkvmTeeNitroValidatorRegistry private registry;
    NitroDocumentHarness private harness;
    bytes private generation;

    function setUp() public {
        address p384 = deployCode("out/P384Verifier.sol/P384Verifier.json");
        certManager = ICertManager(
            deployCode("out/CertManager.sol/CertManager.json", abi.encode(p384, address(this), address(this)))
        );
        validator =
            INitroValidator(deployCode("out/NitroValidator.sol/NitroValidator.json", abi.encode(certManager, p384)));
        parser = INitroValidatorParser(
            deployCode("out/NitroValidatorBuild.sol/NitroValidatorParser.json", abi.encode(certManager, p384))
        );
        collector = IHintCollector(deployCode("out/HintedNitroTestHelpers.sol/P384HintCollector.json"));
        // A key lifetime of a day, beyond the leaf's three hours.
        registry = new ZkvmTeeNitroValidatorRegistry(address(this), DAY_MS, false, validator);
        registry.grantRole(registry.POLICY_ROLE(), address(this));
        harness = new NitroDocumentHarness();
        generation = Fixtures.read(Fixtures.GENERATION);
        NitroDocument.Evidence memory evidence = harness.parse(generation);
        registry.allowMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2);
        // A minute after the document was issued.
        vm.warp(Fixtures.ISSUED_MS / 1000 + 60);
    }

    function test_RegistersZkvmTeeOwnDocumentsVerifiedOnchain() public {
        bytes memory hints = _cacheChain(generation);
        assertEq(address(registry.CERT_MANAGER()), address(certManager));
        vm.expectEmit(address(registry));
        emit ZkvmTeeRegistry.SignerRegistered(Fixtures.SIGNER, Fixtures.MEASUREMENT, Fixtures.ISSUED_MS, generation);
        uint256 gas = gasleft();
        assertEq(registry.register(generation, hints), Fixtures.SIGNER);
        gas -= gasleft();
        console.log("register, nitro-validator", gas);
        assertLe(gas, TX_CAP);
        assertTrue(registry.isActive(Fixtures.SIGNER, NO_PEERS));
        // The key lifetime runs from the document, beyond the certificates.
        (bytes32 measurement, uint64 expiresAtMs,) = registry.signers(Fixtures.SIGNER);
        assertEq(expiresAtMs, Fixtures.ISSUED_MS + DAY_MS);
        assertEq(measurement, Fixtures.MEASUREMENT);
        vm.expectRevert(abi.encodeWithSelector(ZkvmTeeRegistry.AlreadyRegistered.selector, Fixtures.SIGNER));
        registry.register(generation, hints);
    }

    function test_RegistersOnlyWhatTheValidatorVerifies() public {
        // Without its chain cached, a document does not verify, whatever the hints.
        vm.expectRevert();
        registry.register(generation, "");
        bytes memory hints = _cacheChain(generation);
        // Wrong hints and a changed document are refused.
        bytes memory wrong = bytes.concat(hints);
        wrong[7] ^= 0x01;
        vm.expectRevert();
        registry.register(generation, wrong);
        bytes memory changed = bytes.concat(generation);
        changed[changed.length - 200] ^= 0x01;
        vm.expectRevert();
        registry.register(changed, hints);
        assertEq(registry.register(generation, hints), Fixtures.SIGNER);
    }

    /// @dev Cache `document`'s certificate chain, as a submitter does before `register`, and return
    /// the hints for its signature.
    function _cacheChain(bytes memory document) private returns (bytes memory) {
        (bytes memory tbs, bytes memory signature) = validator.decodeAttestationTbs(document);
        INitroValidator.Ptrs memory ptrs = parser.parse(tbs);
        bytes32 parent = keccak256(tbs.slice(ptrs.cabundle[0]));
        for (uint256 i = 1; i < ptrs.cabundle.length; ++i) {
            bytes memory ca = tbs.slice(ptrs.cabundle[i]);
            bytes memory hints = collector.collectCertSignatureHints(ca, certManager.loadVerified(parent).pubKey);
            parent = certManager.verifyCACertWithHints(ca, parent, hints);
        }
        bytes memory leaf = tbs.slice(ptrs.cert);
        bytes memory leafHints = collector.collectCertSignatureHints(leaf, certManager.loadVerified(parent).pubKey);
        bytes memory leafKey = certManager.verifyClientCertWithHints(leaf, parent, leafHints).pubKey;
        return collector.collectVerifyHints(parser.sha384(tbs), signature, leafKey);
    }
}
