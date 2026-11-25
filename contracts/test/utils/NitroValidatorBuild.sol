// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.34;

// Builds base/nitro-validator's contracts and its hint collector under their own compiler profile
// (foundry.toml), so that tests deploy them from their artifacts.
import {CertManager} from "nitro-validator/src/CertManager.sol";
import {NitroValidator} from "nitro-validator/src/NitroValidator.sol";
import {P384Verifier} from "nitro-validator/src/P384Verifier.sol";
import {Sha2Ext} from "nitro-validator/src/Sha2Ext.sol";
// forge-lint: disable-next-line(unused-import)
import {P384HintCollector} from "nitro-validator/test/helpers/HintedNitroTestHelpers.sol";

/// @dev Exposes the validator's parser and its SHA-384, which compiles only without via-IR too, for
/// tests that cache a document's certificate chain and collect its hints.
contract NitroValidatorParser is NitroValidator {
    constructor(CertManager certManager_, P384Verifier p384Verifier_) NitroValidator(certManager_, p384Verifier_) {}

    function parse(bytes memory attestationTbs) external pure returns (Ptrs memory) {
        return _parseAttestation(attestationTbs);
    }

    function sha384(bytes memory data) external pure returns (bytes memory) {
        return Sha2Ext.sha384(data, 0, data.length);
    }
}
