// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {AccessControl} from "openzeppelin-contracts/contracts/access/AccessControl.sol";
import {Math} from "openzeppelin-contracts/contracts/utils/math/Math.sol";
import {SafeCast} from "openzeppelin-contracts/contracts/utils/math/SafeCast.sol";
import {IZkvmTeeRegistry} from "./IZkvmTeeRegistry.sol";
import {NitroDocument} from "./libraries/NitroDocument.sol";

/// @notice Registry of receipt-signing keys attested by AWS Nitro Enclaves.
/// @dev Derived contracts authenticate each key document through `_authenticate`. This registry
/// then checks its encoding, measurement, report-data kind, signer address, whether a sealed key
/// registers, and lifetime in the same order as `zkvm_tee_attest::Policy::admit`. Registration
/// emits the complete document for audit.
///
/// A key registers once. Its measurement and expiry remain fixed; its measurement must stay
/// allowed for receipts to be accepted. Disallowing a measurement stops all its keys, while
/// `revoke` permanently stops individual keys. Pausing stops all registration and acceptance.
/// Key expiry uses `maxAgeMs` at registration; peer evidence uses its current value at verification.
abstract contract ZkvmTeeRegistry is AccessControl, IZkvmTeeRegistry {
    /// @dev Allows and disallows measurements, sets the key lifetime, and resumes a paused registry.
    bytes32 public constant POLICY_ROLE = keccak256("zkvm-tee.registry.policy");
    /// @dev Pauses the registry. It cannot resume it, so a stolen pauser key can only stop it.
    bytes32 public constant PAUSER_ROLE = keccak256("zkvm-tee.registry.pauser");
    /// @dev Revokes keys. Like the pauser, it can only stop keys, never register them.
    bytes32 public constant REVOKER_ROLE = keccak256("zkvm-tee.registry.revoker");

    bytes32 internal constant MEASUREMENT_NITRO = keccak256("zkvm-tee.measurement.nitro.v1");
    /// @dev The kinds of the report data of the documents that register a key, its first byte;
    /// the signer's address follows. A key document is of a key that never leaves its enclave. A
    /// sealed key's document is of a key that its enclave gave its host sealed, with AWS KMS.
    uint8 internal constant KEY_DOCUMENT = 1;
    uint8 internal constant SEALED_KEY_DOCUMENT = 2;
    uint256 internal constant PCR_LENGTH = 48;

    struct Signer {
        /// @dev Enclave measurement attested at registration. It must remain allowed.
        bytes32 measurement;
        /// @dev Exclusive expiry in Unix milliseconds, fixed at registration. Zero for an unknown key.
        uint64 expiresAtMs;
        /// @dev Permanent revocation, including keys revoked before registration.
        bool revoked;
    }

    /// @dev Whether sealed keys register. Such a key also relies on AWS KMS and on the key policy
    /// that its enclave gave the KMS key.
    bool public immutable ACCEPTS_SEALED_KEYS;
    mapping(bytes32 measurement => bool) public isMeasurementAllowed;
    /// @dev Evidence lifetime in milliseconds: evidence counts until its issue time plus this value,
    /// saturating, so `type(uint64).max` means that it never expires. It is never zero. Applies to
    /// new registrations and to peer evidence at every verification.
    uint64 public maxAgeMs;
    /// @dev While set, nothing registers and no signer is active. It shares the slot of `maxAgeMs`,
    /// which `isActive` reads anyway.
    bool public paused;
    mapping(address signer => Signer) public signers;

    event MeasurementAllowed(bytes32 indexed measurement, bytes pcr0, bytes pcr1, bytes pcr2);
    event MeasurementDisallowed(bytes32 indexed measurement);
    event MaxAgeSet(uint64 maxAgeMs);
    /// @dev Includes the complete attestation document as submitted.
    event SignerRegistered(address indexed signer, bytes32 indexed measurement, uint64 issuedAtMs, bytes document);
    event SignerRevoked(address indexed signer);
    event Paused(address account);
    event Unpaused(address account);

    /// @dev The registry is paused.
    error EnforcedPause();
    /// @dev The registry is not paused.
    error ExpectedPause();
    /// @dev The key lifetime is zero, under which every key would expire as it registers.
    error InvalidMaxAge();
    error InvalidPcr();
    error MeasurementNotAllowed(bytes32 measurement);
    /// @dev The key document names no signer: not 20 bytes after its kind, or the zero address.
    error NoSigner();
    /// @dev The report data is not a key document's: its kind is another.
    error BindingMismatch();
    /// @dev The document is a sealed key's, and this registry registers no sealed key.
    error SealedKeyNotAccepted();
    error IssuedInFuture(uint64 issuedAtMs, uint256 nowMs);
    error Expired(uint64 expiresAtMs, uint256 nowMs);
    /// @dev The key was revoked: it never registers again.
    error Revoked(address signer);
    /// @dev The key registered already: a key registers once.
    error AlreadyRegistered(address signer);

    constructor(address admin, uint64 maxAgeMs_, bool acceptsSealedKeys_) {
        _grantRole(DEFAULT_ADMIN_ROLE, admin);
        _setMaxAge(maxAgeMs_);
        ACCEPTS_SEALED_KEYS = acceptsSealedKeys_;
    }

    /// @dev `keccak256(MEASUREMENT_NITRO || pcr0 || pcr1 || pcr2)`, as `Measurement::digest` in Rust.
    function nitroMeasurement(bytes memory pcr0, bytes memory pcr1, bytes memory pcr2) public pure returns (bytes32) {
        if (pcr0.length != PCR_LENGTH || pcr1.length != PCR_LENGTH || pcr2.length != PCR_LENGTH) revert InvalidPcr();
        // Each PCR is PCR_LENGTH bytes, so no two triples pack alike.
        // forge-lint: disable-next-line(encode-packed-collision)
        return keccak256(abi.encodePacked(MEASUREMENT_NITRO, pcr0, pcr1, pcr2));
    }

    /// @dev Allow new registrations and restore unexpired, unrevoked keys of this measurement
    /// when the registry is not paused. Three zero PCRs admit every debug enclave: their image
    /// is not identified and their memory is exposed to the host. Allow those only for development.
    function allowMeasurement(bytes calldata pcr0, bytes calldata pcr1, bytes calldata pcr2)
        external
        onlyRole(POLICY_ROLE)
        returns (bytes32 measurement)
    {
        measurement = nitroMeasurement(pcr0, pcr1, pcr2);
        isMeasurementAllowed[measurement] = true;
        emit MeasurementAllowed(measurement, pcr0, pcr1, pcr2);
    }

    /// @dev Refuses this image's documents and deactivates all its registered keys. Allowing the
    /// measurement again restores only unexpired, unrevoked keys; use `revoke` to stop keys for good.
    function disallowMeasurement(bytes32 measurement) external onlyRole(POLICY_ROLE) {
        isMeasurementAllowed[measurement] = false;
        emit MeasurementDisallowed(measurement);
    }

    /// @dev Update the lifetime for new registrations and all peer evidence. Existing keys keep
    /// their expiry; deactivate them through revocation, measurement policy, or pause instead.
    function setMaxAge(uint64 maxAgeMs_) external onlyRole(POLICY_ROLE) {
        _setMaxAge(maxAgeMs_);
    }

    /// @dev Permanently deactivate these keys, registered or not. They cannot register again,
    /// and neither reallowing their measurement nor unpausing restores them.
    function revoke(address[] calldata signers_) external onlyRole(REVOKER_ROLE) {
        for (uint256 i; i < signers_.length; ++i) {
            signers[signers_[i]].revoked = true;
            emit SignerRevoked(signers_[i]);
        }
    }

    /// @dev Stop registration and acceptance at once. Revocation and policy changes still work.
    function pause() external onlyRole(PAUSER_ROLE) {
        if (paused) revert EnforcedPause();
        paused = true;
        emit Paused(_msgSender());
    }

    /// @dev Resume registration and acceptance. Every unexpired, unrevoked signer of an allowed
    /// measurement is active again at once, so revoke first those that must stay stopped.
    function unpause() external onlyRole(POLICY_ROLE) {
        if (!paused) revert ExpectedPause();
        paused = false;
        emit Unpaused(_msgSender());
    }

    /// @dev Authenticate a key document and record its signer, measurement, and expiry under the
    /// current policy. `_authenticate` defines the required proof and caller authorization.
    /// Every later registration of the same key reverts, including the same document again.
    // Times are checked against the chain's, which zkvm-tee trusts.
    // forge-lint: disable-next-item(block-timestamp)
    function register(bytes calldata document, bytes calldata proof) external returns (address signer) {
        if (paused) revert EnforcedPause();
        _authenticate(document, proof);
        NitroDocument.Evidence memory evidence = NitroDocument.parse(document);
        bytes32 measurement = nitroMeasurement(evidence.pcr0, evidence.pcr1, evidence.pcr2);
        if (!isMeasurementAllowed[measurement]) revert MeasurementNotAllowed(measurement);
        uint8 kind = evidence.kind;
        if (kind != KEY_DOCUMENT && kind != SEALED_KEY_DOCUMENT) revert BindingMismatch();
        signer = evidence.signer;
        if (signer == address(0)) revert NoSigner();
        if (kind == SEALED_KEY_DOCUMENT && !ACCEPTS_SEALED_KEYS) revert SealedKeyNotAccepted();
        uint256 nowMs = block.timestamp * 1000;
        uint64 issuedAtMs = evidence.timestampMs;
        if (issuedAtMs > nowMs) revert IssuedInFuture(issuedAtMs, nowMs);
        uint64 expiry = _expiry(maxAgeMs, issuedAtMs);
        if (nowMs >= expiry) revert Expired(expiry, nowMs);
        Signer storage known = signers[signer];
        if (known.revoked) revert Revoked(signer);
        if (known.expiresAtMs != 0) revert AlreadyRegistered(signer);
        known.expiresAtMs = expiry;
        known.measurement = measurement;
        // `_authenticate` calls only contracts fixed at deployment, which do not call back.
        // forge-lint: disable-next-line(reentrancy-events)
        emit SignerRegistered(signer, measurement, issuedAtMs, document);
    }

    /// @inheritdoc IZkvmTeeRegistry
    // Times are checked against the chain's, which zkvm-tee trusts.
    // forge-lint: disable-next-item(block-timestamp)
    function isActive(address signer, uint64 peersOldestMs) external view override returns (bool) {
        Signer storage known = signers[signer];
        uint256 nowMs = block.timestamp * 1000;
        // The key's own document was issued not after its registration. An unknown key expires at 0.
        return !paused && !known.revoked && nowMs < known.expiresAtMs && isMeasurementAllowed[known.measurement]
            && nowMs < _expiry(maxAgeMs, peersOldestMs);
    }

    /// @dev Must authenticate the document under the AWS Nitro root, or revert: by verifying its
    /// COSE signature and certificate chain, or by trusting a role that verifies them.
    function _authenticate(bytes calldata document, bytes calldata proof) internal virtual;

    function _setMaxAge(uint64 maxAgeMs_) private {
        if (maxAgeMs_ == 0) revert InvalidMaxAge();
        maxAgeMs = maxAgeMs_;
        emit MaxAgeSet(maxAgeMs_);
    }

    /// @dev `issuedAtMs + k`, saturating like the Rust model (`zkvm_tee_attest::expiry`).
    function _expiry(uint64 k, uint64 issuedAtMs) private pure returns (uint64) {
        return SafeCast.toUint64(Math.min(uint256(issuedAtMs) + k, type(uint64).max));
    }
}
