// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

import {CborElement} from "nitro-validator/src/CborDecode.sol";
import {ICertManager} from "nitro-validator/src/ICertManager.sol";
import {ZkvmTeeRegistry} from "./ZkvmTeeRegistry.sol";

/// @dev Interface to the separately built base/nitro-validator contracts, which compile without via-IR.
interface INitroValidator {
    /// @dev `NitroValidator.Ptrs`: where each payload field lies in the to-be-signed bytes.
    struct Ptrs {
        CborElement moduleId;
        uint64 timestamp;
        CborElement digest;
        CborElement[] pcrs;
        CborElement cert;
        CborElement[] cabundle;
        CborElement publicKey;
        CborElement userData;
        CborElement nonce;
    }

    function certManager() external view returns (ICertManager);

    function decodeAttestationTbs(bytes memory attestation)
        external
        pure
        returns (bytes memory attestationTbs, bytes memory signature);

    function validateAttestationWithHints(
        bytes memory attestationTbs,
        bytes memory signature,
        bytes memory attestationSigHints
    ) external returns (Ptrs memory);
}

/// @notice Permissionless registration of enclave keys authenticated onchain by base/nitro-validator.
///
/// @dev Before registration, cache the certificate chain in `CertManager`: each CA below the
/// pinned AWS Nitro root through `verifyCACertWithHints`, then the leaf through
/// `verifyClientCertWithHints`. Supply the document signature's P-384 hints as the registration
/// proof. The verifier checks these modular inverses, so invalid hints cannot authenticate a document.
///
/// The validator authenticates the signature and this registry reads fields with `NitroDocument`.
/// That parser requires the NSM's envelope, including an empty unprotected header and minimal
/// byte-string lengths, so both parsers identify the same signed payload.
///
/// `CertManager` requires certificates to be valid at the current block time. Register on each
/// chain before the leaf expires, normally about three hours after key generation. `CertManager`'s
/// owner and revoker are trusted: the revoker disables certificates and the owner can reverse that.
contract ZkvmTeeNitroValidatorRegistry is ZkvmTeeRegistry {
    INitroValidator public immutable VALIDATOR;
    ICertManager public immutable CERT_MANAGER;

    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_, INitroValidator validator)
        ZkvmTeeRegistry(admin, maxAgeMs_, acceptsKmsSealedKeys_)
    {
        VALIDATOR = validator;
        CERT_MANAGER = validator.certManager();
    }

    function _authenticate(bytes calldata document, bytes calldata hints) internal override {
        (bytes memory tbs, bytes memory signature) = VALIDATOR.decodeAttestationTbs(document);
        // The validator reverts unless the document verifies; the registry parses the fields itself.
        // forge-lint: disable-next-line(unused-return)
        VALIDATOR.validateAttestationWithHints(tbs, signature, hints);
    }
}
