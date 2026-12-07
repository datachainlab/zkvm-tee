///Module containing a contract's types and functions.
/**

```solidity
library NitroDocument {
    enum Reason { TooLarge, NotNsmEnvelope, SignatureLength, BytesAfterDocument, PayloadNotMap, BytesAfterPayload, DigestNotSha384, NoModuleId, NoTimestamp, NoPcrs, NoCertificate, NoCabundle, EmptyModuleId, TimestampNotPositive, EmptyCertificate, PcrsNotMap, PcrIndex, PcrTwice, PcrLength, CabundleNotArray, CabundleTooLong, EmptyCabundleCertificate, EmptyCabundle, ByteStringLength, NoUserData, MissingPcr, FieldTwice, TruncatedItem, ReservedArgument, TruncatedArgument, NotByteString, NotTextString, TruncatedString, TruncatedContainer, TooDeep }
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod NitroDocument {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    /**```solidity
    enum Reason { TooLarge, NotNsmEnvelope, SignatureLength, BytesAfterDocument, PayloadNotMap, BytesAfterPayload, DigestNotSha384, NoModuleId, NoTimestamp, NoPcrs, NoCertificate, NoCabundle, EmptyModuleId, TimestampNotPositive, EmptyCertificate, PcrsNotMap, PcrIndex, PcrTwice, PcrLength, CabundleNotArray, CabundleTooLong, EmptyCabundleCertificate, EmptyCabundle, ByteStringLength, NoUserData, MissingPcr, FieldTwice, TruncatedItem, ReservedArgument, TruncatedArgument, NotByteString, NotTextString, TruncatedString, TruncatedContainer, TooDeep }
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum Reason {
        TooLarge,
        NotNsmEnvelope,
        SignatureLength,
        BytesAfterDocument,
        PayloadNotMap,
        BytesAfterPayload,
        DigestNotSha384,
        NoModuleId,
        NoTimestamp,
        NoPcrs,
        NoCertificate,
        NoCabundle,
        EmptyModuleId,
        TimestampNotPositive,
        EmptyCertificate,
        PcrsNotMap,
        PcrIndex,
        PcrTwice,
        PcrLength,
        CabundleNotArray,
        CabundleTooLong,
        EmptyCabundleCertificate,
        EmptyCabundle,
        ByteStringLength,
        NoUserData,
        MissingPcr,
        FieldTwice,
        TruncatedItem,
        ReservedArgument,
        TruncatedArgument,
        NotByteString,
        NotTextString,
        TruncatedString,
        TruncatedContainer,
        TooDeep,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl ::core::convert::From<Reason> for u8 {
            #[inline]
            fn from(v: Reason) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for Reason {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::TooLarge),
                    1u8 => ::core::result::Result::Ok(Self::NotNsmEnvelope),
                    2u8 => ::core::result::Result::Ok(Self::SignatureLength),
                    3u8 => ::core::result::Result::Ok(Self::BytesAfterDocument),
                    4u8 => ::core::result::Result::Ok(Self::PayloadNotMap),
                    5u8 => ::core::result::Result::Ok(Self::BytesAfterPayload),
                    6u8 => ::core::result::Result::Ok(Self::DigestNotSha384),
                    7u8 => ::core::result::Result::Ok(Self::NoModuleId),
                    8u8 => ::core::result::Result::Ok(Self::NoTimestamp),
                    9u8 => ::core::result::Result::Ok(Self::NoPcrs),
                    10u8 => ::core::result::Result::Ok(Self::NoCertificate),
                    11u8 => ::core::result::Result::Ok(Self::NoCabundle),
                    12u8 => ::core::result::Result::Ok(Self::EmptyModuleId),
                    13u8 => ::core::result::Result::Ok(Self::TimestampNotPositive),
                    14u8 => ::core::result::Result::Ok(Self::EmptyCertificate),
                    15u8 => ::core::result::Result::Ok(Self::PcrsNotMap),
                    16u8 => ::core::result::Result::Ok(Self::PcrIndex),
                    17u8 => ::core::result::Result::Ok(Self::PcrTwice),
                    18u8 => ::core::result::Result::Ok(Self::PcrLength),
                    19u8 => ::core::result::Result::Ok(Self::CabundleNotArray),
                    20u8 => ::core::result::Result::Ok(Self::CabundleTooLong),
                    21u8 => ::core::result::Result::Ok(Self::EmptyCabundleCertificate),
                    22u8 => ::core::result::Result::Ok(Self::EmptyCabundle),
                    23u8 => ::core::result::Result::Ok(Self::ByteStringLength),
                    24u8 => ::core::result::Result::Ok(Self::NoUserData),
                    25u8 => ::core::result::Result::Ok(Self::MissingPcr),
                    26u8 => ::core::result::Result::Ok(Self::FieldTwice),
                    27u8 => ::core::result::Result::Ok(Self::TruncatedItem),
                    28u8 => ::core::result::Result::Ok(Self::ReservedArgument),
                    29u8 => ::core::result::Result::Ok(Self::TruncatedArgument),
                    30u8 => ::core::result::Result::Ok(Self::NotByteString),
                    31u8 => ::core::result::Result::Ok(Self::NotTextString),
                    32u8 => ::core::result::Result::Ok(Self::TruncatedString),
                    33u8 => ::core::result::Result::Ok(Self::TruncatedContainer),
                    34u8 => ::core::result::Result::Ok(Self::TooDeep),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "Reason",
                            value,
                            max: 34u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for Reason {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Reason> for Reason {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::Token<'_>
            {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::eip712_data_word(
                    &(*self as u8),
                )
            }
            #[inline]
            fn stv_abi_encode_packed_to(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Reason {
            type RustType = Reason;
            type Token<'a> =
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str =
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> =
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::type_check(
                    token,
                )?;
                <Self as ::core::convert::TryFrom<u8>>::try_from(
                    <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::detokenize(
                        *token,
                    ),
                )
                .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<u8>>::try_from(
                    <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::detokenize(
                        token,
                    ),
                )
                .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Reason {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(rust: &Self::RustType) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<8> as alloy_sol_types::EventTopic>::encode_topic(
                    &(*rust as u8),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for Reason {
            const COUNT: usize = 35usize;
        }
    };
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`NitroDocument`](self) contract instance.

    See the [wrapper's documentation](`NitroDocumentInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> NitroDocumentInstance<P, N> {
        NitroDocumentInstance::<P, N>::new(address, __provider)
    }
    /**A [`NitroDocument`](self) instance.

    Contains type-safe methods for interacting with an on-chain instance of the
    [`NitroDocument`](self) contract located at a given `address`, using a given
    provider `P`.

    If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
    documentation on how to provide it), the `deploy` and `deploy_builder` methods can
    be used to deploy a new instance of the contract.

    See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct NitroDocumentInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for NitroDocumentInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("NitroDocumentInstance")
                .field(&self.address)
                .finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        NitroDocumentInstance<P, N>
    {
        /**Creates a new wrapper around an on-chain [`NitroDocument`](self) contract instance.

        See the [wrapper's documentation](`NitroDocumentInstance`) for more details.*/
        #[inline]
        pub const fn new(address: alloy_sol_types::private::Address, __provider: P) -> Self {
            Self {
                address,
                provider: __provider,
                _network: ::core::marker::PhantomData,
            }
        }
        /// Returns a reference to the address.
        #[inline]
        pub const fn address(&self) -> &alloy_sol_types::private::Address {
            &self.address
        }
        /// Sets the address.
        #[inline]
        pub fn set_address(&mut self, address: alloy_sol_types::private::Address) {
            self.address = address;
        }
        /// Sets the address and returns `self`.
        pub fn at(mut self, address: alloy_sol_types::private::Address) -> Self {
            self.set_address(address);
            self
        }
        /// Returns a reference to the provider.
        #[inline]
        pub const fn provider(&self) -> &P {
            &self.provider
        }
    }
    impl<P: ::core::clone::Clone, N> NitroDocumentInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> NitroDocumentInstance<P, N> {
            NitroDocumentInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        NitroDocumentInstance<P, N>
    {
        /// Creates a new call builder using this contract instance's provider and address.
        ///
        /// Note that the call can be any function call, not just those defined in this
        /// contract. Prefer using the other methods for building type-safe contract calls.
        pub fn call_builder<C: alloy_sol_types::SolCall>(
            &self,
            call: &C,
        ) -> alloy_contract::SolCallBuilder<&P, C, N> {
            alloy_contract::SolCallBuilder::new_sol(&self.provider, &self.address, call)
        }
    }
    /// Event filters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        NitroDocumentInstance<P, N>
    {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
    }
}
/**

Generated by the following Solidity interface...
```solidity
library NitroDocument {
    enum Reason { TooLarge, NotNsmEnvelope, SignatureLength, BytesAfterDocument, PayloadNotMap, BytesAfterPayload, DigestNotSha384, NoModuleId, NoTimestamp, NoPcrs, NoCertificate, NoCabundle, EmptyModuleId, TimestampNotPositive, EmptyCertificate, PcrsNotMap, PcrIndex, PcrTwice, PcrLength, CabundleNotArray, CabundleTooLong, EmptyCabundleCertificate, EmptyCabundle, ByteStringLength, NoUserData, MissingPcr, FieldTwice, TruncatedItem, ReservedArgument, TruncatedArgument, NotByteString, NotTextString, TruncatedString, TruncatedContainer, TooDeep }
}

interface ZkvmTeeNitroValidatorRegistry {
    error AccessControlBadConfirmation();
    error AccessControlUnauthorizedAccount(address account, bytes32 neededRole);
    error AlreadyRegistered(address signer);
    error BindingMismatch();
    error EnforcedPause();
    error ExpectedPause();
    error Expired(uint64 expiresAtMs, uint256 nowMs);
    error InvalidMaxAge();
    error InvalidPcr();
    error IssuedInFuture(uint64 issuedAtMs, uint256 nowMs);
    error KmsSealedKeyNotAccepted();
    error MalformedDocument(NitroDocument.Reason reason);
    error MeasurementNotAllowed(bytes32 measurement);
    error NoSigner();
    error Revoked(address signer);
    error SafeCastOverflowedUintDowncast(uint8 bits, uint256 value);

    event MaxAgeSet(uint64 maxAgeMs);
    event MeasurementAllowed(bytes32 indexed measurement, bytes pcr0, bytes pcr1, bytes pcr2);
    event MeasurementDisallowed(bytes32 indexed measurement);
    event Paused(address account);
    event RoleAdminChanged(bytes32 indexed role, bytes32 indexed previousAdminRole, bytes32 indexed newAdminRole);
    event RoleGranted(bytes32 indexed role, address indexed account, address indexed sender);
    event RoleRevoked(bytes32 indexed role, address indexed account, address indexed sender);
    event SignerRegistered(address indexed signer, bytes32 indexed measurement, uint64 issuedAtMs, bytes document);
    event SignerRevoked(address indexed signer);
    event Unpaused(address account);

    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_, address validator);

    function ACCEPTS_KMS_SEALED_KEYS() external view returns (bool);
    function CERT_MANAGER() external view returns (address);
    function DEFAULT_ADMIN_ROLE() external view returns (bytes32);
    function PAUSER_ROLE() external view returns (bytes32);
    function POLICY_ROLE() external view returns (bytes32);
    function REVOKER_ROLE() external view returns (bytes32);
    function VALIDATOR() external view returns (address);
    function allowMeasurement(bytes memory pcr0, bytes memory pcr1, bytes memory pcr2) external returns (bytes32 measurement);
    function disallowMeasurement(bytes32 measurement) external;
    function getRoleAdmin(bytes32 role) external view returns (bytes32);
    function grantRole(bytes32 role, address account) external;
    function hasRole(bytes32 role, address account) external view returns (bool);
    function isActive(address signer, uint64 peersOldestMs) external view returns (bool);
    function isMeasurementAllowed(bytes32 measurement) external view returns (bool);
    function maxAgeMs() external view returns (uint64);
    function nitroMeasurement(bytes memory pcr0, bytes memory pcr1, bytes memory pcr2) external pure returns (bytes32);
    function pause() external;
    function paused() external view returns (bool);
    function register(bytes memory document, bytes memory proof) external returns (address signer);
    function renounceRole(bytes32 role, address callerConfirmation) external;
    function revoke(address[] memory signers_) external;
    function revokeRole(bytes32 role, address account) external;
    function setMaxAge(uint64 maxAgeMs_) external;
    function signers(address signer) external view returns (bytes32 measurement, uint64 expiresAtMs, bool revoked);
    function supportsInterface(bytes4 interfaceId) external view returns (bool);
    function unpause() external;
}
```

...which was generated by the following JSON ABI:
```json
[
  {
    "type": "constructor",
    "inputs": [
      {
        "name": "admin",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "maxAgeMs_",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "acceptsKmsSealedKeys_",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "validator",
        "type": "address",
        "internalType": "contract INitroValidator"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "ACCEPTS_KMS_SEALED_KEYS",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "CERT_MANAGER",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "contract ICertManager"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "DEFAULT_ADMIN_ROLE",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "PAUSER_ROLE",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "POLICY_ROLE",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "REVOKER_ROLE",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "VALIDATOR",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "contract INitroValidator"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "allowMeasurement",
    "inputs": [
      {
        "name": "pcr0",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "pcr1",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "pcr2",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "disallowMeasurement",
    "inputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "getRoleAdmin",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "grantRole",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "hasRole",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "isActive",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "peersOldestMs",
        "type": "uint64",
        "internalType": "uint64"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "isMeasurementAllowed",
    "inputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "maxAgeMs",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "uint64",
        "internalType": "uint64"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "nitroMeasurement",
    "inputs": [
      {
        "name": "pcr0",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "pcr1",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "pcr2",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "pure"
  },
  {
    "type": "function",
    "name": "pause",
    "inputs": [],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "paused",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "register",
    "inputs": [
      {
        "name": "document",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "proof",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [
      {
        "name": "signer",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "renounceRole",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "callerConfirmation",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "revoke",
    "inputs": [
      {
        "name": "signers_",
        "type": "address[]",
        "internalType": "address[]"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "revokeRole",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "setMaxAge",
    "inputs": [
      {
        "name": "maxAgeMs_",
        "type": "uint64",
        "internalType": "uint64"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "signers",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "expiresAtMs",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "revoked",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "supportsInterface",
    "inputs": [
      {
        "name": "interfaceId",
        "type": "bytes4",
        "internalType": "bytes4"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "unpause",
    "inputs": [],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "event",
    "name": "MaxAgeSet",
    "inputs": [
      {
        "name": "maxAgeMs",
        "type": "uint64",
        "indexed": false,
        "internalType": "uint64"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "MeasurementAllowed",
    "inputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "pcr0",
        "type": "bytes",
        "indexed": false,
        "internalType": "bytes"
      },
      {
        "name": "pcr1",
        "type": "bytes",
        "indexed": false,
        "internalType": "bytes"
      },
      {
        "name": "pcr2",
        "type": "bytes",
        "indexed": false,
        "internalType": "bytes"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "MeasurementDisallowed",
    "inputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "Paused",
    "inputs": [
      {
        "name": "account",
        "type": "address",
        "indexed": false,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "RoleAdminChanged",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "previousAdminRole",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "newAdminRole",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "RoleGranted",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "sender",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "RoleRevoked",
    "inputs": [
      {
        "name": "role",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "sender",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "SignerRegistered",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "measurement",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "issuedAtMs",
        "type": "uint64",
        "indexed": false,
        "internalType": "uint64"
      },
      {
        "name": "document",
        "type": "bytes",
        "indexed": false,
        "internalType": "bytes"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "SignerRevoked",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "Unpaused",
    "inputs": [
      {
        "name": "account",
        "type": "address",
        "indexed": false,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "error",
    "name": "AccessControlBadConfirmation",
    "inputs": []
  },
  {
    "type": "error",
    "name": "AccessControlUnauthorizedAccount",
    "inputs": [
      {
        "name": "account",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "neededRole",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ]
  },
  {
    "type": "error",
    "name": "AlreadyRegistered",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "BindingMismatch",
    "inputs": []
  },
  {
    "type": "error",
    "name": "EnforcedPause",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ExpectedPause",
    "inputs": []
  },
  {
    "type": "error",
    "name": "Expired",
    "inputs": [
      {
        "name": "expiresAtMs",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "nowMs",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "InvalidMaxAge",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidPcr",
    "inputs": []
  },
  {
    "type": "error",
    "name": "IssuedInFuture",
    "inputs": [
      {
        "name": "issuedAtMs",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "nowMs",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "KmsSealedKeyNotAccepted",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MalformedDocument",
    "inputs": [
      {
        "name": "reason",
        "type": "uint8",
        "internalType": "enum NitroDocument.Reason"
      }
    ]
  },
  {
    "type": "error",
    "name": "MeasurementNotAllowed",
    "inputs": [
      {
        "name": "measurement",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ]
  },
  {
    "type": "error",
    "name": "NoSigner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "Revoked",
    "inputs": [
      {
        "name": "signer",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "SafeCastOverflowedUintDowncast",
    "inputs": [
      {
        "name": "bits",
        "type": "uint8",
        "internalType": "uint8"
      },
      {
        "name": "value",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  }
]
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod ZkvmTeeNitroValidatorRegistry {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    /// The creation / init bytecode of the contract.
    ///
    /// ```text
    ///0x60e0806040523461016957608081612cf6803803809161001f828561018f565b8339810103126101695780516001600160a01b03811681036101695760208201516001600160401b038116919082900361016957604083015192831515840361016957606001516001600160a01b0381169182820361016957610081906101c6565b50821561018057600280546001600160401b031916841790556040519283526004936020937f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23908590a160805260a052604051631ce7a12160e21b815292839182905afa908115610175575f9161012f575b5060c052604051612a869081610250823960805181818161020b01526110d6015260a05181818161048b0152611a32015260c051816115e50152f35b90506020813d60201161016d575b8161014a6020938361018f565b8101031261016957516001600160a01b0381168103610169575f6100f3565b5f80fd5b3d915061013d565b6040513d5f823e3d90fd5b63225d34a960e21b5f5260045ffd5b601f909101601f19168101906001600160401b038211908210176101b257604052565b634e487b7160e01b5f52604160045260245ffd5b6001600160a01b0381165f9081525f516020612cd65f395f51905f52602052604090205460ff1661024a576001600160a01b03165f8181525f516020612cd65f395f51905f5260205260408120805460ff191660011790553391907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d8180a4600190565b505f9056fe6080806040526004361015610012575f80fd5b5f3560e01c90816301ffc9a714611dfe5750806305f203d914611c5f5780631ed4237e14611b615780632298524614611b27578063248a9ca314611afd5780632f2ff15d14611ac057806336568abe14611a56578063393df8cb14611a065780633f4ba83a146119665780634f6c187d146118275780635c975abb14611802578063736c0d5b1461179a5780637c4acabf146117605780638456cb591461165f57806391d1485414611609578063a1bce388146115b9578063a217fddf1461159f578063a3747fef146103fc578063bb630b0214610349578063d547741f14610305578063d8e48689146102de578063e2ab41801461026a578063e63ab1e914610230578063e87fbc31146101f4578063fac263f31461016d5763fb1bcd881461013a575f80fd5b34610169576020600319360112610169576004355f526001602052602060ff60405f2054166040519015158152f35b5f80fd5b346101695760606003193601126101695760043567ffffffffffffffff81116101695761019e903690600401611fc1565b60243567ffffffffffffffff8111610169576101be903690600401611fc1565b906044359067ffffffffffffffff8211610169576020926101e66101ec933690600401611fc1565b9161204e565b604051908152f35b34610169575f6003193601126101695760206040517f000000000000000000000000000000000000000000000000000000000000000015158152f35b34610169575f6003193601126101695760206040517fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a818152f35b346101695760206003193601126101695760043561028661213d565b805f52600160205260405f207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0081541690557f30a301c843b1e4b858e4782d5d816d9c11808c8851e37b731538c9984e5d3abd5f80a2005b34610169575f60031936011261016957602067ffffffffffffffff60025416604051908152f35b3461016957604060031936011261016957610347600435610324611ebf565b9061034261033d825f525f602052600160405f20015490565b6121c5565b612342565b005b346101695760206003193601126101695760043567ffffffffffffffff81168091036101695761037761213d565b80156103d4576020817f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23927fffffffffffffffffffffffffffffffffffffffffffffffff00000000000000006002541617600255604051908152a1005b7f8974d2a4000000000000000000000000000000000000000000000000000000005f5260045ffd5b346101695760406003193601126101695760043567ffffffffffffffff81116101695761042d903690600401611ee2565b9060243567ffffffffffffffff81116101695761044e903690600401611ee2565b9060ff60025460401c16611577576040517fa903a277000000000000000000000000000000000000000000000000000000008152602060048201527f000000000000000000000000000000000000000000000000000000000000000073ffffffffffffffffffffffffffffffffffffffff16915f82806104d2602482018a8a612010565b0381865afa9384156114f2575f925f956114fd575b505f610548959361055a82969461053694604051998a98899788967fba8055ee0000000000000000000000000000000000000000000000000000000088526060600489015260648801906124b8565b906003198783030160248801526124b8565b91600319858403016044860152612010565b03925af180156114f2576113f7575b506105726124fb565b5061400082116113e4578115801590816113d0575b50156113c85760ff60015b166007810190818111908161107e57828510908115611347575b506113335761107e578260606105dc6105ca836105d49581886125c9565b979195908661222b565b9681876125c9565b9291500361131f57810361130b576040519260e084019284841067ffffffffffffffff8511176112de576005936040525f85525f60208601525f60408601525f6060860152610651866060926040516106358582611f10565b8436823760808901525f60a08901525f60c089015285856126cf565b959091036112cb579361066c8791865f9384925b888861280c565b90819015610cfd575090876106a66106898261069f958989612685565b92916106978497928261222b565b908a8a61254a565b3691611f8b565b602081519101207f8ce577cf664c36ba5130242bf5790c2675e9f4e6986a842b607821bee25372ee81145f146107425750505090600187511661072e57876106f691600189511789528686612685565b9291501561071a57879561070e61066c935b92612619565b92919080978492610665565b634ffc493f60e01b5f52600c60045260245ffd5b634ffc493f60e01b5f52601a60045260245ffd5b7f682a7e258d80bd2421d3103cbe71e3e3b82138116756b97b8256f061dc2f11fb81036107dd57505050600287511661072e57879561070e6107c37f501a3a7a4e0cf54b03f2488098bdd59bc1c2e8d741a300d6b25926d531733fef6107cb61069f6107bb8c61066c998f600281511790528d8d612685565b95908261222b565b908c8c61254a565b602081519101201460408b0152610708565b929793927f4ebf727c48eac2c66272456b06a885c5cc03e54d140f63b63b6fd10c1227958e810361087b57505050600487511661072e5787610827916004895117895286866126cf565b96919290969215801590610873575b61085f5761070e61066c9367ffffffffffffffff6108548c9a612562565b1660608b0152610708565b634ffc493f60e01b5f52600d60045260245ffd5b508615610836565b7f61585f8bc67a4b6d5891a4639a074964ac66fc2241dc0b36c157dc101325367a819a989799969a145f14610a4257505050600885511661072e576108cb886005926008885117885286896126cf565b93919290939203610a2e579096886108eb8199855f9b8c925b8a8d61280c565b90819015610a1557509061090091878a6126cf565b9199909915801590610a0a575b6109f65761091a8a6126c0565b918260208a0151166109e2578b6109409160309460208c01511760208c0152898c612627565b9b919b9390036109ce578b9a60038210610974575b505089939291856109686108eb93612619565b9b8c92969495966108e4565b91949392909a50608089015160038c10156109a15760059b909b1b909a0152899891929091908185610955565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52603260045260245ffd5b634ffc493f60e01b5f52601260045260245ffd5b634ffc493f60e01b5f52601160045260245ffd5b634ffc493f60e01b5f52601060045260245ffd5b5060208a101561090d565b905061070e91989697995061066c945094929194610708565b634ffc493f60e01b5f52600f60045260245ffd5b7f925cec779426f44d8d555e01d2683a3a765ce2fa7562ca7352aeb09dfc57ea6a819a96959997989a145f14610abb57505050601087511661072e5787610a9191601089511789528686612627565b92915015610aa757879561070e61066c93610708565b634ffc493f60e01b5f52600e60045260245ffd5b7f8a8cb7aa1da17ada103546ae6b4e13ccc2fafa17adf5f93925e0a0a4e5681a6a819a94969598979a145f14610bd457505050602081511661072e57610b0c8860049460208451178452868a6126cf565b97919490979403610bc057610b298994885f9687925b898d61280c565b90819015610b8e57506008851015610b7a5789610b4791878b612627565b95915015610b6657899488610b5e610b2993612619565b968792610b22565b634ffc493f60e01b5f52601560045260245ffd5b634ffc493f60e01b5f52601460045260245ffd5b939491975050969394909615610bac57879561070e61066c93610708565b634ffc493f60e01b5f52601660045260245ffd5b634ffc493f60e01b5f52601360045260245ffd5b92989596939493927fc7b28019ccfdbd30ffc65951d94bb85c9e2b8434111a000b5afd533ce65f57a48103610c3257505050604087511661072e57879561070e610c2a8861066c9560408c51178c528989612a34565b915050610708565b7f5e4ea5393e4327b3014bc32f2264336b0d1ee84a4cfd197c8ad7e1e16829a16a8103610c9157505050608087511661072e57879561070e610c808861066c9560808c51178c5289896129b6565b919060c08c015260a08b0152610708565b7f7ab1577440dd7bedf920cb6de2f9fc6bf7ba98c78c85a3fa1f8311aac95e175903610cdf57505061010087511661072e57879561070e610c2a8861066c956101008c51178c5289896129b6565b61066c9350610cf860108361070e938a8a9c969c61286c565b610708565b879250889150036112b7576040810151156112a35760018151161561128f5760048151161561127b57600881511615611267576010815116156112535760208151161561123f57610d4c6124fb565b9060a08101519260c08201511561122b57610d6884878761253e565b3560f81c9360808401948552601560c084015114611196575b506007806020840151160361118257606082015167ffffffffffffffff16835260808201515160308101919082811161107e57610dd192610dc391898961254a565b929060208601933691611f8b565b825260808301516020015160308101929083811161107e57610e0693610df8918a8a61254a565b939060408701943691611f8b565b83526080939093015160400151926030840180851161107e57610e31610e3c91610e49968b8b61254a565b938701933691611f8b565b825251915190519161204e565b91825f52600160205260ff60405f20541615611156575160ff169260018414158061114b575b6111235773ffffffffffffffffffffffffffffffffffffffff60a0830151169384156110fb57600214806110d3575b6110ab576103e84202914283046103e8144215171561107e575167ffffffffffffffff16918083116110455767ffffffffffffffff610ee1848260025416612238565b1690818110156110165750845f52600360205260405f20906001820190815460ff8160401c16610fd45767ffffffffffffffff16610f92577f6323f92c61a14077f3c42c97e7a22b5c1ad9a9febb1d7d0247e72d9b00c9822293866020999484610f87947fffffffffffffffffffffffffffffffffffffffffffffffff00000000000000008c9a97541617905555604051938493845260408a8501526040840191612010565b0390a3604051908152f35b73ffffffffffffffffffffffffffffffffffffffff877f45ed80e9000000000000000000000000000000000000000000000000000000005f521660045260245ffd5b73ffffffffffffffffffffffffffffffffffffffff887fb6fa8b8b000000000000000000000000000000000000000000000000000000005f521660045260245ffd5b907f91cc37bc000000000000000000000000000000000000000000000000000000005f5260045260245260445ffd5b67ffffffffffffffff837fa744348c000000000000000000000000000000000000000000000000000000005f521660045260245260445ffd5b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601160045260245ffd5b7fadb83a62000000000000000000000000000000000000000000000000000000005f5260045ffd5b507f000000000000000000000000000000000000000000000000000000000000000015610e9e565b7f45f4dbc2000000000000000000000000000000000000000000000000000000005f5260045ffd5b7f438c4873000000000000000000000000000000000000000000000000000000005f5260045ffd5b506002841415610e6f565b827f9bdbf576000000000000000000000000000000000000000000000000000000005f5260045260245ffd5b634ffc493f60e01b5f52601960045260245ffd5b600181019081811161107e576015810180911161107e576111b891888861254a565b90357fffffffffffffffffffffffffffffffffffffffff000000000000000000000000811691601481106111f6575b5050811c60a084015286610d81565b7fffffffffffffffffffffffffffffffffffffffff0000000000000000000000009250829060140360031b1b161687806111e7565b634ffc493f60e01b5f52601860045260245ffd5b634ffc493f60e01b5f52600b60045260245ffd5b634ffc493f60e01b5f52600a60045260245ffd5b634ffc493f60e01b5f52600960045260245ffd5b634ffc493f60e01b5f52600860045260245ffd5b634ffc493f60e01b5f52600760045260245ffd5b634ffc493f60e01b5f52600660045260245ffd5b634ffc493f60e01b5f52600560045260245ffd5b634ffc493f60e01b5f526004805260245ffd5b7f4e487b71000000000000000000000000000000000000000000000000000000005f52604160045260245ffd5b634ffc493f60e01b5f52600360045260245ffd5b634ffc493f60e01b5f52600260045260245ffd5b634ffc493f60e01b5f52600160045260245ffd5b9150507f8444a1013822a0000000000000000000000000000000000000000000000000007fffffffffffffff00000000000000000000000000000000000000000000000000611399845f94888861254a565b903582811691600781106113b3575b5050161415856105ac565b839250829060070360031b1b161687806113a8565b60ff5f610592565b90506109a15760d2813560f81c1483610587565b634ffc493f60e01b5f525f60045260245ffd5b3d805f833e6114068183611f10565b8101906020818303126101695780519067ffffffffffffffff82116101695701610120818303126101695760405191610120830183811067ffffffffffffffff8211176112de5760405281518352602082015167ffffffffffffffff8116810361016957602084015260408201516040840152606082015167ffffffffffffffff81116101695781611499918401612450565b60608401526080820151608084015260a08201519167ffffffffffffffff8311610169576114ce610100939284938301612450565b60a085015260c081015160c085015260e081015160e0850152015191015282610569565b6040513d5f823e3d90fd5b94509150913d805f863e6115118186611f10565b84019360408186031261016957805167ffffffffffffffff8111610169578561153b91830161240a565b9460208201519567ffffffffffffffff87116101695761055a5f9661156988946105489a610536970161240a565b9850949650509391506104e7565b7fd93c0665000000000000000000000000000000000000000000000000000000005f5260045ffd5b34610169575f6003193601126101695760206040515f8152f35b34610169575f60031936011261016957602060405173ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000168152f35b3461016957604060031936011261016957611622611ebf565b6004355f525f60205273ffffffffffffffffffffffffffffffffffffffff60405f2091165f52602052602060ff60405f2054166040519015158152f35b34610169575f60031936011261016957335f9081527f21196f640a56a3757650b77423ad6ac17359e9031de033542cc6d80703b6b6fb602052604090205460ff16156117105760025460ff8160401c16611577577fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff680100000000000000009116176002557f62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a2586020604051338152a1005b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a8160245260445ffd5b34610169575f6003193601126101695760206040517fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d98152f35b346101695760206003193601126101695773ffffffffffffffffffffffffffffffffffffffff6117c8611e9c565b165f526003602052606060405f2060ff6001825492015460405192835267ffffffffffffffff8116602084015260401c1615156040820152f35b34610169575f60031936011261016957602060ff60025460401c166040519015158152f35b346101695760606003193601126101695760043567ffffffffffffffff811161016957611858903690600401611ee2565b9060243567ffffffffffffffff811161016957611879903690600401611ee2565b90916044359067ffffffffffffffff82116101695760209461195b6118c37f180372950f1a673010f4cbc57656d302558afda3b6317a5013809e0bb122dd12943690600401611ee2565b6118cb61213d565b61194d6118f26118dc368789611f8b565b6118e7368b8d611f8b565b6101e6368688611f8b565b988998895f5260018c5260405f2060017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0082541617905561194060405198899860608a5260608a0191612010565b918783038d890152612010565b918483036040860152612010565b0390a2604051908152f35b34610169575f6003193601126101695761197e61213d565b60025460ff8160401c16156119de577fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff166002557f5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa6020604051338152a1005b7f8dfc202b000000000000000000000000000000000000000000000000000000005f5260045ffd5b34610169575f60031936011261016957602060405173ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000168152f35b3461016957604060031936011261016957611a6f611ebf565b3373ffffffffffffffffffffffffffffffffffffffff821603611a985761034790600435612342565b7f6697b232000000000000000000000000000000000000000000000000000000005f5260045ffd5b3461016957604060031936011261016957610347600435611adf611ebf565b90611af861033d825f525f602052600160405f20015490565b612270565b346101695760206003193601126101695760206101ec6004355f525f602052600160405f20015490565b34610169575f6003193601126101695760206040517f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd88152f35b3461016957604060031936011261016957611b7a611e9c565b6024359067ffffffffffffffff821682036101695773ffffffffffffffffffffffffffffffffffffffff165f52600360205260405f206103e842024281046103e8144215171561107e5760209260025460ff8160401c16159384611c4c575b84611c34575b84611c1b575b5083611bf9575b5050506040519015158152f35b67ffffffffffffffff80939450611c11929116612238565b1611828080611bec565b909350545f526001845260ff60405f2054169285611be5565b600181015467ffffffffffffffff1684109450611bdf565b600181015460401c60ff16159450611bd9565b346101695760206003193601126101695760043567ffffffffffffffff8111610169573660238201121561016957806004013567ffffffffffffffff8111610169576024820191602436918360051b01011161016957335f9081527fd25440bfb1bf0b49fdbc9757f0bbb29879a44c997675660bcf59be5de7055f73602052604090205460ff1615611dae575f5b818110611cf657005b8073ffffffffffffffffffffffffffffffffffffffff611d21611d1c6001948688611fdf565b611fef565b165f5260036020528160405f2001680100000000000000007fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff82541617905573ffffffffffffffffffffffffffffffffffffffff611d83611d1c838688611fdf565b167f99a705a3c2c3339d0051f56b36a60fef91e30142c93353002617999f27aec4af5f80a201611ced565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d960245260445ffd5b3461016957602060031936011261016957600435907fffffffff00000000000000000000000000000000000000000000000000000000821680920361016957817f7965db0b0000000000000000000000000000000000000000000000000000000060209314908115611e72575b5015158152f35b7f01ffc9a70000000000000000000000000000000000000000000000000000000091501483611e6b565b6004359073ffffffffffffffffffffffffffffffffffffffff8216820361016957565b6024359073ffffffffffffffffffffffffffffffffffffffff8216820361016957565b9181601f840112156101695782359167ffffffffffffffff8311610169576020838186019501011161016957565b90601f7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0910116810190811067ffffffffffffffff8211176112de57604052565b67ffffffffffffffff81116112de57601f017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe01660200190565b929192611f9782611f51565b91611fa56040519384611f10565b829481845281830111610169578281602093845f960137010152565b9080601f8301121561016957816020611fdc93359101611f8b565b90565b91908110156109a15760051b0190565b3573ffffffffffffffffffffffffffffffffffffffff811681036101695790565b601f82602094937fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe093818652868601375f8582860101520116010190565b916030835114801590612131575b8015612125575b6120fd57602091826120f7926040805195869481808701997f9388d94a773ca017a66aad76dae2dd3bf775f44d2b75ef0bdd77007b7a1b0a658b528051918291018589015e8601908382015f8152815193849201905e0101905f8252805192839101825e015f8152037fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08101835282611f10565b51902090565b7f37b40106000000000000000000000000000000000000000000000000000000005f5260045ffd5b50603081511415612063565b5060308251141561205c565b335f9081527f9f02f9ff10b673579c549de5559a7228fb8ba7c3d801e6ce6192f2dca45f9f4d602052604090205460ff161561217557565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd860245260445ffd5b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff33165f5260205260ff60405f205416156121fc5750565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f523360045260245260445ffd5b9190820180921161107e57565b611fdc9167ffffffffffffffff806122529316911661222b565b67ffffffffffffffff80821091180267ffffffffffffffff18612562565b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260ff60405f205416155f1461233c57805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260405f2060017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0082541617905573ffffffffffffffffffffffffffffffffffffffff339216907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d5f80a4600190565b50505f90565b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260ff60405f2054165f1461233c57805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260405f207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff00815416905573ffffffffffffffffffffffffffffffffffffffff339216907ff6391f5c32d9c69d2a47ea670b442974b53935d1edc7fd64eb21e047a839171b5f80a4600190565b81601f820112156101695780519061242182611f51565b9261242f6040519485611f10565b8284526020838301011161016957815f9260208093018386015e8301015290565b9080601f830112156101695781519167ffffffffffffffff83116112de578260051b90604051936124846020840186611f10565b845260208085019282010192831161016957602001905b8282106124a85750505090565b815181526020918201910161249b565b907fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f602080948051918291828752018686015e5f8582860101520116010190565b6040519060c0820182811067ffffffffffffffff8211176112de576040525f60a08382815260606020820152606060408201526060808201528260808201520152565b908210156109a1570190565b90939293848311610169578411610169578101920390565b67ffffffffffffffff811161257e5767ffffffffffffffff1690565b7f6dfcc650000000000000000000000000000000000000000000000000000000005f52604060045260245260445ffd5b905f19820191821161107e57565b9190820391821161107e57565b918093916125d693612627565b93909193916125e68194866125bc565b9060188110156125fe575060ff60015b160361133357565b61010011156126105760ff60026125f6565b60ff60036125f6565b5f19811461107e5760010190565b9183949391612635936126cf565b9081939293946002829503612671578261264e916125bc565b811161265d57611fdc9161222b565b634ffc493f60e01b5f52602060045260245ffd5b634ffc493f60e01b5f52601e60045260245ffd5b9183949391612693936126cf565b90819392939460038295036126ac578261264e916125bc565b634ffc493f60e01b5f52601f60045260245ffd5b60ff811161107e576001901b90565b92909391818110156127f8576126e681868661253e565b3594601f8660fd1c9660f81c166001830180931161107e5782601882106127ee5750601f8114806127da575b6127cf57601b81116127bb577fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe8810190811161107e578261275561275b926126c0565b946125bc565b83116127a757935f945f915b84831061277b5750505090611fdc9161222b565b90919560019061279561278e898761222b565b858561253e565b3560f81c9060081b1796019190612767565b634ffc493f60e01b5f52601d60045260245ffd5b634ffc493f60e01b5f52601c60045260245ffd5b50509250505f199190565b506004871480612712575060058714612712565b9095509392505050565b634ffc493f60e01b5f52601b60045260245ffd5b9390929195945f19820361286357505084101561284f57836128309160ff9361253e565b3560f81c1461283f5760019190565b6001820180921161107e575f9190565b634ffc493f60e01b5f52602160045260245ffd5b10949392505050565b92918261287d9195929586866126cf565b949094956002831480156129ac575b1561289f57505050508261264e916125bc565b90929460048395939897981480156129a2575b8015612998575b6128c6575b505050505050565b85979395969192949615612984576005966128fe916006820361297857506001929394959791905b83895f94859314985b888b61280c565b90819015612963575094809493929161292489978861291c8d6125ae565b91888c61286c565b91612946575b916129376128fe93612619565b929190809495969784926128f7565b9061295d90876129558c6125ae565b91878b61286c565b9061292a565b985050505093505050505f80808080806128be565b929394959791906128ee565b634ffc493f60e01b5f52602260045260245ffd5b50600685146128b9565b50600585146128b2565b506003831461288c565b92919082821080612a1c575b612a05576129cf93612627565b919290919082158381156129f9575b506129e557565b634ffc493f60e01b5f52601760045260245ffd5b6102009150115f6129de565b50809250600191500180911161107e575f915f9190565b5060f6612a2a83838761253e565b3560f81c146129c2565b92919082821080612a6e575b612a0557612a4d93612627565b91929091908215838115612a6257506129e557565b6104009150115f6129de565b5060f6612a7c83838761253e565b3560f81c14612a4056ad3228b676f7d3cd4284a5443f17f1962b36e491b30a40b2405849e597ba5fb5
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\xE0\x80`@R4a\x01iW`\x80\x81a,\xF6\x808\x03\x80\x91a\0\x1F\x82\x85a\x01\x8FV[\x839\x81\x01\x03\x12a\x01iW\x80Q`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01iW` \x82\x01Q`\x01`\x01`@\x1B\x03\x81\x16\x91\x90\x82\x90\x03a\x01iW`@\x83\x01Q\x92\x83\x15\x15\x84\x03a\x01iW``\x01Q`\x01`\x01`\xA0\x1B\x03\x81\x16\x91\x82\x82\x03a\x01iWa\0\x81\x90a\x01\xC6V[P\x82\x15a\x01\x80W`\x02\x80T`\x01`\x01`@\x1B\x03\x19\x16\x84\x17\x90U`@Q\x92\x83R`\x04\x93` \x93\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x90\x85\x90\xA1`\x80R`\xA0R`@Qc\x1C\xE7\xA1!`\xE2\x1B\x81R\x92\x83\x91\x82\x90Z\xFA\x90\x81\x15a\x01uW_\x91a\x01/W[P`\xC0R`@Qa*\x86\x90\x81a\x02P\x829`\x80Q\x81\x81\x81a\x02\x0B\x01Ra\x10\xD6\x01R`\xA0Q\x81\x81\x81a\x04\x8B\x01Ra\x1A2\x01R`\xC0Q\x81a\x15\xE5\x01R\xF3[\x90P` \x81=` \x11a\x01mW[\x81a\x01J` \x93\x83a\x01\x8FV[\x81\x01\x03\x12a\x01iWQ`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01iW_a\0\xF3V[_\x80\xFD[=\x91Pa\x01=V[`@Q=_\x82>=\x90\xFD[c\"]4\xA9`\xE2\x1B_R`\x04_\xFD[`\x1F\x90\x91\x01`\x1F\x19\x16\x81\x01\x90`\x01`\x01`@\x1B\x03\x82\x11\x90\x82\x10\x17a\x01\xB2W`@RV[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[`\x01`\x01`\xA0\x1B\x03\x81\x16_\x90\x81R_Q` a,\xD6_9_Q\x90_R` R`@\x90 T`\xFF\x16a\x02JW`\x01`\x01`\xA0\x1B\x03\x16_\x81\x81R_Q` a,\xD6_9_Q\x90_R` R`@\x81 \x80T`\xFF\x19\x16`\x01\x17\x90U3\x91\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r\x81\x80\xA4`\x01\x90V[P_\x90V\xFE`\x80\x80`@R`\x046\x10\x15a\0\x12W_\x80\xFD[_5`\xE0\x1C\x90\x81c\x01\xFF\xC9\xA7\x14a\x1D\xFEWP\x80c\x05\xF2\x03\xD9\x14a\x1C_W\x80c\x1E\xD4#~\x14a\x1BaW\x80c\"\x98RF\x14a\x1B'W\x80c$\x8A\x9C\xA3\x14a\x1A\xFDW\x80c//\xF1]\x14a\x1A\xC0W\x80c6V\x8A\xBE\x14a\x1AVW\x80c9=\xF8\xCB\x14a\x1A\x06W\x80c?K\xA8:\x14a\x19fW\x80cOl\x18}\x14a\x18'W\x80c\\\x97Z\xBB\x14a\x18\x02W\x80csl\r[\x14a\x17\x9AW\x80c|J\xCA\xBF\x14a\x17`W\x80c\x84V\xCBY\x14a\x16_W\x80c\x91\xD1HT\x14a\x16\tW\x80c\xA1\xBC\xE3\x88\x14a\x15\xB9W\x80c\xA2\x17\xFD\xDF\x14a\x15\x9FW\x80c\xA3t\x7F\xEF\x14a\x03\xFCW\x80c\xBBc\x0B\x02\x14a\x03IW\x80c\xD5Gt\x1F\x14a\x03\x05W\x80c\xD8\xE4\x86\x89\x14a\x02\xDEW\x80c\xE2\xABA\x80\x14a\x02jW\x80c\xE6:\xB1\xE9\x14a\x020W\x80c\xE8\x7F\xBC1\x14a\x01\xF4W\x80c\xFA\xC2c\xF3\x14a\x01mWc\xFB\x1B\xCD\x88\x14a\x01:W_\x80\xFD[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045_R`\x01` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[_\x80\xFD[4a\x01iW```\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x01\x9E\x906\x90`\x04\x01a\x1F\xC1V[`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x01\xBE\x906\x90`\x04\x01a\x1F\xC1V[\x90`D5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW` \x92a\x01\xE6a\x01\xEC\x936\x90`\x04\x01a\x1F\xC1V[\x91a NV[`@Q\x90\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15\x15\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81\x81R\xF3[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045a\x02\x86a!=V[\x80_R`\x01` R`@_ \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x81T\x16\x90U\x7F0\xA3\x01\xC8C\xB1\xE4\xB8X\xE4x-]\x81m\x9C\x11\x80\x8C\x88Q\xE3{s\x158\xC9\x98N]:\xBD_\x80\xA2\0[4a\x01iW_`\x03\x196\x01\x12a\x01iW` g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\x02T\x16`@Q\x90\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x03G`\x045a\x03$a\x1E\xBFV[\x90a\x03Ba\x03=\x82_R_` R`\x01`@_ \x01T\x90V[a!\xC5V[a#BV[\0[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x80\x91\x03a\x01iWa\x03wa!=V[\x80\x15a\x03\xD4W` \x81\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x92\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0`\x02T\x16\x17`\x02U`@Q\x90\x81R\xA1\0[\x7F\x89t\xD2\xA4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW`@`\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x04-\x906\x90`\x04\x01a\x1E\xE2V[\x90`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x04N\x906\x90`\x04\x01a\x1E\xE2V[\x90`\xFF`\x02T`@\x1C\x16a\x15wW`@Q\x7F\xA9\x03\xA2w\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R` `\x04\x82\x01R\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91_\x82\x80a\x04\xD2`$\x82\x01\x8A\x8Aa \x10V[\x03\x81\x86Z\xFA\x93\x84\x15a\x14\xF2W_\x92_\x95a\x14\xFDW[P_a\x05H\x95\x93a\x05Z\x82\x96\x94a\x056\x94`@Q\x99\x8A\x98\x89\x97\x88\x96\x7F\xBA\x80U\xEE\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x88R```\x04\x89\x01R`d\x88\x01\x90a$\xB8V[\x90`\x03\x19\x87\x83\x03\x01`$\x88\x01Ra$\xB8V[\x91`\x03\x19\x85\x84\x03\x01`D\x86\x01Ra \x10V[\x03\x92Z\xF1\x80\x15a\x14\xF2Wa\x13\xF7W[Pa\x05ra$\xFBV[Pa@\0\x82\x11a\x13\xE4W\x81\x15\x80\x15\x90\x81a\x13\xD0W[P\x15a\x13\xC8W`\xFF`\x01[\x16`\x07\x81\x01\x90\x81\x81\x11\x90\x81a\x10~W\x82\x85\x10\x90\x81\x15a\x13GW[Pa\x133Wa\x10~W\x82``a\x05\xDCa\x05\xCA\x83a\x05\xD4\x95\x81\x88a%\xC9V[\x97\x91\x95\x90\x86a\"+V[\x96\x81\x87a%\xC9V[\x92\x91P\x03a\x13\x1FW\x81\x03a\x13\x0BW`@Q\x92`\xE0\x84\x01\x92\x84\x84\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x11\x17a\x12\xDEW`\x05\x93`@R_\x85R_` \x86\x01R_`@\x86\x01R_``\x86\x01Ra\x06Q\x86``\x92`@Qa\x065\x85\x82a\x1F\x10V[\x846\x827`\x80\x89\x01R_`\xA0\x89\x01R_`\xC0\x89\x01R\x85\x85a&\xCFV[\x95\x90\x91\x03a\x12\xCBW\x93a\x06l\x87\x91\x86_\x93\x84\x92[\x88\x88a(\x0CV[\x90\x81\x90\x15a\x0C\xFDWP\x90\x87a\x06\xA6a\x06\x89\x82a\x06\x9F\x95\x89\x89a&\x85V[\x92\x91a\x06\x97\x84\x97\x92\x82a\"+V[\x90\x8A\x8Aa%JV[6\x91a\x1F\x8BV[` \x81Q\x91\x01 \x7F\x8C\xE5w\xCFfL6\xBAQ0$+\xF5y\x0C&u\xE9\xF4\xE6\x98j\x84+`x!\xBE\xE2Sr\xEE\x81\x14_\x14a\x07BWPPP\x90`\x01\x87Q\x16a\x07.W\x87a\x06\xF6\x91`\x01\x89Q\x17\x89R\x86\x86a&\x85V[\x92\x91P\x15a\x07\x1AW\x87\x95a\x07\x0Ea\x06l\x93[\x92a&\x19V[\x92\x91\x90\x80\x97\x84\x92a\x06eV[cO\xFCI?`\xE0\x1B_R`\x0C`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1A`\x04R`$_\xFD[\x7Fh*~%\x8D\x80\xBD$!\xD3\x10<\xBEq\xE3\xE3\xB8!8\x11gV\xB9{\x82V\xF0a\xDC/\x11\xFB\x81\x03a\x07\xDDWPPP`\x02\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x07\xC3\x7FP\x1A:zN\x0C\xF5K\x03\xF2H\x80\x98\xBD\xD5\x9B\xC1\xC2\xE8\xD7A\xA3\0\xD6\xB2Y&\xD51s?\xEFa\x07\xCBa\x06\x9Fa\x07\xBB\x8Ca\x06l\x99\x8F`\x02\x81Q\x17\x90R\x8D\x8Da&\x85V[\x95\x90\x82a\"+V[\x90\x8C\x8Ca%JV[` \x81Q\x91\x01 \x14`@\x8B\x01Ra\x07\x08V[\x92\x97\x93\x92\x7FN\xBFr|H\xEA\xC2\xC6brEk\x06\xA8\x85\xC5\xCC\x03\xE5M\x14\x0Fc\xB6;o\xD1\x0C\x12'\x95\x8E\x81\x03a\x08{WPPP`\x04\x87Q\x16a\x07.W\x87a\x08'\x91`\x04\x89Q\x17\x89R\x86\x86a&\xCFV[\x96\x91\x92\x90\x96\x92\x15\x80\x15\x90a\x08sW[a\x08_Wa\x07\x0Ea\x06l\x93g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x08T\x8C\x9Aa%bV[\x16``\x8B\x01Ra\x07\x08V[cO\xFCI?`\xE0\x1B_R`\r`\x04R`$_\xFD[P\x86\x15a\x086V[\x7FaX_\x8B\xC6zKmX\x91\xA4c\x9A\x07Id\xACf\xFC\"A\xDC\x0B6\xC1W\xDC\x10\x13%6z\x81\x9A\x98\x97\x99\x96\x9A\x14_\x14a\nBWPPP`\x08\x85Q\x16a\x07.Wa\x08\xCB\x88`\x05\x92`\x08\x88Q\x17\x88R\x86\x89a&\xCFV[\x93\x91\x92\x90\x93\x92\x03a\n.W\x90\x96\x88a\x08\xEB\x81\x99\x85_\x9B\x8C\x92[\x8A\x8Da(\x0CV[\x90\x81\x90\x15a\n\x15WP\x90a\t\0\x91\x87\x8Aa&\xCFV[\x91\x99\x90\x99\x15\x80\x15\x90a\n\nW[a\t\xF6Wa\t\x1A\x8Aa&\xC0V[\x91\x82` \x8A\x01Q\x16a\t\xE2W\x8Ba\t@\x91`0\x94` \x8C\x01Q\x17` \x8C\x01R\x89\x8Ca&'V[\x9B\x91\x9B\x93\x90\x03a\t\xCEW\x8B\x9A`\x03\x82\x10a\ttW[PP\x89\x93\x92\x91\x85a\tha\x08\xEB\x93a&\x19V[\x9B\x8C\x92\x96\x94\x95\x96a\x08\xE4V[\x91\x94\x93\x92\x90\x9AP`\x80\x89\x01Q`\x03\x8C\x10\x15a\t\xA1W`\x05\x9B\x90\x9B\x1B\x90\x9A\x01R\x89\x98\x91\x92\x90\x91\x90\x81\x85a\tUV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`2`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x12`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x11`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x10`\x04R`$_\xFD[P` \x8A\x10\x15a\t\rV[\x90Pa\x07\x0E\x91\x98\x96\x97\x99Pa\x06l\x94P\x94\x92\x91\x94a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x0F`\x04R`$_\xFD[\x7F\x92\\\xECw\x94&\xF4M\x8DU^\x01\xD2h::v\\\xE2\xFAub\xCAsR\xAE\xB0\x9D\xFCW\xEAj\x81\x9A\x96\x95\x99\x97\x98\x9A\x14_\x14a\n\xBBWPPP`\x10\x87Q\x16a\x07.W\x87a\n\x91\x91`\x10\x89Q\x17\x89R\x86\x86a&'V[\x92\x91P\x15a\n\xA7W\x87\x95a\x07\x0Ea\x06l\x93a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x0E`\x04R`$_\xFD[\x7F\x8A\x8C\xB7\xAA\x1D\xA1z\xDA\x105F\xAEkN\x13\xCC\xC2\xFA\xFA\x17\xAD\xF5\xF99%\xE0\xA0\xA4\xE5h\x1Aj\x81\x9A\x94\x96\x95\x98\x97\x9A\x14_\x14a\x0B\xD4WPPP` \x81Q\x16a\x07.Wa\x0B\x0C\x88`\x04\x94` \x84Q\x17\x84R\x86\x8Aa&\xCFV[\x97\x91\x94\x90\x97\x94\x03a\x0B\xC0Wa\x0B)\x89\x94\x88_\x96\x87\x92[\x89\x8Da(\x0CV[\x90\x81\x90\x15a\x0B\x8EWP`\x08\x85\x10\x15a\x0BzW\x89a\x0BG\x91\x87\x8Ba&'V[\x95\x91P\x15a\x0BfW\x89\x94\x88a\x0B^a\x0B)\x93a&\x19V[\x96\x87\x92a\x0B\"V[cO\xFCI?`\xE0\x1B_R`\x15`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x14`\x04R`$_\xFD[\x93\x94\x91\x97PP\x96\x93\x94\x90\x96\x15a\x0B\xACW\x87\x95a\x07\x0Ea\x06l\x93a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x16`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x13`\x04R`$_\xFD[\x92\x98\x95\x96\x93\x94\x93\x92\x7F\xC7\xB2\x80\x19\xCC\xFD\xBD0\xFF\xC6YQ\xD9K\xB8\\\x9E+\x844\x11\x1A\0\x0BZ\xFDS<\xE6_W\xA4\x81\x03a\x0C2WPPP`@\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C*\x88a\x06l\x95`@\x8CQ\x17\x8CR\x89\x89a*4V[\x91PPa\x07\x08V[\x7F^N\xA59>C'\xB3\x01K\xC3/\"d3k\r\x1E\xE8JL\xFD\x19|\x8A\xD7\xE1\xE1h)\xA1j\x81\x03a\x0C\x91WPPP`\x80\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C\x80\x88a\x06l\x95`\x80\x8CQ\x17\x8CR\x89\x89a)\xB6V[\x91\x90`\xC0\x8C\x01R`\xA0\x8B\x01Ra\x07\x08V[\x7Fz\xB1Wt@\xDD{\xED\xF9 \xCBm\xE2\xF9\xFCk\xF7\xBA\x98\xC7\x8C\x85\xA3\xFA\x1F\x83\x11\xAA\xC9^\x17Y\x03a\x0C\xDFWPPa\x01\0\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C*\x88a\x06l\x95a\x01\0\x8CQ\x17\x8CR\x89\x89a)\xB6V[a\x06l\x93Pa\x0C\xF8`\x10\x83a\x07\x0E\x93\x8A\x8A\x9C\x96\x9Ca(lV[a\x07\x08V[\x87\x92P\x88\x91P\x03a\x12\xB7W`@\x81\x01Q\x15a\x12\xA3W`\x01\x81Q\x16\x15a\x12\x8FW`\x04\x81Q\x16\x15a\x12{W`\x08\x81Q\x16\x15a\x12gW`\x10\x81Q\x16\x15a\x12SW` \x81Q\x16\x15a\x12?Wa\rLa$\xFBV[\x90`\xA0\x81\x01Q\x92`\xC0\x82\x01Q\x15a\x12+Wa\rh\x84\x87\x87a%>V[5`\xF8\x1C\x93`\x80\x84\x01\x94\x85R`\x15`\xC0\x84\x01Q\x14a\x11\x96W[P`\x07\x80` \x84\x01Q\x16\x03a\x11\x82W``\x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x83R`\x80\x82\x01QQ`0\x81\x01\x91\x90\x82\x81\x11a\x10~Wa\r\xD1\x92a\r\xC3\x91\x89\x89a%JV[\x92\x90` \x86\x01\x936\x91a\x1F\x8BV[\x82R`\x80\x83\x01Q` \x01Q`0\x81\x01\x92\x90\x83\x81\x11a\x10~Wa\x0E\x06\x93a\r\xF8\x91\x8A\x8Aa%JV[\x93\x90`@\x87\x01\x946\x91a\x1F\x8BV[\x83R`\x80\x93\x90\x93\x01Q`@\x01Q\x92`0\x84\x01\x80\x85\x11a\x10~Wa\x0E1a\x0E<\x91a\x0EI\x96\x8B\x8Ba%JV[\x93\x87\x01\x936\x91a\x1F\x8BV[\x82RQ\x91Q\x90Q\x91a NV[\x91\x82_R`\x01` R`\xFF`@_ T\x16\x15a\x11VWQ`\xFF\x16\x92`\x01\x84\x14\x15\x80a\x11KW[a\x11#Ws\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x83\x01Q\x16\x93\x84\x15a\x10\xFBW`\x02\x14\x80a\x10\xD3W[a\x10\xABWa\x03\xE8B\x02\x91B\x83\x04a\x03\xE8\x14B\x15\x17\x15a\x10~WQg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91\x80\x83\x11a\x10EWg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x0E\xE1\x84\x82`\x02T\x16a\"8V[\x16\x90\x81\x81\x10\x15a\x10\x16WP\x84_R`\x03` R`@_ \x90`\x01\x82\x01\x90\x81T`\xFF\x81`@\x1C\x16a\x0F\xD4Wg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x0F\x92W\x7Fc#\xF9,a\xA1@w\xF3\xC4,\x97\xE7\xA2+\\\x1A\xD9\xA9\xFE\xBB\x1D}\x02G\xE7-\x9B\0\xC9\x82\"\x93\x86` \x99\x94\x84a\x0F\x87\x94\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\x8C\x9A\x97T\x16\x17\x90UU`@Q\x93\x84\x93\x84R`@\x8A\x85\x01R`@\x84\x01\x91a \x10V[\x03\x90\xA3`@Q\x90\x81R\xF3[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x7FE\xED\x80\xE9\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$_\xFD[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x88\x7F\xB6\xFA\x8B\x8B\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$_\xFD[\x90\x7F\x91\xCC7\xBC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04R`$R`D_\xFD[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x7F\xA7D4\x8C\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$R`D_\xFD[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x11`\x04R`$_\xFD[\x7F\xAD\xB8:b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15a\x0E\x9EV[\x7FE\xF4\xDB\xC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[\x7FC\x8CHs\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P`\x02\x84\x14\x15a\x0EoV[\x82\x7F\x9B\xDB\xF5v\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x19`\x04R`$_\xFD[`\x01\x81\x01\x90\x81\x81\x11a\x10~W`\x15\x81\x01\x80\x91\x11a\x10~Wa\x11\xB8\x91\x88\x88a%JV[\x905\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\x81\x16\x91`\x14\x81\x10a\x11\xF6W[PP\x81\x1C`\xA0\x84\x01R\x86a\r\x81V[\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\x92P\x82\x90`\x14\x03`\x03\x1B\x1B\x16\x16\x87\x80a\x11\xE7V[cO\xFCI?`\xE0\x1B_R`\x18`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x0B`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\n`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\t`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x08`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x07`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x06`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x05`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x04\x80R`$_\xFD[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`A`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x03`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x02`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x01`\x04R`$_\xFD[\x91PP\x7F\x84D\xA1\x018\"\xA0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x13\x99\x84_\x94\x88\x88a%JV[\x905\x82\x81\x16\x91`\x07\x81\x10a\x13\xB3W[PP\x16\x14\x15\x85a\x05\xACV[\x83\x92P\x82\x90`\x07\x03`\x03\x1B\x1B\x16\x16\x87\x80a\x13\xA8V[`\xFF_a\x05\x92V[\x90Pa\t\xA1W`\xD2\x815`\xF8\x1C\x14\x83a\x05\x87V[cO\xFCI?`\xE0\x1B_R_`\x04R`$_\xFD[=\x80_\x83>a\x14\x06\x81\x83a\x1F\x10V[\x81\x01\x90` \x81\x83\x03\x12a\x01iW\x80Q\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW\x01a\x01 \x81\x83\x03\x12a\x01iW`@Q\x91a\x01 \x83\x01\x83\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@R\x81Q\x83R` \x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x03a\x01iW` \x84\x01R`@\x82\x01Q`@\x84\x01R``\x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW\x81a\x14\x99\x91\x84\x01a$PV[``\x84\x01R`\x80\x82\x01Q`\x80\x84\x01R`\xA0\x82\x01Q\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x01iWa\x14\xCEa\x01\0\x93\x92\x84\x93\x83\x01a$PV[`\xA0\x85\x01R`\xC0\x81\x01Q`\xC0\x85\x01R`\xE0\x81\x01Q`\xE0\x85\x01R\x01Q\x91\x01R\x82a\x05iV[`@Q=_\x82>=\x90\xFD[\x94P\x91P\x91=\x80_\x86>a\x15\x11\x81\x86a\x1F\x10V[\x84\x01\x93`@\x81\x86\x03\x12a\x01iW\x80Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW\x85a\x15;\x91\x83\x01a$\nV[\x94` \x82\x01Q\x95g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x11a\x01iWa\x05Z_\x96a\x15i\x88\x94a\x05H\x9Aa\x056\x97\x01a$\nV[\x98P\x94\x96PP\x93\x91Pa\x04\xE7V[\x7F\xD9<\x06e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q_\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x16\"a\x1E\xBFV[`\x045_R_` Rs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`@_ \x91\x16_R` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW3_\x90\x81R\x7F!\x19od\nV\xA3uvP\xB7t#\xADj\xC1sY\xE9\x03\x1D\xE03T,\xC6\xD8\x07\x03\xB6\xB6\xFB` R`@\x90 T`\xFF\x16\x15a\x17\x10W`\x02T`\xFF\x81`@\x1C\x16a\x15wW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFh\x01\0\0\0\0\0\0\0\0\x91\x16\x17`\x02U\x7Fb\xE7\x8C\xEA\x01\xBE\xE3 \xCDNB\x02p\xB5\xEAt\0\r\x11\xB0\xC9\xF7GT\xEB\xDB\xFCTK\x05\xA2X` `@Q3\x81R\xA1\0[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81`$R`D_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9\x81R\xF3[4a\x01iW` `\x03\x196\x01\x12a\x01iWs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x17\xC8a\x1E\x9CV[\x16_R`\x03` R```@_ `\xFF`\x01\x82T\x92\x01T`@Q\x92\x83Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16` \x84\x01R`@\x1C\x16\x15\x15`@\x82\x01R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `\xFF`\x02T`@\x1C\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01iW```\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x18X\x906\x90`\x04\x01a\x1E\xE2V[\x90`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x18y\x906\x90`\x04\x01a\x1E\xE2V[\x90\x91`D5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW` \x94a\x19[a\x18\xC3\x7F\x18\x03r\x95\x0F\x1Ag0\x10\xF4\xCB\xC5vV\xD3\x02U\x8A\xFD\xA3\xB61zP\x13\x80\x9E\x0B\xB1\"\xDD\x12\x946\x90`\x04\x01a\x1E\xE2V[a\x18\xCBa!=V[a\x19Ma\x18\xF2a\x18\xDC6\x87\x89a\x1F\x8BV[a\x18\xE76\x8B\x8Da\x1F\x8BV[a\x01\xE66\x86\x88a\x1F\x8BV[\x98\x89\x98\x89_R`\x01\x8CR`@_ `\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x82T\x16\x17\x90Ua\x19@`@Q\x98\x89\x98``\x8AR``\x8A\x01\x91a \x10V[\x91\x87\x83\x03\x8D\x89\x01Ra \x10V[\x91\x84\x83\x03`@\x86\x01Ra \x10V[\x03\x90\xA2`@Q\x90\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iWa\x19~a!=V[`\x02T`\xFF\x81`@\x1C\x16\x15a\x19\xDEW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x02U\x7F]\xB9\xEE\nI[\xF2\xE6\xFF\x9C\x91\xA7\x83L\x1B\xA4\xFD\xD2D\xA5\xE8\xAANS{\xD3\x8A\xEA\xE4\xB0s\xAA` `@Q3\x81R\xA1\0[\x7F\x8D\xFC +\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x1Aoa\x1E\xBFV[3s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x03a\x1A\x98Wa\x03G\x90`\x045a#BV[\x7Ff\x97\xB22\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x03G`\x045a\x1A\xDFa\x1E\xBFV[\x90a\x1A\xF8a\x03=\x82_R_` R`\x01`@_ \x01T\x90V[a\"pV[4a\x01iW` `\x03\x196\x01\x12a\x01iW` a\x01\xEC`\x045_R_` R`\x01`@_ \x01T\x90V[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x1Bza\x1E\x9CV[`$5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_R`\x03` R`@_ a\x03\xE8B\x02B\x81\x04a\x03\xE8\x14B\x15\x17\x15a\x10~W` \x92`\x02T`\xFF\x81`@\x1C\x16\x15\x93\x84a\x1CLW[\x84a\x1C4W[\x84a\x1C\x1BW[P\x83a\x1B\xF9W[PPP`@Q\x90\x15\x15\x81R\xF3[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x93\x94Pa\x1C\x11\x92\x91\x16a\"8V[\x16\x11\x82\x80\x80a\x1B\xECV[\x90\x93PT_R`\x01\x84R`\xFF`@_ T\x16\x92\x85a\x1B\xE5V[`\x01\x81\x01Tg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x84\x10\x94Pa\x1B\xDFV[`\x01\x81\x01T`@\x1C`\xFF\x16\x15\x94Pa\x1B\xD9V[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW6`#\x82\x01\x12\x15a\x01iW\x80`\x04\x015g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW`$\x82\x01\x91`$6\x91\x83`\x05\x1B\x01\x01\x11a\x01iW3_\x90\x81R\x7F\xD2T@\xBF\xB1\xBF\x0BI\xFD\xBC\x97W\xF0\xBB\xB2\x98y\xA4L\x99vuf\x0B\xCFY\xBE]\xE7\x05_s` R`@\x90 T`\xFF\x16\x15a\x1D\xAEW_[\x81\x81\x10a\x1C\xF6W\0[\x80s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x1D!a\x1D\x1C`\x01\x94\x86\x88a\x1F\xDFV[a\x1F\xEFV[\x16_R`\x03` R\x81`@_ \x01h\x01\0\0\0\0\0\0\0\0\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82T\x16\x17\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x1D\x83a\x1D\x1C\x83\x86\x88a\x1F\xDFV[\x16\x7F\x99\xA7\x05\xA3\xC2\xC33\x9D\0Q\xF5k6\xA6\x0F\xEF\x91\xE3\x01B\xC93S\0&\x17\x99\x9F'\xAE\xC4\xAF_\x80\xA2\x01a\x1C\xEDV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9`$R`D_\xFD[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045\x90\x7F\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x82\x16\x80\x92\x03a\x01iW\x81\x7Fye\xDB\x0B\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0` \x93\x14\x90\x81\x15a\x1ErW[P\x15\x15\x81R\xF3[\x7F\x01\xFF\xC9\xA7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x91P\x14\x83a\x1EkV[`\x045\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWV[`$5\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWV[\x91\x81`\x1F\x84\x01\x12\x15a\x01iW\x825\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x01iW` \x83\x81\x86\x01\x95\x01\x01\x11a\x01iWV[\x90`\x1F\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x91\x01\x16\x81\x01\x90\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@RV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x12\xDEW`\x1F\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x16` \x01\x90V[\x92\x91\x92a\x1F\x97\x82a\x1FQV[\x91a\x1F\xA5`@Q\x93\x84a\x1F\x10V[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01iW\x82\x81` \x93\x84_\x96\x017\x01\x01RV[\x90\x80`\x1F\x83\x01\x12\x15a\x01iW\x81` a\x1F\xDC\x935\x91\x01a\x1F\x8BV[\x90V[\x91\x90\x81\x10\x15a\t\xA1W`\x05\x1B\x01\x90V[5s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x03a\x01iW\x90V[`\x1F\x82` \x94\x93\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x93\x81\x86R\x86\x86\x017_\x85\x82\x86\x01\x01R\x01\x16\x01\x01\x90V[\x91`0\x83Q\x14\x80\x15\x90a!1W[\x80\x15a!%W[a \xFDW` \x91\x82a \xF7\x92`@\x80Q\x95\x86\x94\x81\x80\x87\x01\x99\x7F\x93\x88\xD9Jw<\xA0\x17\xA6j\xADv\xDA\xE2\xDD;\xF7u\xF4M+u\xEF\x0B\xDDw\0{z\x1B\ne\x8BR\x80Q\x91\x82\x91\x01\x85\x89\x01^\x86\x01\x90\x83\x82\x01_\x81R\x81Q\x93\x84\x92\x01\x90^\x01\x01\x90_\x82R\x80Q\x92\x83\x91\x01\x82^\x01_\x81R\x03\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x81\x01\x83R\x82a\x1F\x10V[Q\x90 \x90V[\x7F7\xB4\x01\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P`0\x81Q\x14\x15a cV[P`0\x82Q\x14\x15a \\V[3_\x90\x81R\x7F\x9F\x02\xF9\xFF\x10\xB6sW\x9CT\x9D\xE5U\x9Ar(\xFB\x8B\xA7\xC3\xD8\x01\xE6\xCEa\x92\xF2\xDC\xA4_\x9FM` R`@\x90 T`\xFF\x16\x15a!uWV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8`$R`D_\xFD[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x16_R` R`\xFF`@_ T\x16\x15a!\xFCWPV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R`$R`D_\xFD[\x91\x90\x82\x01\x80\x92\x11a\x10~WV[a\x1F\xDC\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80a\"R\x93\x16\x91\x16a\"+V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x82\x10\x91\x18\x02g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x18a%bV[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`\xFF`@_ T\x16\x15_\x14a#<W\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`@_ `\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x82T\x16\x17\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x92\x16\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r_\x80\xA4`\x01\x90V[PP_\x90V[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`\xFF`@_ T\x16_\x14a#<W\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`@_ \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x81T\x16\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x92\x16\x90\x7F\xF69\x1F\\2\xD9\xC6\x9D*G\xEAg\x0BD)t\xB595\xD1\xED\xC7\xFDd\xEB!\xE0G\xA89\x17\x1B_\x80\xA4`\x01\x90V[\x81`\x1F\x82\x01\x12\x15a\x01iW\x80Q\x90a$!\x82a\x1FQV[\x92a$/`@Q\x94\x85a\x1F\x10V[\x82\x84R` \x83\x83\x01\x01\x11a\x01iW\x81_\x92` \x80\x93\x01\x83\x86\x01^\x83\x01\x01R\x90V[\x90\x80`\x1F\x83\x01\x12\x15a\x01iW\x81Q\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x12\xDEW\x82`\x05\x1B\x90`@Q\x93a$\x84` \x84\x01\x86a\x1F\x10V[\x84R` \x80\x85\x01\x92\x82\x01\x01\x92\x83\x11a\x01iW` \x01\x90[\x82\x82\x10a$\xA8WPPP\x90V[\x81Q\x81R` \x91\x82\x01\x91\x01a$\x9BV[\x90\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F` \x80\x94\x80Q\x91\x82\x91\x82\x87R\x01\x86\x86\x01^_\x85\x82\x86\x01\x01R\x01\x16\x01\x01\x90V[`@Q\x90`\xC0\x82\x01\x82\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@R_`\xA0\x83\x82\x81R``` \x82\x01R```@\x82\x01R``\x80\x82\x01R\x82`\x80\x82\x01R\x01RV[\x90\x82\x10\x15a\t\xA1W\x01\x90V[\x90\x93\x92\x93\x84\x83\x11a\x01iW\x84\x11a\x01iW\x81\x01\x92\x03\x90V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a%~Wg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90V[\x7Fm\xFC\xC6P\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`@`\x04R`$R`D_\xFD[\x90_\x19\x82\x01\x91\x82\x11a\x10~WV[\x91\x90\x82\x03\x91\x82\x11a\x10~WV[\x91\x80\x93\x91a%\xD6\x93a&'V[\x93\x90\x91\x93\x91a%\xE6\x81\x94\x86a%\xBCV[\x90`\x18\x81\x10\x15a%\xFEWP`\xFF`\x01[\x16\x03a\x133WV[a\x01\0\x11\x15a&\x10W`\xFF`\x02a%\xF6V[`\xFF`\x03a%\xF6V[_\x19\x81\x14a\x10~W`\x01\x01\x90V[\x91\x83\x94\x93\x91a&5\x93a&\xCFV[\x90\x81\x93\x92\x93\x94`\x02\x82\x95\x03a&qW\x82a&N\x91a%\xBCV[\x81\x11a&]Wa\x1F\xDC\x91a\"+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1E`\x04R`$_\xFD[\x91\x83\x94\x93\x91a&\x93\x93a&\xCFV[\x90\x81\x93\x92\x93\x94`\x03\x82\x95\x03a&\xACW\x82a&N\x91a%\xBCV[cO\xFCI?`\xE0\x1B_R`\x1F`\x04R`$_\xFD[`\xFF\x81\x11a\x10~W`\x01\x90\x1B\x90V[\x92\x90\x93\x91\x81\x81\x10\x15a'\xF8Wa&\xE6\x81\x86\x86a%>V[5\x94`\x1F\x86`\xFD\x1C\x96`\xF8\x1C\x16`\x01\x83\x01\x80\x93\x11a\x10~W\x82`\x18\x82\x10a'\xEEWP`\x1F\x81\x14\x80a'\xDAW[a'\xCFW`\x1B\x81\x11a'\xBBW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE8\x81\x01\x90\x81\x11a\x10~W\x82a'Ua'[\x92a&\xC0V[\x94a%\xBCV[\x83\x11a'\xA7W\x93_\x94_\x91[\x84\x83\x10a'{WPPP\x90a\x1F\xDC\x91a\"+V[\x90\x91\x95`\x01\x90a'\x95a'\x8E\x89\x87a\"+V[\x85\x85a%>V[5`\xF8\x1C\x90`\x08\x1B\x17\x96\x01\x91\x90a'gV[cO\xFCI?`\xE0\x1B_R`\x1D`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1C`\x04R`$_\xFD[PP\x92PP_\x19\x91\x90V[P`\x04\x87\x14\x80a'\x12WP`\x05\x87\x14a'\x12V[\x90\x95P\x93\x92PPPV[cO\xFCI?`\xE0\x1B_R`\x1B`\x04R`$_\xFD[\x93\x90\x92\x91\x95\x94_\x19\x82\x03a(cWPP\x84\x10\x15a(OW\x83a(0\x91`\xFF\x93a%>V[5`\xF8\x1C\x14a(?W`\x01\x91\x90V[`\x01\x82\x01\x80\x92\x11a\x10~W_\x91\x90V[cO\xFCI?`\xE0\x1B_R`!`\x04R`$_\xFD[\x10\x94\x93\x92PPPV[\x92\x91\x82a(}\x91\x95\x92\x95\x86\x86a&\xCFV[\x94\x90\x94\x95`\x02\x83\x14\x80\x15a)\xACW[\x15a(\x9FWPPPP\x82a&N\x91a%\xBCV[\x90\x92\x94`\x04\x83\x95\x93\x98\x97\x98\x14\x80\x15a)\xA2W[\x80\x15a)\x98W[a(\xC6W[PPPPPPV[\x85\x97\x93\x95\x96\x91\x92\x94\x96\x15a)\x84W`\x05\x96a(\xFE\x91`\x06\x82\x03a)xWP`\x01\x92\x93\x94\x95\x97\x91\x90[\x83\x89_\x94\x85\x93\x14\x98[\x88\x8Ba(\x0CV[\x90\x81\x90\x15a)cWP\x94\x80\x94\x93\x92\x91a)$\x89\x97\x88a)\x1C\x8Da%\xAEV[\x91\x88\x8Ca(lV[\x91a)FW[\x91a)7a(\xFE\x93a&\x19V[\x92\x91\x90\x80\x94\x95\x96\x97\x84\x92a(\xF7V[\x90a)]\x90\x87a)U\x8Ca%\xAEV[\x91\x87\x8Ba(lV[\x90a)*V[\x98PPPP\x93PPPP_\x80\x80\x80\x80\x80a(\xBEV[\x92\x93\x94\x95\x97\x91\x90a(\xEEV[cO\xFCI?`\xE0\x1B_R`\"`\x04R`$_\xFD[P`\x06\x85\x14a(\xB9V[P`\x05\x85\x14a(\xB2V[P`\x03\x83\x14a(\x8CV[\x92\x91\x90\x82\x82\x10\x80a*\x1CW[a*\x05Wa)\xCF\x93a&'V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a)\xF9W[Pa)\xE5WV[cO\xFCI?`\xE0\x1B_R`\x17`\x04R`$_\xFD[a\x02\0\x91P\x11_a)\xDEV[P\x80\x92P`\x01\x91P\x01\x80\x91\x11a\x10~W_\x91_\x91\x90V[P`\xF6a**\x83\x83\x87a%>V[5`\xF8\x1C\x14a)\xC2V[\x92\x91\x90\x82\x82\x10\x80a*nW[a*\x05Wa*M\x93a&'V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a*bWPa)\xE5WV[a\x04\0\x91P\x11_a)\xDEV[P`\xF6a*|\x83\x83\x87a%>V[5`\xF8\x1C\x14a*@V\xAD2(\xB6v\xF7\xD3\xCDB\x84\xA5D?\x17\xF1\x96+6\xE4\x91\xB3\n@\xB2@XI\xE5\x97\xBA_\xB5",
    );
    /// The runtime bytecode of the contract, as deployed on the network.
    ///
    /// ```text
    ///0x6080806040526004361015610012575f80fd5b5f3560e01c90816301ffc9a714611dfe5750806305f203d914611c5f5780631ed4237e14611b615780632298524614611b27578063248a9ca314611afd5780632f2ff15d14611ac057806336568abe14611a56578063393df8cb14611a065780633f4ba83a146119665780634f6c187d146118275780635c975abb14611802578063736c0d5b1461179a5780637c4acabf146117605780638456cb591461165f57806391d1485414611609578063a1bce388146115b9578063a217fddf1461159f578063a3747fef146103fc578063bb630b0214610349578063d547741f14610305578063d8e48689146102de578063e2ab41801461026a578063e63ab1e914610230578063e87fbc31146101f4578063fac263f31461016d5763fb1bcd881461013a575f80fd5b34610169576020600319360112610169576004355f526001602052602060ff60405f2054166040519015158152f35b5f80fd5b346101695760606003193601126101695760043567ffffffffffffffff81116101695761019e903690600401611fc1565b60243567ffffffffffffffff8111610169576101be903690600401611fc1565b906044359067ffffffffffffffff8211610169576020926101e66101ec933690600401611fc1565b9161204e565b604051908152f35b34610169575f6003193601126101695760206040517f000000000000000000000000000000000000000000000000000000000000000015158152f35b34610169575f6003193601126101695760206040517fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a818152f35b346101695760206003193601126101695760043561028661213d565b805f52600160205260405f207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0081541690557f30a301c843b1e4b858e4782d5d816d9c11808c8851e37b731538c9984e5d3abd5f80a2005b34610169575f60031936011261016957602067ffffffffffffffff60025416604051908152f35b3461016957604060031936011261016957610347600435610324611ebf565b9061034261033d825f525f602052600160405f20015490565b6121c5565b612342565b005b346101695760206003193601126101695760043567ffffffffffffffff81168091036101695761037761213d565b80156103d4576020817f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23927fffffffffffffffffffffffffffffffffffffffffffffffff00000000000000006002541617600255604051908152a1005b7f8974d2a4000000000000000000000000000000000000000000000000000000005f5260045ffd5b346101695760406003193601126101695760043567ffffffffffffffff81116101695761042d903690600401611ee2565b9060243567ffffffffffffffff81116101695761044e903690600401611ee2565b9060ff60025460401c16611577576040517fa903a277000000000000000000000000000000000000000000000000000000008152602060048201527f000000000000000000000000000000000000000000000000000000000000000073ffffffffffffffffffffffffffffffffffffffff16915f82806104d2602482018a8a612010565b0381865afa9384156114f2575f925f956114fd575b505f610548959361055a82969461053694604051998a98899788967fba8055ee0000000000000000000000000000000000000000000000000000000088526060600489015260648801906124b8565b906003198783030160248801526124b8565b91600319858403016044860152612010565b03925af180156114f2576113f7575b506105726124fb565b5061400082116113e4578115801590816113d0575b50156113c85760ff60015b166007810190818111908161107e57828510908115611347575b506113335761107e578260606105dc6105ca836105d49581886125c9565b979195908661222b565b9681876125c9565b9291500361131f57810361130b576040519260e084019284841067ffffffffffffffff8511176112de576005936040525f85525f60208601525f60408601525f6060860152610651866060926040516106358582611f10565b8436823760808901525f60a08901525f60c089015285856126cf565b959091036112cb579361066c8791865f9384925b888861280c565b90819015610cfd575090876106a66106898261069f958989612685565b92916106978497928261222b565b908a8a61254a565b3691611f8b565b602081519101207f8ce577cf664c36ba5130242bf5790c2675e9f4e6986a842b607821bee25372ee81145f146107425750505090600187511661072e57876106f691600189511789528686612685565b9291501561071a57879561070e61066c935b92612619565b92919080978492610665565b634ffc493f60e01b5f52600c60045260245ffd5b634ffc493f60e01b5f52601a60045260245ffd5b7f682a7e258d80bd2421d3103cbe71e3e3b82138116756b97b8256f061dc2f11fb81036107dd57505050600287511661072e57879561070e6107c37f501a3a7a4e0cf54b03f2488098bdd59bc1c2e8d741a300d6b25926d531733fef6107cb61069f6107bb8c61066c998f600281511790528d8d612685565b95908261222b565b908c8c61254a565b602081519101201460408b0152610708565b929793927f4ebf727c48eac2c66272456b06a885c5cc03e54d140f63b63b6fd10c1227958e810361087b57505050600487511661072e5787610827916004895117895286866126cf565b96919290969215801590610873575b61085f5761070e61066c9367ffffffffffffffff6108548c9a612562565b1660608b0152610708565b634ffc493f60e01b5f52600d60045260245ffd5b508615610836565b7f61585f8bc67a4b6d5891a4639a074964ac66fc2241dc0b36c157dc101325367a819a989799969a145f14610a4257505050600885511661072e576108cb886005926008885117885286896126cf565b93919290939203610a2e579096886108eb8199855f9b8c925b8a8d61280c565b90819015610a1557509061090091878a6126cf565b9199909915801590610a0a575b6109f65761091a8a6126c0565b918260208a0151166109e2578b6109409160309460208c01511760208c0152898c612627565b9b919b9390036109ce578b9a60038210610974575b505089939291856109686108eb93612619565b9b8c92969495966108e4565b91949392909a50608089015160038c10156109a15760059b909b1b909a0152899891929091908185610955565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52603260045260245ffd5b634ffc493f60e01b5f52601260045260245ffd5b634ffc493f60e01b5f52601160045260245ffd5b634ffc493f60e01b5f52601060045260245ffd5b5060208a101561090d565b905061070e91989697995061066c945094929194610708565b634ffc493f60e01b5f52600f60045260245ffd5b7f925cec779426f44d8d555e01d2683a3a765ce2fa7562ca7352aeb09dfc57ea6a819a96959997989a145f14610abb57505050601087511661072e5787610a9191601089511789528686612627565b92915015610aa757879561070e61066c93610708565b634ffc493f60e01b5f52600e60045260245ffd5b7f8a8cb7aa1da17ada103546ae6b4e13ccc2fafa17adf5f93925e0a0a4e5681a6a819a94969598979a145f14610bd457505050602081511661072e57610b0c8860049460208451178452868a6126cf565b97919490979403610bc057610b298994885f9687925b898d61280c565b90819015610b8e57506008851015610b7a5789610b4791878b612627565b95915015610b6657899488610b5e610b2993612619565b968792610b22565b634ffc493f60e01b5f52601560045260245ffd5b634ffc493f60e01b5f52601460045260245ffd5b939491975050969394909615610bac57879561070e61066c93610708565b634ffc493f60e01b5f52601660045260245ffd5b634ffc493f60e01b5f52601360045260245ffd5b92989596939493927fc7b28019ccfdbd30ffc65951d94bb85c9e2b8434111a000b5afd533ce65f57a48103610c3257505050604087511661072e57879561070e610c2a8861066c9560408c51178c528989612a34565b915050610708565b7f5e4ea5393e4327b3014bc32f2264336b0d1ee84a4cfd197c8ad7e1e16829a16a8103610c9157505050608087511661072e57879561070e610c808861066c9560808c51178c5289896129b6565b919060c08c015260a08b0152610708565b7f7ab1577440dd7bedf920cb6de2f9fc6bf7ba98c78c85a3fa1f8311aac95e175903610cdf57505061010087511661072e57879561070e610c2a8861066c956101008c51178c5289896129b6565b61066c9350610cf860108361070e938a8a9c969c61286c565b610708565b879250889150036112b7576040810151156112a35760018151161561128f5760048151161561127b57600881511615611267576010815116156112535760208151161561123f57610d4c6124fb565b9060a08101519260c08201511561122b57610d6884878761253e565b3560f81c9360808401948552601560c084015114611196575b506007806020840151160361118257606082015167ffffffffffffffff16835260808201515160308101919082811161107e57610dd192610dc391898961254a565b929060208601933691611f8b565b825260808301516020015160308101929083811161107e57610e0693610df8918a8a61254a565b939060408701943691611f8b565b83526080939093015160400151926030840180851161107e57610e31610e3c91610e49968b8b61254a565b938701933691611f8b565b825251915190519161204e565b91825f52600160205260ff60405f20541615611156575160ff169260018414158061114b575b6111235773ffffffffffffffffffffffffffffffffffffffff60a0830151169384156110fb57600214806110d3575b6110ab576103e84202914283046103e8144215171561107e575167ffffffffffffffff16918083116110455767ffffffffffffffff610ee1848260025416612238565b1690818110156110165750845f52600360205260405f20906001820190815460ff8160401c16610fd45767ffffffffffffffff16610f92577f6323f92c61a14077f3c42c97e7a22b5c1ad9a9febb1d7d0247e72d9b00c9822293866020999484610f87947fffffffffffffffffffffffffffffffffffffffffffffffff00000000000000008c9a97541617905555604051938493845260408a8501526040840191612010565b0390a3604051908152f35b73ffffffffffffffffffffffffffffffffffffffff877f45ed80e9000000000000000000000000000000000000000000000000000000005f521660045260245ffd5b73ffffffffffffffffffffffffffffffffffffffff887fb6fa8b8b000000000000000000000000000000000000000000000000000000005f521660045260245ffd5b907f91cc37bc000000000000000000000000000000000000000000000000000000005f5260045260245260445ffd5b67ffffffffffffffff837fa744348c000000000000000000000000000000000000000000000000000000005f521660045260245260445ffd5b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601160045260245ffd5b7fadb83a62000000000000000000000000000000000000000000000000000000005f5260045ffd5b507f000000000000000000000000000000000000000000000000000000000000000015610e9e565b7f45f4dbc2000000000000000000000000000000000000000000000000000000005f5260045ffd5b7f438c4873000000000000000000000000000000000000000000000000000000005f5260045ffd5b506002841415610e6f565b827f9bdbf576000000000000000000000000000000000000000000000000000000005f5260045260245ffd5b634ffc493f60e01b5f52601960045260245ffd5b600181019081811161107e576015810180911161107e576111b891888861254a565b90357fffffffffffffffffffffffffffffffffffffffff000000000000000000000000811691601481106111f6575b5050811c60a084015286610d81565b7fffffffffffffffffffffffffffffffffffffffff0000000000000000000000009250829060140360031b1b161687806111e7565b634ffc493f60e01b5f52601860045260245ffd5b634ffc493f60e01b5f52600b60045260245ffd5b634ffc493f60e01b5f52600a60045260245ffd5b634ffc493f60e01b5f52600960045260245ffd5b634ffc493f60e01b5f52600860045260245ffd5b634ffc493f60e01b5f52600760045260245ffd5b634ffc493f60e01b5f52600660045260245ffd5b634ffc493f60e01b5f52600560045260245ffd5b634ffc493f60e01b5f526004805260245ffd5b7f4e487b71000000000000000000000000000000000000000000000000000000005f52604160045260245ffd5b634ffc493f60e01b5f52600360045260245ffd5b634ffc493f60e01b5f52600260045260245ffd5b634ffc493f60e01b5f52600160045260245ffd5b9150507f8444a1013822a0000000000000000000000000000000000000000000000000007fffffffffffffff00000000000000000000000000000000000000000000000000611399845f94888861254a565b903582811691600781106113b3575b5050161415856105ac565b839250829060070360031b1b161687806113a8565b60ff5f610592565b90506109a15760d2813560f81c1483610587565b634ffc493f60e01b5f525f60045260245ffd5b3d805f833e6114068183611f10565b8101906020818303126101695780519067ffffffffffffffff82116101695701610120818303126101695760405191610120830183811067ffffffffffffffff8211176112de5760405281518352602082015167ffffffffffffffff8116810361016957602084015260408201516040840152606082015167ffffffffffffffff81116101695781611499918401612450565b60608401526080820151608084015260a08201519167ffffffffffffffff8311610169576114ce610100939284938301612450565b60a085015260c081015160c085015260e081015160e0850152015191015282610569565b6040513d5f823e3d90fd5b94509150913d805f863e6115118186611f10565b84019360408186031261016957805167ffffffffffffffff8111610169578561153b91830161240a565b9460208201519567ffffffffffffffff87116101695761055a5f9661156988946105489a610536970161240a565b9850949650509391506104e7565b7fd93c0665000000000000000000000000000000000000000000000000000000005f5260045ffd5b34610169575f6003193601126101695760206040515f8152f35b34610169575f60031936011261016957602060405173ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000168152f35b3461016957604060031936011261016957611622611ebf565b6004355f525f60205273ffffffffffffffffffffffffffffffffffffffff60405f2091165f52602052602060ff60405f2054166040519015158152f35b34610169575f60031936011261016957335f9081527f21196f640a56a3757650b77423ad6ac17359e9031de033542cc6d80703b6b6fb602052604090205460ff16156117105760025460ff8160401c16611577577fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff680100000000000000009116176002557f62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a2586020604051338152a1005b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a8160245260445ffd5b34610169575f6003193601126101695760206040517fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d98152f35b346101695760206003193601126101695773ffffffffffffffffffffffffffffffffffffffff6117c8611e9c565b165f526003602052606060405f2060ff6001825492015460405192835267ffffffffffffffff8116602084015260401c1615156040820152f35b34610169575f60031936011261016957602060ff60025460401c166040519015158152f35b346101695760606003193601126101695760043567ffffffffffffffff811161016957611858903690600401611ee2565b9060243567ffffffffffffffff811161016957611879903690600401611ee2565b90916044359067ffffffffffffffff82116101695760209461195b6118c37f180372950f1a673010f4cbc57656d302558afda3b6317a5013809e0bb122dd12943690600401611ee2565b6118cb61213d565b61194d6118f26118dc368789611f8b565b6118e7368b8d611f8b565b6101e6368688611f8b565b988998895f5260018c5260405f2060017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0082541617905561194060405198899860608a5260608a0191612010565b918783038d890152612010565b918483036040860152612010565b0390a2604051908152f35b34610169575f6003193601126101695761197e61213d565b60025460ff8160401c16156119de577fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff166002557f5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa6020604051338152a1005b7f8dfc202b000000000000000000000000000000000000000000000000000000005f5260045ffd5b34610169575f60031936011261016957602060405173ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000168152f35b3461016957604060031936011261016957611a6f611ebf565b3373ffffffffffffffffffffffffffffffffffffffff821603611a985761034790600435612342565b7f6697b232000000000000000000000000000000000000000000000000000000005f5260045ffd5b3461016957604060031936011261016957610347600435611adf611ebf565b90611af861033d825f525f602052600160405f20015490565b612270565b346101695760206003193601126101695760206101ec6004355f525f602052600160405f20015490565b34610169575f6003193601126101695760206040517f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd88152f35b3461016957604060031936011261016957611b7a611e9c565b6024359067ffffffffffffffff821682036101695773ffffffffffffffffffffffffffffffffffffffff165f52600360205260405f206103e842024281046103e8144215171561107e5760209260025460ff8160401c16159384611c4c575b84611c34575b84611c1b575b5083611bf9575b5050506040519015158152f35b67ffffffffffffffff80939450611c11929116612238565b1611828080611bec565b909350545f526001845260ff60405f2054169285611be5565b600181015467ffffffffffffffff1684109450611bdf565b600181015460401c60ff16159450611bd9565b346101695760206003193601126101695760043567ffffffffffffffff8111610169573660238201121561016957806004013567ffffffffffffffff8111610169576024820191602436918360051b01011161016957335f9081527fd25440bfb1bf0b49fdbc9757f0bbb29879a44c997675660bcf59be5de7055f73602052604090205460ff1615611dae575f5b818110611cf657005b8073ffffffffffffffffffffffffffffffffffffffff611d21611d1c6001948688611fdf565b611fef565b165f5260036020528160405f2001680100000000000000007fffffffffffffffffffffffffffffffffffffffffffffff00ffffffffffffffff82541617905573ffffffffffffffffffffffffffffffffffffffff611d83611d1c838688611fdf565b167f99a705a3c2c3339d0051f56b36a60fef91e30142c93353002617999f27aec4af5f80a201611ced565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d960245260445ffd5b3461016957602060031936011261016957600435907fffffffff00000000000000000000000000000000000000000000000000000000821680920361016957817f7965db0b0000000000000000000000000000000000000000000000000000000060209314908115611e72575b5015158152f35b7f01ffc9a70000000000000000000000000000000000000000000000000000000091501483611e6b565b6004359073ffffffffffffffffffffffffffffffffffffffff8216820361016957565b6024359073ffffffffffffffffffffffffffffffffffffffff8216820361016957565b9181601f840112156101695782359167ffffffffffffffff8311610169576020838186019501011161016957565b90601f7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0910116810190811067ffffffffffffffff8211176112de57604052565b67ffffffffffffffff81116112de57601f017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe01660200190565b929192611f9782611f51565b91611fa56040519384611f10565b829481845281830111610169578281602093845f960137010152565b9080601f8301121561016957816020611fdc93359101611f8b565b90565b91908110156109a15760051b0190565b3573ffffffffffffffffffffffffffffffffffffffff811681036101695790565b601f82602094937fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe093818652868601375f8582860101520116010190565b916030835114801590612131575b8015612125575b6120fd57602091826120f7926040805195869481808701997f9388d94a773ca017a66aad76dae2dd3bf775f44d2b75ef0bdd77007b7a1b0a658b528051918291018589015e8601908382015f8152815193849201905e0101905f8252805192839101825e015f8152037fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08101835282611f10565b51902090565b7f37b40106000000000000000000000000000000000000000000000000000000005f5260045ffd5b50603081511415612063565b5060308251141561205c565b335f9081527f9f02f9ff10b673579c549de5559a7228fb8ba7c3d801e6ce6192f2dca45f9f4d602052604090205460ff161561217557565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f52336004527f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd860245260445ffd5b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff33165f5260205260ff60405f205416156121fc5750565b7fe2517d3f000000000000000000000000000000000000000000000000000000005f523360045260245260445ffd5b9190820180921161107e57565b611fdc9167ffffffffffffffff806122529316911661222b565b67ffffffffffffffff80821091180267ffffffffffffffff18612562565b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260ff60405f205416155f1461233c57805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260405f2060017fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0082541617905573ffffffffffffffffffffffffffffffffffffffff339216907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d5f80a4600190565b50505f90565b805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260ff60405f2054165f1461233c57805f525f60205260405f2073ffffffffffffffffffffffffffffffffffffffff83165f5260205260405f207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff00815416905573ffffffffffffffffffffffffffffffffffffffff339216907ff6391f5c32d9c69d2a47ea670b442974b53935d1edc7fd64eb21e047a839171b5f80a4600190565b81601f820112156101695780519061242182611f51565b9261242f6040519485611f10565b8284526020838301011161016957815f9260208093018386015e8301015290565b9080601f830112156101695781519167ffffffffffffffff83116112de578260051b90604051936124846020840186611f10565b845260208085019282010192831161016957602001905b8282106124a85750505090565b815181526020918201910161249b565b907fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f602080948051918291828752018686015e5f8582860101520116010190565b6040519060c0820182811067ffffffffffffffff8211176112de576040525f60a08382815260606020820152606060408201526060808201528260808201520152565b908210156109a1570190565b90939293848311610169578411610169578101920390565b67ffffffffffffffff811161257e5767ffffffffffffffff1690565b7f6dfcc650000000000000000000000000000000000000000000000000000000005f52604060045260245260445ffd5b905f19820191821161107e57565b9190820391821161107e57565b918093916125d693612627565b93909193916125e68194866125bc565b9060188110156125fe575060ff60015b160361133357565b61010011156126105760ff60026125f6565b60ff60036125f6565b5f19811461107e5760010190565b9183949391612635936126cf565b9081939293946002829503612671578261264e916125bc565b811161265d57611fdc9161222b565b634ffc493f60e01b5f52602060045260245ffd5b634ffc493f60e01b5f52601e60045260245ffd5b9183949391612693936126cf565b90819392939460038295036126ac578261264e916125bc565b634ffc493f60e01b5f52601f60045260245ffd5b60ff811161107e576001901b90565b92909391818110156127f8576126e681868661253e565b3594601f8660fd1c9660f81c166001830180931161107e5782601882106127ee5750601f8114806127da575b6127cf57601b81116127bb577fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe8810190811161107e578261275561275b926126c0565b946125bc565b83116127a757935f945f915b84831061277b5750505090611fdc9161222b565b90919560019061279561278e898761222b565b858561253e565b3560f81c9060081b1796019190612767565b634ffc493f60e01b5f52601d60045260245ffd5b634ffc493f60e01b5f52601c60045260245ffd5b50509250505f199190565b506004871480612712575060058714612712565b9095509392505050565b634ffc493f60e01b5f52601b60045260245ffd5b9390929195945f19820361286357505084101561284f57836128309160ff9361253e565b3560f81c1461283f5760019190565b6001820180921161107e575f9190565b634ffc493f60e01b5f52602160045260245ffd5b10949392505050565b92918261287d9195929586866126cf565b949094956002831480156129ac575b1561289f57505050508261264e916125bc565b90929460048395939897981480156129a2575b8015612998575b6128c6575b505050505050565b85979395969192949615612984576005966128fe916006820361297857506001929394959791905b83895f94859314985b888b61280c565b90819015612963575094809493929161292489978861291c8d6125ae565b91888c61286c565b91612946575b916129376128fe93612619565b929190809495969784926128f7565b9061295d90876129558c6125ae565b91878b61286c565b9061292a565b985050505093505050505f80808080806128be565b929394959791906128ee565b634ffc493f60e01b5f52602260045260245ffd5b50600685146128b9565b50600585146128b2565b506003831461288c565b92919082821080612a1c575b612a05576129cf93612627565b919290919082158381156129f9575b506129e557565b634ffc493f60e01b5f52601760045260245ffd5b6102009150115f6129de565b50809250600191500180911161107e575f915f9190565b5060f6612a2a83838761253e565b3560f81c146129c2565b92919082821080612a6e575b612a0557612a4d93612627565b91929091908215838115612a6257506129e557565b6104009150115f6129de565b5060f6612a7c83838761253e565b3560f81c14612a4056
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static DEPLOYED_BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\x80\x80`@R`\x046\x10\x15a\0\x12W_\x80\xFD[_5`\xE0\x1C\x90\x81c\x01\xFF\xC9\xA7\x14a\x1D\xFEWP\x80c\x05\xF2\x03\xD9\x14a\x1C_W\x80c\x1E\xD4#~\x14a\x1BaW\x80c\"\x98RF\x14a\x1B'W\x80c$\x8A\x9C\xA3\x14a\x1A\xFDW\x80c//\xF1]\x14a\x1A\xC0W\x80c6V\x8A\xBE\x14a\x1AVW\x80c9=\xF8\xCB\x14a\x1A\x06W\x80c?K\xA8:\x14a\x19fW\x80cOl\x18}\x14a\x18'W\x80c\\\x97Z\xBB\x14a\x18\x02W\x80csl\r[\x14a\x17\x9AW\x80c|J\xCA\xBF\x14a\x17`W\x80c\x84V\xCBY\x14a\x16_W\x80c\x91\xD1HT\x14a\x16\tW\x80c\xA1\xBC\xE3\x88\x14a\x15\xB9W\x80c\xA2\x17\xFD\xDF\x14a\x15\x9FW\x80c\xA3t\x7F\xEF\x14a\x03\xFCW\x80c\xBBc\x0B\x02\x14a\x03IW\x80c\xD5Gt\x1F\x14a\x03\x05W\x80c\xD8\xE4\x86\x89\x14a\x02\xDEW\x80c\xE2\xABA\x80\x14a\x02jW\x80c\xE6:\xB1\xE9\x14a\x020W\x80c\xE8\x7F\xBC1\x14a\x01\xF4W\x80c\xFA\xC2c\xF3\x14a\x01mWc\xFB\x1B\xCD\x88\x14a\x01:W_\x80\xFD[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045_R`\x01` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[_\x80\xFD[4a\x01iW```\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x01\x9E\x906\x90`\x04\x01a\x1F\xC1V[`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x01\xBE\x906\x90`\x04\x01a\x1F\xC1V[\x90`D5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW` \x92a\x01\xE6a\x01\xEC\x936\x90`\x04\x01a\x1F\xC1V[\x91a NV[`@Q\x90\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15\x15\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81\x81R\xF3[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045a\x02\x86a!=V[\x80_R`\x01` R`@_ \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x81T\x16\x90U\x7F0\xA3\x01\xC8C\xB1\xE4\xB8X\xE4x-]\x81m\x9C\x11\x80\x8C\x88Q\xE3{s\x158\xC9\x98N]:\xBD_\x80\xA2\0[4a\x01iW_`\x03\x196\x01\x12a\x01iW` g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\x02T\x16`@Q\x90\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x03G`\x045a\x03$a\x1E\xBFV[\x90a\x03Ba\x03=\x82_R_` R`\x01`@_ \x01T\x90V[a!\xC5V[a#BV[\0[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x80\x91\x03a\x01iWa\x03wa!=V[\x80\x15a\x03\xD4W` \x81\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x92\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0`\x02T\x16\x17`\x02U`@Q\x90\x81R\xA1\0[\x7F\x89t\xD2\xA4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW`@`\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x04-\x906\x90`\x04\x01a\x1E\xE2V[\x90`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x04N\x906\x90`\x04\x01a\x1E\xE2V[\x90`\xFF`\x02T`@\x1C\x16a\x15wW`@Q\x7F\xA9\x03\xA2w\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R` `\x04\x82\x01R\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91_\x82\x80a\x04\xD2`$\x82\x01\x8A\x8Aa \x10V[\x03\x81\x86Z\xFA\x93\x84\x15a\x14\xF2W_\x92_\x95a\x14\xFDW[P_a\x05H\x95\x93a\x05Z\x82\x96\x94a\x056\x94`@Q\x99\x8A\x98\x89\x97\x88\x96\x7F\xBA\x80U\xEE\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x88R```\x04\x89\x01R`d\x88\x01\x90a$\xB8V[\x90`\x03\x19\x87\x83\x03\x01`$\x88\x01Ra$\xB8V[\x91`\x03\x19\x85\x84\x03\x01`D\x86\x01Ra \x10V[\x03\x92Z\xF1\x80\x15a\x14\xF2Wa\x13\xF7W[Pa\x05ra$\xFBV[Pa@\0\x82\x11a\x13\xE4W\x81\x15\x80\x15\x90\x81a\x13\xD0W[P\x15a\x13\xC8W`\xFF`\x01[\x16`\x07\x81\x01\x90\x81\x81\x11\x90\x81a\x10~W\x82\x85\x10\x90\x81\x15a\x13GW[Pa\x133Wa\x10~W\x82``a\x05\xDCa\x05\xCA\x83a\x05\xD4\x95\x81\x88a%\xC9V[\x97\x91\x95\x90\x86a\"+V[\x96\x81\x87a%\xC9V[\x92\x91P\x03a\x13\x1FW\x81\x03a\x13\x0BW`@Q\x92`\xE0\x84\x01\x92\x84\x84\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x11\x17a\x12\xDEW`\x05\x93`@R_\x85R_` \x86\x01R_`@\x86\x01R_``\x86\x01Ra\x06Q\x86``\x92`@Qa\x065\x85\x82a\x1F\x10V[\x846\x827`\x80\x89\x01R_`\xA0\x89\x01R_`\xC0\x89\x01R\x85\x85a&\xCFV[\x95\x90\x91\x03a\x12\xCBW\x93a\x06l\x87\x91\x86_\x93\x84\x92[\x88\x88a(\x0CV[\x90\x81\x90\x15a\x0C\xFDWP\x90\x87a\x06\xA6a\x06\x89\x82a\x06\x9F\x95\x89\x89a&\x85V[\x92\x91a\x06\x97\x84\x97\x92\x82a\"+V[\x90\x8A\x8Aa%JV[6\x91a\x1F\x8BV[` \x81Q\x91\x01 \x7F\x8C\xE5w\xCFfL6\xBAQ0$+\xF5y\x0C&u\xE9\xF4\xE6\x98j\x84+`x!\xBE\xE2Sr\xEE\x81\x14_\x14a\x07BWPPP\x90`\x01\x87Q\x16a\x07.W\x87a\x06\xF6\x91`\x01\x89Q\x17\x89R\x86\x86a&\x85V[\x92\x91P\x15a\x07\x1AW\x87\x95a\x07\x0Ea\x06l\x93[\x92a&\x19V[\x92\x91\x90\x80\x97\x84\x92a\x06eV[cO\xFCI?`\xE0\x1B_R`\x0C`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1A`\x04R`$_\xFD[\x7Fh*~%\x8D\x80\xBD$!\xD3\x10<\xBEq\xE3\xE3\xB8!8\x11gV\xB9{\x82V\xF0a\xDC/\x11\xFB\x81\x03a\x07\xDDWPPP`\x02\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x07\xC3\x7FP\x1A:zN\x0C\xF5K\x03\xF2H\x80\x98\xBD\xD5\x9B\xC1\xC2\xE8\xD7A\xA3\0\xD6\xB2Y&\xD51s?\xEFa\x07\xCBa\x06\x9Fa\x07\xBB\x8Ca\x06l\x99\x8F`\x02\x81Q\x17\x90R\x8D\x8Da&\x85V[\x95\x90\x82a\"+V[\x90\x8C\x8Ca%JV[` \x81Q\x91\x01 \x14`@\x8B\x01Ra\x07\x08V[\x92\x97\x93\x92\x7FN\xBFr|H\xEA\xC2\xC6brEk\x06\xA8\x85\xC5\xCC\x03\xE5M\x14\x0Fc\xB6;o\xD1\x0C\x12'\x95\x8E\x81\x03a\x08{WPPP`\x04\x87Q\x16a\x07.W\x87a\x08'\x91`\x04\x89Q\x17\x89R\x86\x86a&\xCFV[\x96\x91\x92\x90\x96\x92\x15\x80\x15\x90a\x08sW[a\x08_Wa\x07\x0Ea\x06l\x93g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x08T\x8C\x9Aa%bV[\x16``\x8B\x01Ra\x07\x08V[cO\xFCI?`\xE0\x1B_R`\r`\x04R`$_\xFD[P\x86\x15a\x086V[\x7FaX_\x8B\xC6zKmX\x91\xA4c\x9A\x07Id\xACf\xFC\"A\xDC\x0B6\xC1W\xDC\x10\x13%6z\x81\x9A\x98\x97\x99\x96\x9A\x14_\x14a\nBWPPP`\x08\x85Q\x16a\x07.Wa\x08\xCB\x88`\x05\x92`\x08\x88Q\x17\x88R\x86\x89a&\xCFV[\x93\x91\x92\x90\x93\x92\x03a\n.W\x90\x96\x88a\x08\xEB\x81\x99\x85_\x9B\x8C\x92[\x8A\x8Da(\x0CV[\x90\x81\x90\x15a\n\x15WP\x90a\t\0\x91\x87\x8Aa&\xCFV[\x91\x99\x90\x99\x15\x80\x15\x90a\n\nW[a\t\xF6Wa\t\x1A\x8Aa&\xC0V[\x91\x82` \x8A\x01Q\x16a\t\xE2W\x8Ba\t@\x91`0\x94` \x8C\x01Q\x17` \x8C\x01R\x89\x8Ca&'V[\x9B\x91\x9B\x93\x90\x03a\t\xCEW\x8B\x9A`\x03\x82\x10a\ttW[PP\x89\x93\x92\x91\x85a\tha\x08\xEB\x93a&\x19V[\x9B\x8C\x92\x96\x94\x95\x96a\x08\xE4V[\x91\x94\x93\x92\x90\x9AP`\x80\x89\x01Q`\x03\x8C\x10\x15a\t\xA1W`\x05\x9B\x90\x9B\x1B\x90\x9A\x01R\x89\x98\x91\x92\x90\x91\x90\x81\x85a\tUV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`2`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x12`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x11`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x10`\x04R`$_\xFD[P` \x8A\x10\x15a\t\rV[\x90Pa\x07\x0E\x91\x98\x96\x97\x99Pa\x06l\x94P\x94\x92\x91\x94a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x0F`\x04R`$_\xFD[\x7F\x92\\\xECw\x94&\xF4M\x8DU^\x01\xD2h::v\\\xE2\xFAub\xCAsR\xAE\xB0\x9D\xFCW\xEAj\x81\x9A\x96\x95\x99\x97\x98\x9A\x14_\x14a\n\xBBWPPP`\x10\x87Q\x16a\x07.W\x87a\n\x91\x91`\x10\x89Q\x17\x89R\x86\x86a&'V[\x92\x91P\x15a\n\xA7W\x87\x95a\x07\x0Ea\x06l\x93a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x0E`\x04R`$_\xFD[\x7F\x8A\x8C\xB7\xAA\x1D\xA1z\xDA\x105F\xAEkN\x13\xCC\xC2\xFA\xFA\x17\xAD\xF5\xF99%\xE0\xA0\xA4\xE5h\x1Aj\x81\x9A\x94\x96\x95\x98\x97\x9A\x14_\x14a\x0B\xD4WPPP` \x81Q\x16a\x07.Wa\x0B\x0C\x88`\x04\x94` \x84Q\x17\x84R\x86\x8Aa&\xCFV[\x97\x91\x94\x90\x97\x94\x03a\x0B\xC0Wa\x0B)\x89\x94\x88_\x96\x87\x92[\x89\x8Da(\x0CV[\x90\x81\x90\x15a\x0B\x8EWP`\x08\x85\x10\x15a\x0BzW\x89a\x0BG\x91\x87\x8Ba&'V[\x95\x91P\x15a\x0BfW\x89\x94\x88a\x0B^a\x0B)\x93a&\x19V[\x96\x87\x92a\x0B\"V[cO\xFCI?`\xE0\x1B_R`\x15`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x14`\x04R`$_\xFD[\x93\x94\x91\x97PP\x96\x93\x94\x90\x96\x15a\x0B\xACW\x87\x95a\x07\x0Ea\x06l\x93a\x07\x08V[cO\xFCI?`\xE0\x1B_R`\x16`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x13`\x04R`$_\xFD[\x92\x98\x95\x96\x93\x94\x93\x92\x7F\xC7\xB2\x80\x19\xCC\xFD\xBD0\xFF\xC6YQ\xD9K\xB8\\\x9E+\x844\x11\x1A\0\x0BZ\xFDS<\xE6_W\xA4\x81\x03a\x0C2WPPP`@\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C*\x88a\x06l\x95`@\x8CQ\x17\x8CR\x89\x89a*4V[\x91PPa\x07\x08V[\x7F^N\xA59>C'\xB3\x01K\xC3/\"d3k\r\x1E\xE8JL\xFD\x19|\x8A\xD7\xE1\xE1h)\xA1j\x81\x03a\x0C\x91WPPP`\x80\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C\x80\x88a\x06l\x95`\x80\x8CQ\x17\x8CR\x89\x89a)\xB6V[\x91\x90`\xC0\x8C\x01R`\xA0\x8B\x01Ra\x07\x08V[\x7Fz\xB1Wt@\xDD{\xED\xF9 \xCBm\xE2\xF9\xFCk\xF7\xBA\x98\xC7\x8C\x85\xA3\xFA\x1F\x83\x11\xAA\xC9^\x17Y\x03a\x0C\xDFWPPa\x01\0\x87Q\x16a\x07.W\x87\x95a\x07\x0Ea\x0C*\x88a\x06l\x95a\x01\0\x8CQ\x17\x8CR\x89\x89a)\xB6V[a\x06l\x93Pa\x0C\xF8`\x10\x83a\x07\x0E\x93\x8A\x8A\x9C\x96\x9Ca(lV[a\x07\x08V[\x87\x92P\x88\x91P\x03a\x12\xB7W`@\x81\x01Q\x15a\x12\xA3W`\x01\x81Q\x16\x15a\x12\x8FW`\x04\x81Q\x16\x15a\x12{W`\x08\x81Q\x16\x15a\x12gW`\x10\x81Q\x16\x15a\x12SW` \x81Q\x16\x15a\x12?Wa\rLa$\xFBV[\x90`\xA0\x81\x01Q\x92`\xC0\x82\x01Q\x15a\x12+Wa\rh\x84\x87\x87a%>V[5`\xF8\x1C\x93`\x80\x84\x01\x94\x85R`\x15`\xC0\x84\x01Q\x14a\x11\x96W[P`\x07\x80` \x84\x01Q\x16\x03a\x11\x82W``\x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x83R`\x80\x82\x01QQ`0\x81\x01\x91\x90\x82\x81\x11a\x10~Wa\r\xD1\x92a\r\xC3\x91\x89\x89a%JV[\x92\x90` \x86\x01\x936\x91a\x1F\x8BV[\x82R`\x80\x83\x01Q` \x01Q`0\x81\x01\x92\x90\x83\x81\x11a\x10~Wa\x0E\x06\x93a\r\xF8\x91\x8A\x8Aa%JV[\x93\x90`@\x87\x01\x946\x91a\x1F\x8BV[\x83R`\x80\x93\x90\x93\x01Q`@\x01Q\x92`0\x84\x01\x80\x85\x11a\x10~Wa\x0E1a\x0E<\x91a\x0EI\x96\x8B\x8Ba%JV[\x93\x87\x01\x936\x91a\x1F\x8BV[\x82RQ\x91Q\x90Q\x91a NV[\x91\x82_R`\x01` R`\xFF`@_ T\x16\x15a\x11VWQ`\xFF\x16\x92`\x01\x84\x14\x15\x80a\x11KW[a\x11#Ws\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x83\x01Q\x16\x93\x84\x15a\x10\xFBW`\x02\x14\x80a\x10\xD3W[a\x10\xABWa\x03\xE8B\x02\x91B\x83\x04a\x03\xE8\x14B\x15\x17\x15a\x10~WQg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91\x80\x83\x11a\x10EWg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x0E\xE1\x84\x82`\x02T\x16a\"8V[\x16\x90\x81\x81\x10\x15a\x10\x16WP\x84_R`\x03` R`@_ \x90`\x01\x82\x01\x90\x81T`\xFF\x81`@\x1C\x16a\x0F\xD4Wg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x0F\x92W\x7Fc#\xF9,a\xA1@w\xF3\xC4,\x97\xE7\xA2+\\\x1A\xD9\xA9\xFE\xBB\x1D}\x02G\xE7-\x9B\0\xC9\x82\"\x93\x86` \x99\x94\x84a\x0F\x87\x94\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\x8C\x9A\x97T\x16\x17\x90UU`@Q\x93\x84\x93\x84R`@\x8A\x85\x01R`@\x84\x01\x91a \x10V[\x03\x90\xA3`@Q\x90\x81R\xF3[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x7FE\xED\x80\xE9\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$_\xFD[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x88\x7F\xB6\xFA\x8B\x8B\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$_\xFD[\x90\x7F\x91\xCC7\xBC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04R`$R`D_\xFD[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x7F\xA7D4\x8C\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R\x16`\x04R`$R`D_\xFD[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x11`\x04R`$_\xFD[\x7F\xAD\xB8:b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15a\x0E\x9EV[\x7FE\xF4\xDB\xC2\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[\x7FC\x8CHs\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P`\x02\x84\x14\x15a\x0EoV[\x82\x7F\x9B\xDB\xF5v\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x19`\x04R`$_\xFD[`\x01\x81\x01\x90\x81\x81\x11a\x10~W`\x15\x81\x01\x80\x91\x11a\x10~Wa\x11\xB8\x91\x88\x88a%JV[\x905\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\x81\x16\x91`\x14\x81\x10a\x11\xF6W[PP\x81\x1C`\xA0\x84\x01R\x86a\r\x81V[\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\x92P\x82\x90`\x14\x03`\x03\x1B\x1B\x16\x16\x87\x80a\x11\xE7V[cO\xFCI?`\xE0\x1B_R`\x18`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x0B`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\n`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\t`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x08`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x07`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x06`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x05`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x04\x80R`$_\xFD[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`A`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x03`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x02`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x01`\x04R`$_\xFD[\x91PP\x7F\x84D\xA1\x018\"\xA0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x13\x99\x84_\x94\x88\x88a%JV[\x905\x82\x81\x16\x91`\x07\x81\x10a\x13\xB3W[PP\x16\x14\x15\x85a\x05\xACV[\x83\x92P\x82\x90`\x07\x03`\x03\x1B\x1B\x16\x16\x87\x80a\x13\xA8V[`\xFF_a\x05\x92V[\x90Pa\t\xA1W`\xD2\x815`\xF8\x1C\x14\x83a\x05\x87V[cO\xFCI?`\xE0\x1B_R_`\x04R`$_\xFD[=\x80_\x83>a\x14\x06\x81\x83a\x1F\x10V[\x81\x01\x90` \x81\x83\x03\x12a\x01iW\x80Q\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW\x01a\x01 \x81\x83\x03\x12a\x01iW`@Q\x91a\x01 \x83\x01\x83\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@R\x81Q\x83R` \x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x03a\x01iW` \x84\x01R`@\x82\x01Q`@\x84\x01R``\x82\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW\x81a\x14\x99\x91\x84\x01a$PV[``\x84\x01R`\x80\x82\x01Q`\x80\x84\x01R`\xA0\x82\x01Q\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x01iWa\x14\xCEa\x01\0\x93\x92\x84\x93\x83\x01a$PV[`\xA0\x85\x01R`\xC0\x81\x01Q`\xC0\x85\x01R`\xE0\x81\x01Q`\xE0\x85\x01R\x01Q\x91\x01R\x82a\x05iV[`@Q=_\x82>=\x90\xFD[\x94P\x91P\x91=\x80_\x86>a\x15\x11\x81\x86a\x1F\x10V[\x84\x01\x93`@\x81\x86\x03\x12a\x01iW\x80Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW\x85a\x15;\x91\x83\x01a$\nV[\x94` \x82\x01Q\x95g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x11a\x01iWa\x05Z_\x96a\x15i\x88\x94a\x05H\x9Aa\x056\x97\x01a$\nV[\x98P\x94\x96PP\x93\x91Pa\x04\xE7V[\x7F\xD9<\x06e\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q_\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x16\"a\x1E\xBFV[`\x045_R_` Rs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`@_ \x91\x16_R` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW3_\x90\x81R\x7F!\x19od\nV\xA3uvP\xB7t#\xADj\xC1sY\xE9\x03\x1D\xE03T,\xC6\xD8\x07\x03\xB6\xB6\xFB` R`@\x90 T`\xFF\x16\x15a\x17\x10W`\x02T`\xFF\x81`@\x1C\x16a\x15wW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFh\x01\0\0\0\0\0\0\0\0\x91\x16\x17`\x02U\x7Fb\xE7\x8C\xEA\x01\xBE\xE3 \xCDNB\x02p\xB5\xEAt\0\r\x11\xB0\xC9\xF7GT\xEB\xDB\xFCTK\x05\xA2X` `@Q3\x81R\xA1\0[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81`$R`D_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9\x81R\xF3[4a\x01iW` `\x03\x196\x01\x12a\x01iWs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x17\xC8a\x1E\x9CV[\x16_R`\x03` R```@_ `\xFF`\x01\x82T\x92\x01T`@Q\x92\x83Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16` \x84\x01R`@\x1C\x16\x15\x15`@\x82\x01R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `\xFF`\x02T`@\x1C\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01iW```\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x18X\x906\x90`\x04\x01a\x1E\xE2V[\x90`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iWa\x18y\x906\x90`\x04\x01a\x1E\xE2V[\x90\x91`D5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01iW` \x94a\x19[a\x18\xC3\x7F\x18\x03r\x95\x0F\x1Ag0\x10\xF4\xCB\xC5vV\xD3\x02U\x8A\xFD\xA3\xB61zP\x13\x80\x9E\x0B\xB1\"\xDD\x12\x946\x90`\x04\x01a\x1E\xE2V[a\x18\xCBa!=V[a\x19Ma\x18\xF2a\x18\xDC6\x87\x89a\x1F\x8BV[a\x18\xE76\x8B\x8Da\x1F\x8BV[a\x01\xE66\x86\x88a\x1F\x8BV[\x98\x89\x98\x89_R`\x01\x8CR`@_ `\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x82T\x16\x17\x90Ua\x19@`@Q\x98\x89\x98``\x8AR``\x8A\x01\x91a \x10V[\x91\x87\x83\x03\x8D\x89\x01Ra \x10V[\x91\x84\x83\x03`@\x86\x01Ra \x10V[\x03\x90\xA2`@Q\x90\x81R\xF3[4a\x01iW_`\x03\x196\x01\x12a\x01iWa\x19~a!=V[`\x02T`\xFF\x81`@\x1C\x16\x15a\x19\xDEW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x02U\x7F]\xB9\xEE\nI[\xF2\xE6\xFF\x9C\x91\xA7\x83L\x1B\xA4\xFD\xD2D\xA5\xE8\xAANS{\xD3\x8A\xEA\xE4\xB0s\xAA` `@Q3\x81R\xA1\0[\x7F\x8D\xFC +\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x1Aoa\x1E\xBFV[3s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x03a\x1A\x98Wa\x03G\x90`\x045a#BV[\x7Ff\x97\xB22\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x03G`\x045a\x1A\xDFa\x1E\xBFV[\x90a\x1A\xF8a\x03=\x82_R_` R`\x01`@_ \x01T\x90V[a\"pV[4a\x01iW` `\x03\x196\x01\x12a\x01iW` a\x01\xEC`\x045_R_` R`\x01`@_ \x01T\x90V[4a\x01iW_`\x03\x196\x01\x12a\x01iW` `@Q\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8\x81R\xF3[4a\x01iW`@`\x03\x196\x01\x12a\x01iWa\x1Bza\x1E\x9CV[`$5\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_R`\x03` R`@_ a\x03\xE8B\x02B\x81\x04a\x03\xE8\x14B\x15\x17\x15a\x10~W` \x92`\x02T`\xFF\x81`@\x1C\x16\x15\x93\x84a\x1CLW[\x84a\x1C4W[\x84a\x1C\x1BW[P\x83a\x1B\xF9W[PPP`@Q\x90\x15\x15\x81R\xF3[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x93\x94Pa\x1C\x11\x92\x91\x16a\"8V[\x16\x11\x82\x80\x80a\x1B\xECV[\x90\x93PT_R`\x01\x84R`\xFF`@_ T\x16\x92\x85a\x1B\xE5V[`\x01\x81\x01Tg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x84\x10\x94Pa\x1B\xDFV[`\x01\x81\x01T`@\x1C`\xFF\x16\x15\x94Pa\x1B\xD9V[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW6`#\x82\x01\x12\x15a\x01iW\x80`\x04\x015g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01iW`$\x82\x01\x91`$6\x91\x83`\x05\x1B\x01\x01\x11a\x01iW3_\x90\x81R\x7F\xD2T@\xBF\xB1\xBF\x0BI\xFD\xBC\x97W\xF0\xBB\xB2\x98y\xA4L\x99vuf\x0B\xCFY\xBE]\xE7\x05_s` R`@\x90 T`\xFF\x16\x15a\x1D\xAEW_[\x81\x81\x10a\x1C\xF6W\0[\x80s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x1D!a\x1D\x1C`\x01\x94\x86\x88a\x1F\xDFV[a\x1F\xEFV[\x16_R`\x03` R\x81`@_ \x01h\x01\0\0\0\0\0\0\0\0\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82T\x16\x17\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFFa\x1D\x83a\x1D\x1C\x83\x86\x88a\x1F\xDFV[\x16\x7F\x99\xA7\x05\xA3\xC2\xC33\x9D\0Q\xF5k6\xA6\x0F\xEF\x91\xE3\x01B\xC93S\0&\x17\x99\x9F'\xAE\xC4\xAF_\x80\xA2\x01a\x1C\xEDV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9`$R`D_\xFD[4a\x01iW` `\x03\x196\x01\x12a\x01iW`\x045\x90\x7F\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x82\x16\x80\x92\x03a\x01iW\x81\x7Fye\xDB\x0B\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0` \x93\x14\x90\x81\x15a\x1ErW[P\x15\x15\x81R\xF3[\x7F\x01\xFF\xC9\xA7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x91P\x14\x83a\x1EkV[`\x045\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWV[`$5\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01iWV[\x91\x81`\x1F\x84\x01\x12\x15a\x01iW\x825\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x01iW` \x83\x81\x86\x01\x95\x01\x01\x11a\x01iWV[\x90`\x1F\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x91\x01\x16\x81\x01\x90\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@RV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x12\xDEW`\x1F\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x16` \x01\x90V[\x92\x91\x92a\x1F\x97\x82a\x1FQV[\x91a\x1F\xA5`@Q\x93\x84a\x1F\x10V[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01iW\x82\x81` \x93\x84_\x96\x017\x01\x01RV[\x90\x80`\x1F\x83\x01\x12\x15a\x01iW\x81` a\x1F\xDC\x935\x91\x01a\x1F\x8BV[\x90V[\x91\x90\x81\x10\x15a\t\xA1W`\x05\x1B\x01\x90V[5s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x03a\x01iW\x90V[`\x1F\x82` \x94\x93\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x93\x81\x86R\x86\x86\x017_\x85\x82\x86\x01\x01R\x01\x16\x01\x01\x90V[\x91`0\x83Q\x14\x80\x15\x90a!1W[\x80\x15a!%W[a \xFDW` \x91\x82a \xF7\x92`@\x80Q\x95\x86\x94\x81\x80\x87\x01\x99\x7F\x93\x88\xD9Jw<\xA0\x17\xA6j\xADv\xDA\xE2\xDD;\xF7u\xF4M+u\xEF\x0B\xDDw\0{z\x1B\ne\x8BR\x80Q\x91\x82\x91\x01\x85\x89\x01^\x86\x01\x90\x83\x82\x01_\x81R\x81Q\x93\x84\x92\x01\x90^\x01\x01\x90_\x82R\x80Q\x92\x83\x91\x01\x82^\x01_\x81R\x03\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x81\x01\x83R\x82a\x1F\x10V[Q\x90 \x90V[\x7F7\xB4\x01\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x04_\xFD[P`0\x81Q\x14\x15a cV[P`0\x82Q\x14\x15a \\V[3_\x90\x81R\x7F\x9F\x02\xF9\xFF\x10\xB6sW\x9CT\x9D\xE5U\x9Ar(\xFB\x8B\xA7\xC3\xD8\x01\xE6\xCEa\x92\xF2\xDC\xA4_\x9FM` R`@\x90 T`\xFF\x16\x15a!uWV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8`$R`D_\xFD[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x16_R` R`\xFF`@_ T\x16\x15a!\xFCWPV[\x7F\xE2Q}?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R3`\x04R`$R`D_\xFD[\x91\x90\x82\x01\x80\x92\x11a\x10~WV[a\x1F\xDC\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80a\"R\x93\x16\x91\x16a\"+V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x82\x10\x91\x18\x02g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x18a%bV[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`\xFF`@_ T\x16\x15_\x14a#<W\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`@_ `\x01\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x82T\x16\x17\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x92\x16\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r_\x80\xA4`\x01\x90V[PP_\x90V[\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`\xFF`@_ T\x16_\x14a#<W\x80_R_` R`@_ s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16_R` R`@_ \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x81T\x16\x90Us\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF3\x92\x16\x90\x7F\xF69\x1F\\2\xD9\xC6\x9D*G\xEAg\x0BD)t\xB595\xD1\xED\xC7\xFDd\xEB!\xE0G\xA89\x17\x1B_\x80\xA4`\x01\x90V[\x81`\x1F\x82\x01\x12\x15a\x01iW\x80Q\x90a$!\x82a\x1FQV[\x92a$/`@Q\x94\x85a\x1F\x10V[\x82\x84R` \x83\x83\x01\x01\x11a\x01iW\x81_\x92` \x80\x93\x01\x83\x86\x01^\x83\x01\x01R\x90V[\x90\x80`\x1F\x83\x01\x12\x15a\x01iW\x81Q\x91g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11a\x12\xDEW\x82`\x05\x1B\x90`@Q\x93a$\x84` \x84\x01\x86a\x1F\x10V[\x84R` \x80\x85\x01\x92\x82\x01\x01\x92\x83\x11a\x01iW` \x01\x90[\x82\x82\x10a$\xA8WPPP\x90V[\x81Q\x81R` \x91\x82\x01\x91\x01a$\x9BV[\x90\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F` \x80\x94\x80Q\x91\x82\x91\x82\x87R\x01\x86\x86\x01^_\x85\x82\x86\x01\x01R\x01\x16\x01\x01\x90V[`@Q\x90`\xC0\x82\x01\x82\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x12\xDEW`@R_`\xA0\x83\x82\x81R``` \x82\x01R```@\x82\x01R``\x80\x82\x01R\x82`\x80\x82\x01R\x01RV[\x90\x82\x10\x15a\t\xA1W\x01\x90V[\x90\x93\x92\x93\x84\x83\x11a\x01iW\x84\x11a\x01iW\x81\x01\x92\x03\x90V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a%~Wg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90V[\x7Fm\xFC\xC6P\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`@`\x04R`$R`D_\xFD[\x90_\x19\x82\x01\x91\x82\x11a\x10~WV[\x91\x90\x82\x03\x91\x82\x11a\x10~WV[\x91\x80\x93\x91a%\xD6\x93a&'V[\x93\x90\x91\x93\x91a%\xE6\x81\x94\x86a%\xBCV[\x90`\x18\x81\x10\x15a%\xFEWP`\xFF`\x01[\x16\x03a\x133WV[a\x01\0\x11\x15a&\x10W`\xFF`\x02a%\xF6V[`\xFF`\x03a%\xF6V[_\x19\x81\x14a\x10~W`\x01\x01\x90V[\x91\x83\x94\x93\x91a&5\x93a&\xCFV[\x90\x81\x93\x92\x93\x94`\x02\x82\x95\x03a&qW\x82a&N\x91a%\xBCV[\x81\x11a&]Wa\x1F\xDC\x91a\"+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1E`\x04R`$_\xFD[\x91\x83\x94\x93\x91a&\x93\x93a&\xCFV[\x90\x81\x93\x92\x93\x94`\x03\x82\x95\x03a&\xACW\x82a&N\x91a%\xBCV[cO\xFCI?`\xE0\x1B_R`\x1F`\x04R`$_\xFD[`\xFF\x81\x11a\x10~W`\x01\x90\x1B\x90V[\x92\x90\x93\x91\x81\x81\x10\x15a'\xF8Wa&\xE6\x81\x86\x86a%>V[5\x94`\x1F\x86`\xFD\x1C\x96`\xF8\x1C\x16`\x01\x83\x01\x80\x93\x11a\x10~W\x82`\x18\x82\x10a'\xEEWP`\x1F\x81\x14\x80a'\xDAW[a'\xCFW`\x1B\x81\x11a'\xBBW\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE8\x81\x01\x90\x81\x11a\x10~W\x82a'Ua'[\x92a&\xC0V[\x94a%\xBCV[\x83\x11a'\xA7W\x93_\x94_\x91[\x84\x83\x10a'{WPPP\x90a\x1F\xDC\x91a\"+V[\x90\x91\x95`\x01\x90a'\x95a'\x8E\x89\x87a\"+V[\x85\x85a%>V[5`\xF8\x1C\x90`\x08\x1B\x17\x96\x01\x91\x90a'gV[cO\xFCI?`\xE0\x1B_R`\x1D`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1C`\x04R`$_\xFD[PP\x92PP_\x19\x91\x90V[P`\x04\x87\x14\x80a'\x12WP`\x05\x87\x14a'\x12V[\x90\x95P\x93\x92PPPV[cO\xFCI?`\xE0\x1B_R`\x1B`\x04R`$_\xFD[\x93\x90\x92\x91\x95\x94_\x19\x82\x03a(cWPP\x84\x10\x15a(OW\x83a(0\x91`\xFF\x93a%>V[5`\xF8\x1C\x14a(?W`\x01\x91\x90V[`\x01\x82\x01\x80\x92\x11a\x10~W_\x91\x90V[cO\xFCI?`\xE0\x1B_R`!`\x04R`$_\xFD[\x10\x94\x93\x92PPPV[\x92\x91\x82a(}\x91\x95\x92\x95\x86\x86a&\xCFV[\x94\x90\x94\x95`\x02\x83\x14\x80\x15a)\xACW[\x15a(\x9FWPPPP\x82a&N\x91a%\xBCV[\x90\x92\x94`\x04\x83\x95\x93\x98\x97\x98\x14\x80\x15a)\xA2W[\x80\x15a)\x98W[a(\xC6W[PPPPPPV[\x85\x97\x93\x95\x96\x91\x92\x94\x96\x15a)\x84W`\x05\x96a(\xFE\x91`\x06\x82\x03a)xWP`\x01\x92\x93\x94\x95\x97\x91\x90[\x83\x89_\x94\x85\x93\x14\x98[\x88\x8Ba(\x0CV[\x90\x81\x90\x15a)cWP\x94\x80\x94\x93\x92\x91a)$\x89\x97\x88a)\x1C\x8Da%\xAEV[\x91\x88\x8Ca(lV[\x91a)FW[\x91a)7a(\xFE\x93a&\x19V[\x92\x91\x90\x80\x94\x95\x96\x97\x84\x92a(\xF7V[\x90a)]\x90\x87a)U\x8Ca%\xAEV[\x91\x87\x8Ba(lV[\x90a)*V[\x98PPPP\x93PPPP_\x80\x80\x80\x80\x80a(\xBEV[\x92\x93\x94\x95\x97\x91\x90a(\xEEV[cO\xFCI?`\xE0\x1B_R`\"`\x04R`$_\xFD[P`\x06\x85\x14a(\xB9V[P`\x05\x85\x14a(\xB2V[P`\x03\x83\x14a(\x8CV[\x92\x91\x90\x82\x82\x10\x80a*\x1CW[a*\x05Wa)\xCF\x93a&'V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a)\xF9W[Pa)\xE5WV[cO\xFCI?`\xE0\x1B_R`\x17`\x04R`$_\xFD[a\x02\0\x91P\x11_a)\xDEV[P\x80\x92P`\x01\x91P\x01\x80\x91\x11a\x10~W_\x91_\x91\x90V[P`\xF6a**\x83\x83\x87a%>V[5`\xF8\x1C\x14a)\xC2V[\x92\x91\x90\x82\x82\x10\x80a*nW[a*\x05Wa*M\x93a&'V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a*bWPa)\xE5WV[a\x04\0\x91P\x11_a)\xDEV[P`\xF6a*|\x83\x83\x87a%>V[5`\xF8\x1C\x14a*@V",
    );
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `AccessControlBadConfirmation()` and selector `0x6697b232`.
    ```solidity
    error AccessControlBadConfirmation();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct AccessControlBadConfirmation;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<AccessControlBadConfirmation> for UnderlyingRustTuple<'_> {
            fn from(value: AccessControlBadConfirmation) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for AccessControlBadConfirmation {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for AccessControlBadConfirmation {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "AccessControlBadConfirmation()";
            const SELECTOR: [u8; 4] = [102u8, 151u8, 178u8, 50u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `AccessControlUnauthorizedAccount(address,bytes32)` and selector `0xe2517d3f`.
    ```solidity
    error AccessControlUnauthorizedAccount(address account, bytes32 neededRole);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct AccessControlUnauthorizedAccount {
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub neededRole: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Address,
            alloy::sol_types::sol_data::FixedBytes<32>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::Address,
            alloy::sol_types::private::FixedBytes<32>,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<AccessControlUnauthorizedAccount> for UnderlyingRustTuple<'_> {
            fn from(value: AccessControlUnauthorizedAccount) -> Self {
                (value.account, value.neededRole)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for AccessControlUnauthorizedAccount {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    account: tuple.0,
                    neededRole: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for AccessControlUnauthorizedAccount {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "AccessControlUnauthorizedAccount(address,bytes32)";
            const SELECTOR: [u8; 4] = [226u8, 81u8, 125u8, 63u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.neededRole),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `AlreadyRegistered(address)` and selector `0x45ed80e9`.
    ```solidity
    error AlreadyRegistered(address signer);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct AlreadyRegistered {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<AlreadyRegistered> for UnderlyingRustTuple<'_> {
            fn from(value: AlreadyRegistered) -> Self {
                (value.signer,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for AlreadyRegistered {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { signer: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for AlreadyRegistered {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "AlreadyRegistered(address)";
            const SELECTOR: [u8; 4] = [69u8, 237u8, 128u8, 233u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.signer,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `BindingMismatch()` and selector `0x438c4873`.
    ```solidity
    error BindingMismatch();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct BindingMismatch;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<BindingMismatch> for UnderlyingRustTuple<'_> {
            fn from(value: BindingMismatch) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for BindingMismatch {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for BindingMismatch {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "BindingMismatch()";
            const SELECTOR: [u8; 4] = [67u8, 140u8, 72u8, 115u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `EnforcedPause()` and selector `0xd93c0665`.
    ```solidity
    error EnforcedPause();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct EnforcedPause;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<EnforcedPause> for UnderlyingRustTuple<'_> {
            fn from(value: EnforcedPause) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for EnforcedPause {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for EnforcedPause {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "EnforcedPause()";
            const SELECTOR: [u8; 4] = [217u8, 60u8, 6u8, 101u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ExpectedPause()` and selector `0x8dfc202b`.
    ```solidity
    error ExpectedPause();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ExpectedPause;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ExpectedPause> for UnderlyingRustTuple<'_> {
            fn from(value: ExpectedPause) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ExpectedPause {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ExpectedPause {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ExpectedPause()";
            const SELECTOR: [u8; 4] = [141u8, 252u8, 32u8, 43u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `Expired(uint64,uint256)` and selector `0x91cc37bc`.
    ```solidity
    error Expired(uint64 expiresAtMs, uint256 nowMs);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Expired {
        #[allow(missing_docs)]
        pub expiresAtMs: u64,
        #[allow(missing_docs)]
        pub nowMs: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<64>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (u64, alloy::sol_types::private::primitives::aliases::U256);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<Expired> for UnderlyingRustTuple<'_> {
            fn from(value: Expired) -> Self {
                (value.expiresAtMs, value.nowMs)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for Expired {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    expiresAtMs: tuple.0,
                    nowMs: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for Expired {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "Expired(uint64,uint256)";
            const SELECTOR: [u8; 4] = [145u8, 204u8, 55u8, 188u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.expiresAtMs,
                    ),
                    <alloy::sol_types::sol_data::Uint<256> as alloy_sol_types::SolType>::tokenize(
                        &self.nowMs,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidMaxAge()` and selector `0x8974d2a4`.
    ```solidity
    error InvalidMaxAge();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidMaxAge;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidMaxAge> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidMaxAge) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidMaxAge {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidMaxAge {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidMaxAge()";
            const SELECTOR: [u8; 4] = [137u8, 116u8, 210u8, 164u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidPcr()` and selector `0x37b40106`.
    ```solidity
    error InvalidPcr();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidPcr;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidPcr> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidPcr) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidPcr {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidPcr {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidPcr()";
            const SELECTOR: [u8; 4] = [55u8, 180u8, 1u8, 6u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `IssuedInFuture(uint64,uint256)` and selector `0xa744348c`.
    ```solidity
    error IssuedInFuture(uint64 issuedAtMs, uint256 nowMs);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IssuedInFuture {
        #[allow(missing_docs)]
        pub issuedAtMs: u64,
        #[allow(missing_docs)]
        pub nowMs: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<64>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (u64, alloy::sol_types::private::primitives::aliases::U256);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<IssuedInFuture> for UnderlyingRustTuple<'_> {
            fn from(value: IssuedInFuture) -> Self {
                (value.issuedAtMs, value.nowMs)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for IssuedInFuture {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    issuedAtMs: tuple.0,
                    nowMs: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for IssuedInFuture {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "IssuedInFuture(uint64,uint256)";
            const SELECTOR: [u8; 4] = [167u8, 68u8, 52u8, 140u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.issuedAtMs,
                    ),
                    <alloy::sol_types::sol_data::Uint<256> as alloy_sol_types::SolType>::tokenize(
                        &self.nowMs,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `KmsSealedKeyNotAccepted()` and selector `0xadb83a62`.
    ```solidity
    error KmsSealedKeyNotAccepted();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct KmsSealedKeyNotAccepted;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<KmsSealedKeyNotAccepted> for UnderlyingRustTuple<'_> {
            fn from(value: KmsSealedKeyNotAccepted) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for KmsSealedKeyNotAccepted {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for KmsSealedKeyNotAccepted {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "KmsSealedKeyNotAccepted()";
            const SELECTOR: [u8; 4] = [173u8, 184u8, 58u8, 98u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MalformedDocument(uint8)` and selector `0x4ffc493f`.
    ```solidity
    error MalformedDocument(NitroDocument.Reason reason);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MalformedDocument {
        #[allow(missing_docs)]
        pub reason: <NitroDocument::Reason as alloy::sol_types::SolType>::RustType,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (NitroDocument::Reason,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> =
            (<NitroDocument::Reason as alloy::sol_types::SolType>::RustType,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<MalformedDocument> for UnderlyingRustTuple<'_> {
            fn from(value: MalformedDocument) -> Self {
                (value.reason,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MalformedDocument {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { reason: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MalformedDocument {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MalformedDocument(uint8)";
            const SELECTOR: [u8; 4] = [79u8, 252u8, 73u8, 63u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (<NitroDocument::Reason as alloy_sol_types::SolType>::tokenize(&self.reason),)
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MeasurementNotAllowed(bytes32)` and selector `0x9bdbf576`.
    ```solidity
    error MeasurementNotAllowed(bytes32 measurement);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MeasurementNotAllowed {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<MeasurementNotAllowed> for UnderlyingRustTuple<'_> {
            fn from(value: MeasurementNotAllowed) -> Self {
                (value.measurement,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MeasurementNotAllowed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    measurement: tuple.0,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MeasurementNotAllowed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MeasurementNotAllowed(bytes32)";
            const SELECTOR: [u8; 4] = [155u8, 219u8, 245u8, 118u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.measurement),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `NoSigner()` and selector `0x45f4dbc2`.
    ```solidity
    error NoSigner();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct NoSigner;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<NoSigner> for UnderlyingRustTuple<'_> {
            fn from(value: NoSigner) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for NoSigner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for NoSigner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "NoSigner()";
            const SELECTOR: [u8; 4] = [69u8, 244u8, 219u8, 194u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `Revoked(address)` and selector `0xb6fa8b8b`.
    ```solidity
    error Revoked(address signer);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Revoked {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<Revoked> for UnderlyingRustTuple<'_> {
            fn from(value: Revoked) -> Self {
                (value.signer,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for Revoked {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { signer: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for Revoked {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "Revoked(address)";
            const SELECTOR: [u8; 4] = [182u8, 250u8, 139u8, 139u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.signer,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `SafeCastOverflowedUintDowncast(uint8,uint256)` and selector `0x6dfcc650`.
    ```solidity
    error SafeCastOverflowedUintDowncast(uint8 bits, uint256 value);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct SafeCastOverflowedUintDowncast {
        #[allow(missing_docs)]
        pub bits: u8,
        #[allow(missing_docs)]
        pub value: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<8>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (u8, alloy::sol_types::private::primitives::aliases::U256);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<SafeCastOverflowedUintDowncast> for UnderlyingRustTuple<'_> {
            fn from(value: SafeCastOverflowedUintDowncast) -> Self {
                (value.bits, value.value)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for SafeCastOverflowedUintDowncast {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    bits: tuple.0,
                    value: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for SafeCastOverflowedUintDowncast {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "SafeCastOverflowedUintDowncast(uint8,uint256)";
            const SELECTOR: [u8; 4] = [109u8, 252u8, 198u8, 80u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<8> as alloy_sol_types::SolType>::tokenize(
                        &self.bits,
                    ),
                    <alloy::sol_types::sol_data::Uint<256> as alloy_sol_types::SolType>::tokenize(
                        &self.value,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MaxAgeSet(uint64)` and selector `0x0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23`.
    ```solidity
    event MaxAgeSet(uint64 maxAgeMs);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MaxAgeSet {
        #[allow(missing_docs)]
        pub maxAgeMs: u64,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for MaxAgeSet {
            type DataTuple<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>,);
            const SIGNATURE: &'static str = "MaxAgeSet(uint64)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    13u8, 179u8, 55u8, 75u8, 239u8, 24u8, 146u8, 187u8, 200u8, 37u8, 5u8, 54u8,
                    154u8, 51u8, 136u8, 52u8, 64u8, 127u8, 163u8, 167u8, 104u8, 147u8, 224u8,
                    155u8, 146u8, 69u8, 79u8, 206u8, 122u8, 251u8, 47u8, 35u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self { maxAgeMs: data.0 }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.maxAgeMs,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(),)
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MaxAgeSet {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MaxAgeSet> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MaxAgeSet) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MeasurementAllowed(bytes32,bytes,bytes,bytes)` and selector `0x180372950f1a673010f4cbc57656d302558afda3b6317a5013809e0bb122dd12`.
    ```solidity
    event MeasurementAllowed(bytes32 indexed measurement, bytes pcr0, bytes pcr1, bytes pcr2);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MeasurementAllowed {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub pcr0: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr1: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr2: alloy::sol_types::private::Bytes,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for MeasurementAllowed {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            const SIGNATURE: &'static str = "MeasurementAllowed(bytes32,bytes,bytes,bytes)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    24u8, 3u8, 114u8, 149u8, 15u8, 26u8, 103u8, 48u8, 16u8, 244u8, 203u8, 197u8,
                    118u8, 86u8, 211u8, 2u8, 85u8, 138u8, 253u8, 163u8, 182u8, 49u8, 122u8, 80u8,
                    19u8, 128u8, 158u8, 11u8, 177u8, 34u8, 221u8, 18u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    measurement: topics.1,
                    pcr0: data.0,
                    pcr1: data.1,
                    pcr2: data.2,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr0,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr1,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr2,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.measurement.clone())
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.measurement);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MeasurementAllowed {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MeasurementAllowed> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MeasurementAllowed) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MeasurementDisallowed(bytes32)` and selector `0x30a301c843b1e4b858e4782d5d816d9c11808c8851e37b731538c9984e5d3abd`.
    ```solidity
    event MeasurementDisallowed(bytes32 indexed measurement);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MeasurementDisallowed {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for MeasurementDisallowed {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            const SIGNATURE: &'static str = "MeasurementDisallowed(bytes32)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    48u8, 163u8, 1u8, 200u8, 67u8, 177u8, 228u8, 184u8, 88u8, 228u8, 120u8, 45u8,
                    93u8, 129u8, 109u8, 156u8, 17u8, 128u8, 140u8, 136u8, 81u8, 227u8, 123u8,
                    115u8, 21u8, 56u8, 201u8, 152u8, 78u8, 93u8, 58u8, 189u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    measurement: topics.1,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.measurement.clone())
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.measurement);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MeasurementDisallowed {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MeasurementDisallowed> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MeasurementDisallowed) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `Paused(address)` and selector `0x62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a258`.
    ```solidity
    event Paused(address account);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct Paused {
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for Paused {
            type DataTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>,);
            const SIGNATURE: &'static str = "Paused(address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    98u8, 231u8, 140u8, 234u8, 1u8, 190u8, 227u8, 32u8, 205u8, 78u8, 66u8, 2u8,
                    112u8, 181u8, 234u8, 116u8, 0u8, 13u8, 17u8, 176u8, 201u8, 247u8, 71u8, 84u8,
                    235u8, 219u8, 252u8, 84u8, 75u8, 5u8, 162u8, 88u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self { account: data.0 }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(),)
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for Paused {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&Paused> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &Paused) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `RoleAdminChanged(bytes32,bytes32,bytes32)` and selector `0xbd79b86ffe0ab8e8776151514217cd7cacd52c909f66475c3af44e129f0b00ff`.
    ```solidity
    event RoleAdminChanged(bytes32 indexed role, bytes32 indexed previousAdminRole, bytes32 indexed newAdminRole);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct RoleAdminChanged {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub previousAdminRole: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub newAdminRole: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for RoleAdminChanged {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            const SIGNATURE: &'static str = "RoleAdminChanged(bytes32,bytes32,bytes32)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    189u8, 121u8, 184u8, 111u8, 254u8, 10u8, 184u8, 232u8, 119u8, 97u8, 81u8, 81u8,
                    66u8, 23u8, 205u8, 124u8, 172u8, 213u8, 44u8, 144u8, 159u8, 102u8, 71u8, 92u8,
                    58u8, 244u8, 78u8, 18u8, 159u8, 11u8, 0u8, 255u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    role: topics.1,
                    previousAdminRole: topics.2,
                    newAdminRole: topics.3,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.role.clone(),
                    self.previousAdminRole.clone(),
                    self.newAdminRole.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.role);
                out[2usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.previousAdminRole);
                out[3usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.newAdminRole);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for RoleAdminChanged {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&RoleAdminChanged> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &RoleAdminChanged) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `RoleGranted(bytes32,address,address)` and selector `0x2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d`.
    ```solidity
    event RoleGranted(bytes32 indexed role, address indexed account, address indexed sender);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct RoleGranted {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub sender: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for RoleGranted {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "RoleGranted(bytes32,address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    47u8, 135u8, 136u8, 17u8, 126u8, 126u8, 255u8, 29u8, 130u8, 233u8, 38u8, 236u8,
                    121u8, 73u8, 1u8, 209u8, 124u8, 120u8, 2u8, 74u8, 80u8, 39u8, 9u8, 64u8, 48u8,
                    69u8, 64u8, 167u8, 51u8, 101u8, 111u8, 13u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    role: topics.1,
                    account: topics.2,
                    sender: topics.3,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.role.clone(),
                    self.account.clone(),
                    self.sender.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.role);
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.account,
                );
                out[3usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.sender,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for RoleGranted {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&RoleGranted> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &RoleGranted) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `RoleRevoked(bytes32,address,address)` and selector `0xf6391f5c32d9c69d2a47ea670b442974b53935d1edc7fd64eb21e047a839171b`.
    ```solidity
    event RoleRevoked(bytes32 indexed role, address indexed account, address indexed sender);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct RoleRevoked {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub sender: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for RoleRevoked {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "RoleRevoked(bytes32,address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    246u8, 57u8, 31u8, 92u8, 50u8, 217u8, 198u8, 157u8, 42u8, 71u8, 234u8, 103u8,
                    11u8, 68u8, 41u8, 116u8, 181u8, 57u8, 53u8, 209u8, 237u8, 199u8, 253u8, 100u8,
                    235u8, 33u8, 224u8, 71u8, 168u8, 57u8, 23u8, 27u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    role: topics.1,
                    account: topics.2,
                    sender: topics.3,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.role.clone(),
                    self.account.clone(),
                    self.sender.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.role);
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.account,
                );
                out[3usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.sender,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for RoleRevoked {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&RoleRevoked> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &RoleRevoked) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `SignerRegistered(address,bytes32,uint64,bytes)` and selector `0x6323f92c61a14077f3c42c97e7a22b5c1ad9a9febb1d7d0247e72d9b00c98222`.
    ```solidity
    event SignerRegistered(address indexed signer, bytes32 indexed measurement, uint64 issuedAtMs, bytes document);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct SignerRegistered {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub issuedAtMs: u64,
        #[allow(missing_docs)]
        pub document: alloy::sol_types::private::Bytes,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for SignerRegistered {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Bytes,
            );
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            const SIGNATURE: &'static str = "SignerRegistered(address,bytes32,uint64,bytes)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    99u8, 35u8, 249u8, 44u8, 97u8, 161u8, 64u8, 119u8, 243u8, 196u8, 44u8, 151u8,
                    231u8, 162u8, 43u8, 92u8, 26u8, 217u8, 169u8, 254u8, 187u8, 29u8, 125u8, 2u8,
                    71u8, 231u8, 45u8, 155u8, 0u8, 201u8, 130u8, 34u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    signer: topics.1,
                    measurement: topics.2,
                    issuedAtMs: data.0,
                    document: data.1,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.issuedAtMs,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.document,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.signer.clone(),
                    self.measurement.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.signer,
                );
                out[2usize] = <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.measurement);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for SignerRegistered {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&SignerRegistered> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &SignerRegistered) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `SignerRevoked(address)` and selector `0x99a705a3c2c3339d0051f56b36a60fef91e30142c93353002617999f27aec4af`.
    ```solidity
    event SignerRevoked(address indexed signer);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct SignerRevoked {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for SignerRevoked {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "SignerRevoked(address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    153u8, 167u8, 5u8, 163u8, 194u8, 195u8, 51u8, 157u8, 0u8, 81u8, 245u8, 107u8,
                    54u8, 166u8, 15u8, 239u8, 145u8, 227u8, 1u8, 66u8, 201u8, 51u8, 83u8, 0u8,
                    38u8, 23u8, 153u8, 159u8, 39u8, 174u8, 196u8, 175u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self { signer: topics.1 }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.signer.clone())
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                out[1usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.signer,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for SignerRevoked {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&SignerRevoked> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &SignerRevoked) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `Unpaused(address)` and selector `0x5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa`.
    ```solidity
    event Unpaused(address account);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct Unpaused {
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for Unpaused {
            type DataTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>,);
            const SIGNATURE: &'static str = "Unpaused(address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    93u8, 185u8, 238u8, 10u8, 73u8, 91u8, 242u8, 230u8, 255u8, 156u8, 145u8, 167u8,
                    131u8, 76u8, 27u8, 164u8, 253u8, 210u8, 68u8, 165u8, 232u8, 170u8, 78u8, 83u8,
                    123u8, 211u8, 138u8, 234u8, 228u8, 176u8, 115u8, 170u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self { account: data.0 }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(alloy_sol_types::Error::invalid_event_signature_hash(
                        Self::SIGNATURE,
                        topics.0,
                        Self::SIGNATURE_HASH,
                    ));
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(),)
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(Self::SIGNATURE_HASH);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for Unpaused {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&Unpaused> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &Unpaused) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    /**Constructor`.
    ```solidity
    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_, address validator);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct constructorCall {
        #[allow(missing_docs)]
        pub admin: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub maxAgeMs_: u64,
        #[allow(missing_docs)]
        pub acceptsKmsSealedKeys_: bool,
        #[allow(missing_docs)]
        pub validator: alloy::sol_types::private::Address,
    }
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                u64,
                bool,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<constructorCall> for UnderlyingRustTuple<'_> {
                fn from(value: constructorCall) -> Self {
                    (
                        value.admin,
                        value.maxAgeMs_,
                        value.acceptsKmsSealedKeys_,
                        value.validator,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for constructorCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        admin: tuple.0,
                        maxAgeMs_: tuple.1,
                        acceptsKmsSealedKeys_: tuple.2,
                        validator: tuple.3,
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolConstructor for constructorCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.admin,
                    ),
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.maxAgeMs_,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.acceptsKmsSealedKeys_,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.validator,
                    ),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `ACCEPTS_KMS_SEALED_KEYS()` and selector `0xe87fbc31`.
    ```solidity
    function ACCEPTS_KMS_SEALED_KEYS() external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ACCEPTS_KMS_SEALED_KEYSCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ACCEPTS_KMS_SEALED_KEYS()`](ACCEPTS_KMS_SEALED_KEYSCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ACCEPTS_KMS_SEALED_KEYSReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<ACCEPTS_KMS_SEALED_KEYSCall> for UnderlyingRustTuple<'_> {
                fn from(value: ACCEPTS_KMS_SEALED_KEYSCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ACCEPTS_KMS_SEALED_KEYSCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<ACCEPTS_KMS_SEALED_KEYSReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ACCEPTS_KMS_SEALED_KEYSReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ACCEPTS_KMS_SEALED_KEYSReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ACCEPTS_KMS_SEALED_KEYSCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ACCEPTS_KMS_SEALED_KEYS()";
            const SELECTOR: [u8; 4] = [232u8, 127u8, 188u8, 49u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: ACCEPTS_KMS_SEALED_KEYSReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: ACCEPTS_KMS_SEALED_KEYSReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `CERT_MANAGER()` and selector `0xa1bce388`.
    ```solidity
    function CERT_MANAGER() external view returns (address);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CERT_MANAGERCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`CERT_MANAGER()`](CERT_MANAGERCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CERT_MANAGERReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<CERT_MANAGERCall> for UnderlyingRustTuple<'_> {
                fn from(value: CERT_MANAGERCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for CERT_MANAGERCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<CERT_MANAGERReturn> for UnderlyingRustTuple<'_> {
                fn from(value: CERT_MANAGERReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for CERT_MANAGERReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for CERT_MANAGERCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CERT_MANAGER()";
            const SELECTOR: [u8; 4] = [161u8, 188u8, 227u8, 136u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: CERT_MANAGERReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: CERT_MANAGERReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `DEFAULT_ADMIN_ROLE()` and selector `0xa217fddf`.
    ```solidity
    function DEFAULT_ADMIN_ROLE() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DEFAULT_ADMIN_ROLECall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`DEFAULT_ADMIN_ROLE()`](DEFAULT_ADMIN_ROLECall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DEFAULT_ADMIN_ROLEReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<DEFAULT_ADMIN_ROLECall> for UnderlyingRustTuple<'_> {
                fn from(value: DEFAULT_ADMIN_ROLECall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for DEFAULT_ADMIN_ROLECall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<DEFAULT_ADMIN_ROLEReturn> for UnderlyingRustTuple<'_> {
                fn from(value: DEFAULT_ADMIN_ROLEReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for DEFAULT_ADMIN_ROLEReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for DEFAULT_ADMIN_ROLECall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DEFAULT_ADMIN_ROLE()";
            const SELECTOR: [u8; 4] = [162u8, 23u8, 253u8, 223u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: DEFAULT_ADMIN_ROLEReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: DEFAULT_ADMIN_ROLEReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `PAUSER_ROLE()` and selector `0xe63ab1e9`.
    ```solidity
    function PAUSER_ROLE() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct PAUSER_ROLECall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`PAUSER_ROLE()`](PAUSER_ROLECall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct PAUSER_ROLEReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<PAUSER_ROLECall> for UnderlyingRustTuple<'_> {
                fn from(value: PAUSER_ROLECall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for PAUSER_ROLECall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<PAUSER_ROLEReturn> for UnderlyingRustTuple<'_> {
                fn from(value: PAUSER_ROLEReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for PAUSER_ROLEReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for PAUSER_ROLECall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "PAUSER_ROLE()";
            const SELECTOR: [u8; 4] = [230u8, 58u8, 177u8, 233u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: PAUSER_ROLEReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: PAUSER_ROLEReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `POLICY_ROLE()` and selector `0x22985246`.
    ```solidity
    function POLICY_ROLE() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct POLICY_ROLECall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`POLICY_ROLE()`](POLICY_ROLECall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct POLICY_ROLEReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<POLICY_ROLECall> for UnderlyingRustTuple<'_> {
                fn from(value: POLICY_ROLECall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for POLICY_ROLECall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<POLICY_ROLEReturn> for UnderlyingRustTuple<'_> {
                fn from(value: POLICY_ROLEReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for POLICY_ROLEReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for POLICY_ROLECall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "POLICY_ROLE()";
            const SELECTOR: [u8; 4] = [34u8, 152u8, 82u8, 70u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: POLICY_ROLEReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: POLICY_ROLEReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `REVOKER_ROLE()` and selector `0x7c4acabf`.
    ```solidity
    function REVOKER_ROLE() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct REVOKER_ROLECall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`REVOKER_ROLE()`](REVOKER_ROLECall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct REVOKER_ROLEReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<REVOKER_ROLECall> for UnderlyingRustTuple<'_> {
                fn from(value: REVOKER_ROLECall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for REVOKER_ROLECall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<REVOKER_ROLEReturn> for UnderlyingRustTuple<'_> {
                fn from(value: REVOKER_ROLEReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for REVOKER_ROLEReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for REVOKER_ROLECall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "REVOKER_ROLE()";
            const SELECTOR: [u8; 4] = [124u8, 74u8, 202u8, 191u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: REVOKER_ROLEReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: REVOKER_ROLEReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `VALIDATOR()` and selector `0x393df8cb`.
    ```solidity
    function VALIDATOR() external view returns (address);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct VALIDATORCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`VALIDATOR()`](VALIDATORCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct VALIDATORReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<VALIDATORCall> for UnderlyingRustTuple<'_> {
                fn from(value: VALIDATORCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for VALIDATORCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<VALIDATORReturn> for UnderlyingRustTuple<'_> {
                fn from(value: VALIDATORReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for VALIDATORReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for VALIDATORCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "VALIDATOR()";
            const SELECTOR: [u8; 4] = [57u8, 61u8, 248u8, 203u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: VALIDATORReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: VALIDATORReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `allowMeasurement(bytes,bytes,bytes)` and selector `0x4f6c187d`.
    ```solidity
    function allowMeasurement(bytes memory pcr0, bytes memory pcr1, bytes memory pcr2) external returns (bytes32 measurement);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct allowMeasurementCall {
        #[allow(missing_docs)]
        pub pcr0: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr1: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr2: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`allowMeasurement(bytes,bytes,bytes)`](allowMeasurementCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct allowMeasurementReturn {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::Bytes,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<allowMeasurementCall> for UnderlyingRustTuple<'_> {
                fn from(value: allowMeasurementCall) -> Self {
                    (value.pcr0, value.pcr1, value.pcr2)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for allowMeasurementCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        pcr0: tuple.0,
                        pcr1: tuple.1,
                        pcr2: tuple.2,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<allowMeasurementReturn> for UnderlyingRustTuple<'_> {
                fn from(value: allowMeasurementReturn) -> Self {
                    (value.measurement,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for allowMeasurementReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        measurement: tuple.0,
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for allowMeasurementCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "allowMeasurement(bytes,bytes,bytes)";
            const SELECTOR: [u8; 4] = [79u8, 108u8, 24u8, 125u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr0,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr1,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr2,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: allowMeasurementReturn = r.into();
                        r.measurement
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: allowMeasurementReturn = r.into();
                        r.measurement
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `disallowMeasurement(bytes32)` and selector `0xe2ab4180`.
    ```solidity
    function disallowMeasurement(bytes32 measurement) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct disallowMeasurementCall {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
    }
    ///Container type for the return parameters of the [`disallowMeasurement(bytes32)`](disallowMeasurementCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct disallowMeasurementReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<disallowMeasurementCall> for UnderlyingRustTuple<'_> {
                fn from(value: disallowMeasurementCall) -> Self {
                    (value.measurement,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for disallowMeasurementCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        measurement: tuple.0,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<disallowMeasurementReturn> for UnderlyingRustTuple<'_> {
                fn from(value: disallowMeasurementReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for disallowMeasurementReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl disallowMeasurementReturn {
            fn _tokenize(
                &self,
            ) -> <disallowMeasurementCall as alloy_sol_types::SolCall>::ReturnToken<'_>
            {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for disallowMeasurementCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = disallowMeasurementReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "disallowMeasurement(bytes32)";
            const SELECTOR: [u8; 4] = [226u8, 171u8, 65u8, 128u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.measurement),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                disallowMeasurementReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getRoleAdmin(bytes32)` and selector `0x248a9ca3`.
    ```solidity
    function getRoleAdmin(bytes32 role) external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getRoleAdminCall {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getRoleAdmin(bytes32)`](getRoleAdminCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getRoleAdminReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getRoleAdminCall> for UnderlyingRustTuple<'_> {
                fn from(value: getRoleAdminCall) -> Self {
                    (value.role,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getRoleAdminCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { role: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getRoleAdminReturn> for UnderlyingRustTuple<'_> {
                fn from(value: getRoleAdminReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getRoleAdminReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getRoleAdminCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getRoleAdmin(bytes32)";
            const SELECTOR: [u8; 4] = [36u8, 138u8, 156u8, 163u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.role),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: getRoleAdminReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getRoleAdminReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `grantRole(bytes32,address)` and selector `0x2f2ff15d`.
    ```solidity
    function grantRole(bytes32 role, address account) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct grantRoleCall {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`grantRole(bytes32,address)`](grantRoleCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct grantRoleReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::FixedBytes<32>,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<grantRoleCall> for UnderlyingRustTuple<'_> {
                fn from(value: grantRoleCall) -> Self {
                    (value.role, value.account)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for grantRoleCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        role: tuple.0,
                        account: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<grantRoleReturn> for UnderlyingRustTuple<'_> {
                fn from(value: grantRoleReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for grantRoleReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl grantRoleReturn {
            fn _tokenize(&self) -> <grantRoleCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for grantRoleCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = grantRoleReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "grantRole(bytes32,address)";
            const SELECTOR: [u8; 4] = [47u8, 47u8, 241u8, 93u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.role),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                grantRoleReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `hasRole(bytes32,address)` and selector `0x91d14854`.
    ```solidity
    function hasRole(bytes32 role, address account) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct hasRoleCall {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`hasRole(bytes32,address)`](hasRoleCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct hasRoleReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::FixedBytes<32>,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<hasRoleCall> for UnderlyingRustTuple<'_> {
                fn from(value: hasRoleCall) -> Self {
                    (value.role, value.account)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for hasRoleCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        role: tuple.0,
                        account: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<hasRoleReturn> for UnderlyingRustTuple<'_> {
                fn from(value: hasRoleReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for hasRoleReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for hasRoleCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "hasRole(bytes32,address)";
            const SELECTOR: [u8; 4] = [145u8, 209u8, 72u8, 84u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.role),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: hasRoleReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: hasRoleReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `isActive(address,uint64)` and selector `0x1ed4237e`.
    ```solidity
    function isActive(address signer, uint64 peersOldestMs) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isActiveCall {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub peersOldestMs: u64,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`isActive(address,uint64)`](isActiveCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isActiveReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<64>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address, u64);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isActiveCall> for UnderlyingRustTuple<'_> {
                fn from(value: isActiveCall) -> Self {
                    (value.signer, value.peersOldestMs)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isActiveCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        signer: tuple.0,
                        peersOldestMs: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isActiveReturn> for UnderlyingRustTuple<'_> {
                fn from(value: isActiveReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isActiveReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for isActiveCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<64>,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "isActive(address,uint64)";
            const SELECTOR: [u8; 4] = [30u8, 212u8, 35u8, 126u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.signer,
                    ),
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.peersOldestMs,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: isActiveReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: isActiveReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `isMeasurementAllowed(bytes32)` and selector `0xfb1bcd88`.
    ```solidity
    function isMeasurementAllowed(bytes32 measurement) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isMeasurementAllowedCall {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`isMeasurementAllowed(bytes32)`](isMeasurementAllowedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isMeasurementAllowedReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isMeasurementAllowedCall> for UnderlyingRustTuple<'_> {
                fn from(value: isMeasurementAllowedCall) -> Self {
                    (value.measurement,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isMeasurementAllowedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        measurement: tuple.0,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isMeasurementAllowedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: isMeasurementAllowedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isMeasurementAllowedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for isMeasurementAllowedCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "isMeasurementAllowed(bytes32)";
            const SELECTOR: [u8; 4] = [251u8, 27u8, 205u8, 136u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.measurement),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: isMeasurementAllowedReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: isMeasurementAllowedReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `maxAgeMs()` and selector `0xd8e48689`.
    ```solidity
    function maxAgeMs() external view returns (uint64);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct maxAgeMsCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`maxAgeMs()`](maxAgeMsCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct maxAgeMsReturn {
        #[allow(missing_docs)]
        pub _0: u64,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<maxAgeMsCall> for UnderlyingRustTuple<'_> {
                fn from(value: maxAgeMsCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for maxAgeMsCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (u64,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<maxAgeMsReturn> for UnderlyingRustTuple<'_> {
                fn from(value: maxAgeMsReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for maxAgeMsReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for maxAgeMsCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = u64;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "maxAgeMs()";
            const SELECTOR: [u8; 4] = [216u8, 228u8, 134u8, 137u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: maxAgeMsReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: maxAgeMsReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `nitroMeasurement(bytes,bytes,bytes)` and selector `0xfac263f3`.
    ```solidity
    function nitroMeasurement(bytes memory pcr0, bytes memory pcr1, bytes memory pcr2) external pure returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct nitroMeasurementCall {
        #[allow(missing_docs)]
        pub pcr0: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr1: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub pcr2: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`nitroMeasurement(bytes,bytes,bytes)`](nitroMeasurementCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct nitroMeasurementReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::Bytes,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<nitroMeasurementCall> for UnderlyingRustTuple<'_> {
                fn from(value: nitroMeasurementCall) -> Self {
                    (value.pcr0, value.pcr1, value.pcr2)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for nitroMeasurementCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        pcr0: tuple.0,
                        pcr1: tuple.1,
                        pcr2: tuple.2,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<nitroMeasurementReturn> for UnderlyingRustTuple<'_> {
                fn from(value: nitroMeasurementReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for nitroMeasurementReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for nitroMeasurementCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "nitroMeasurement(bytes,bytes,bytes)";
            const SELECTOR: [u8; 4] = [250u8, 194u8, 99u8, 243u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr0,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr1,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pcr2,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: nitroMeasurementReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: nitroMeasurementReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `pause()` and selector `0x8456cb59`.
    ```solidity
    function pause() external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct pauseCall;
    ///Container type for the return parameters of the [`pause()`](pauseCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct pauseReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<pauseCall> for UnderlyingRustTuple<'_> {
                fn from(value: pauseCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for pauseCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<pauseReturn> for UnderlyingRustTuple<'_> {
                fn from(value: pauseReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for pauseReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl pauseReturn {
            fn _tokenize(&self) -> <pauseCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for pauseCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = pauseReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "pause()";
            const SELECTOR: [u8; 4] = [132u8, 86u8, 203u8, 89u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                pauseReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `paused()` and selector `0x5c975abb`.
    ```solidity
    function paused() external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct pausedCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`paused()`](pausedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct pausedReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<pausedCall> for UnderlyingRustTuple<'_> {
                fn from(value: pausedCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for pausedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<pausedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: pausedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for pausedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for pausedCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "paused()";
            const SELECTOR: [u8; 4] = [92u8, 151u8, 90u8, 187u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: pausedReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: pausedReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `register(bytes,bytes)` and selector `0xa3747fef`.
    ```solidity
    function register(bytes memory document, bytes memory proof) external returns (address signer);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct registerCall {
        #[allow(missing_docs)]
        pub document: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub proof: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`register(bytes,bytes)`](registerCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct registerReturn {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::Bytes,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<registerCall> for UnderlyingRustTuple<'_> {
                fn from(value: registerCall) -> Self {
                    (value.document, value.proof)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for registerCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        document: tuple.0,
                        proof: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<registerReturn> for UnderlyingRustTuple<'_> {
                fn from(value: registerReturn) -> Self {
                    (value.signer,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for registerReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { signer: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for registerCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "register(bytes,bytes)";
            const SELECTOR: [u8; 4] = [163u8, 116u8, 127u8, 239u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.document,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.proof,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: registerReturn = r.into();
                        r.signer
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: registerReturn = r.into();
                        r.signer
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `renounceRole(bytes32,address)` and selector `0x36568abe`.
    ```solidity
    function renounceRole(bytes32 role, address callerConfirmation) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct renounceRoleCall {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub callerConfirmation: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`renounceRole(bytes32,address)`](renounceRoleCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct renounceRoleReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::FixedBytes<32>,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<renounceRoleCall> for UnderlyingRustTuple<'_> {
                fn from(value: renounceRoleCall) -> Self {
                    (value.role, value.callerConfirmation)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for renounceRoleCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        role: tuple.0,
                        callerConfirmation: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<renounceRoleReturn> for UnderlyingRustTuple<'_> {
                fn from(value: renounceRoleReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for renounceRoleReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl renounceRoleReturn {
            fn _tokenize(&self) -> <renounceRoleCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for renounceRoleCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = renounceRoleReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "renounceRole(bytes32,address)";
            const SELECTOR: [u8; 4] = [54u8, 86u8, 138u8, 190u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.role),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.callerConfirmation,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                renounceRoleReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `revoke(address[])` and selector `0x05f203d9`.
    ```solidity
    function revoke(address[] memory signers_) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeCall {
        #[allow(missing_docs)]
        pub signers_: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
    }
    ///Container type for the return parameters of the [`revoke(address[])`](revokeCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> =
                (alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::Address>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> =
                (alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<revokeCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokeCall) -> Self {
                    (value.signers_,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { signers_: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<revokeReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokeReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl revokeReturn {
            fn _tokenize(&self) -> <revokeCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokeCall {
            type Parameters<'a> =
                (alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::Address>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = revokeReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revoke(address[])";
            const SELECTOR: [u8; 4] = [5u8, 242u8, 3u8, 217u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (<alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::Address,
                > as alloy_sol_types::SolType>::tokenize(
                    &self.signers_
                ),)
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                revokeReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `revokeRole(bytes32,address)` and selector `0xd547741f`.
    ```solidity
    function revokeRole(bytes32 role, address account) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeRoleCall {
        #[allow(missing_docs)]
        pub role: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub account: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`revokeRole(bytes32,address)`](revokeRoleCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeRoleReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::FixedBytes<32>,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<revokeRoleCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokeRoleCall) -> Self {
                    (value.role, value.account)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeRoleCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        role: tuple.0,
                        account: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<revokeRoleReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokeRoleReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeRoleReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl revokeRoleReturn {
            fn _tokenize(&self) -> <revokeRoleCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokeRoleCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = revokeRoleReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revokeRole(bytes32,address)";
            const SELECTOR: [u8; 4] = [213u8, 71u8, 116u8, 31u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.role),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.account,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                revokeRoleReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `setMaxAge(uint64)` and selector `0xbb630b02`.
    ```solidity
    function setMaxAge(uint64 maxAgeMs_) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct setMaxAgeCall {
        #[allow(missing_docs)]
        pub maxAgeMs_: u64,
    }
    ///Container type for the return parameters of the [`setMaxAge(uint64)`](setMaxAgeCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct setMaxAgeReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (u64,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<setMaxAgeCall> for UnderlyingRustTuple<'_> {
                fn from(value: setMaxAgeCall) -> Self {
                    (value.maxAgeMs_,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for setMaxAgeCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { maxAgeMs_: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<setMaxAgeReturn> for UnderlyingRustTuple<'_> {
                fn from(value: setMaxAgeReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for setMaxAgeReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl setMaxAgeReturn {
            fn _tokenize(&self) -> <setMaxAgeCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for setMaxAgeCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = setMaxAgeReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "setMaxAge(uint64)";
            const SELECTOR: [u8; 4] = [187u8, 99u8, 11u8, 2u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<64> as alloy_sol_types::SolType>::tokenize(
                        &self.maxAgeMs_,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                setMaxAgeReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `signers(address)` and selector `0x736c0d5b`.
    ```solidity
    function signers(address signer) external view returns (bytes32 measurement, uint64 expiresAtMs, bool revoked);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct signersCall {
        #[allow(missing_docs)]
        pub signer: alloy::sol_types::private::Address,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`signers(address)`](signersCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct signersReturn {
        #[allow(missing_docs)]
        pub measurement: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub expiresAtMs: u64,
        #[allow(missing_docs)]
        pub revoked: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<signersCall> for UnderlyingRustTuple<'_> {
                fn from(value: signersCall) -> Self {
                    (value.signer,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for signersCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { signer: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Bool,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>, u64, bool);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<signersReturn> for UnderlyingRustTuple<'_> {
                fn from(value: signersReturn) -> Self {
                    (value.measurement, value.expiresAtMs, value.revoked)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for signersReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        measurement: tuple.0,
                        expiresAtMs: tuple.1,
                        revoked: tuple.2,
                    }
                }
            }
        }
        impl signersReturn {
            fn _tokenize(&self) -> <signersCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.measurement),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.expiresAtMs),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.revoked,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for signersCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = signersReturn;
            type ReturnTuple<'a> = (
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Bool,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "signers(address)";
            const SELECTOR: [u8; 4] = [115u8, 108u8, 13u8, 91u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.signer,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                signersReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `supportsInterface(bytes4)` and selector `0x01ffc9a7`.
    ```solidity
    function supportsInterface(bytes4 interfaceId) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct supportsInterfaceCall {
        #[allow(missing_docs)]
        pub interfaceId: alloy::sol_types::private::FixedBytes<4>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`supportsInterface(bytes4)`](supportsInterfaceCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct supportsInterfaceReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<4>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<4>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<supportsInterfaceCall> for UnderlyingRustTuple<'_> {
                fn from(value: supportsInterfaceCall) -> Self {
                    (value.interfaceId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for supportsInterfaceCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        interfaceId: tuple.0,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<supportsInterfaceReturn> for UnderlyingRustTuple<'_> {
                fn from(value: supportsInterfaceReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for supportsInterfaceReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for supportsInterfaceCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<4>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "supportsInterface(bytes4)";
            const SELECTOR: [u8; 4] = [1u8, 255u8, 201u8, 167u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        4,
                    > as alloy_sol_types::SolType>::tokenize(&self.interfaceId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: supportsInterfaceReturn = r.into();
                        r._0
                    },
                )
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: supportsInterfaceReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `unpause()` and selector `0x3f4ba83a`.
    ```solidity
    function unpause() external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct unpauseCall;
    ///Container type for the return parameters of the [`unpause()`](unpauseCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct unpauseReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<unpauseCall> for UnderlyingRustTuple<'_> {
                fn from(value: unpauseCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for unpauseCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(_t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<unpauseReturn> for UnderlyingRustTuple<'_> {
                fn from(value: unpauseReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for unpauseReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl unpauseReturn {
            fn _tokenize(&self) -> <unpauseCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for unpauseCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = unpauseReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "unpause()";
            const SELECTOR: [u8; 4] = [63u8, 75u8, 168u8, 58u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                unpauseReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    ///Container for all the [`ZkvmTeeNitroValidatorRegistry`](self) function calls.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeNitroValidatorRegistryCalls {
        #[allow(missing_docs)]
        ACCEPTS_KMS_SEALED_KEYS(ACCEPTS_KMS_SEALED_KEYSCall),
        #[allow(missing_docs)]
        CERT_MANAGER(CERT_MANAGERCall),
        #[allow(missing_docs)]
        DEFAULT_ADMIN_ROLE(DEFAULT_ADMIN_ROLECall),
        #[allow(missing_docs)]
        PAUSER_ROLE(PAUSER_ROLECall),
        #[allow(missing_docs)]
        POLICY_ROLE(POLICY_ROLECall),
        #[allow(missing_docs)]
        REVOKER_ROLE(REVOKER_ROLECall),
        #[allow(missing_docs)]
        VALIDATOR(VALIDATORCall),
        #[allow(missing_docs)]
        allowMeasurement(allowMeasurementCall),
        #[allow(missing_docs)]
        disallowMeasurement(disallowMeasurementCall),
        #[allow(missing_docs)]
        getRoleAdmin(getRoleAdminCall),
        #[allow(missing_docs)]
        grantRole(grantRoleCall),
        #[allow(missing_docs)]
        hasRole(hasRoleCall),
        #[allow(missing_docs)]
        isActive(isActiveCall),
        #[allow(missing_docs)]
        isMeasurementAllowed(isMeasurementAllowedCall),
        #[allow(missing_docs)]
        maxAgeMs(maxAgeMsCall),
        #[allow(missing_docs)]
        nitroMeasurement(nitroMeasurementCall),
        #[allow(missing_docs)]
        pause(pauseCall),
        #[allow(missing_docs)]
        paused(pausedCall),
        #[allow(missing_docs)]
        register(registerCall),
        #[allow(missing_docs)]
        renounceRole(renounceRoleCall),
        #[allow(missing_docs)]
        revoke(revokeCall),
        #[allow(missing_docs)]
        revokeRole(revokeRoleCall),
        #[allow(missing_docs)]
        setMaxAge(setMaxAgeCall),
        #[allow(missing_docs)]
        signers(signersCall),
        #[allow(missing_docs)]
        supportsInterface(supportsInterfaceCall),
        #[allow(missing_docs)]
        unpause(unpauseCall),
    }
    impl ZkvmTeeNitroValidatorRegistryCalls {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [1u8, 255u8, 201u8, 167u8],
            [5u8, 242u8, 3u8, 217u8],
            [30u8, 212u8, 35u8, 126u8],
            [34u8, 152u8, 82u8, 70u8],
            [36u8, 138u8, 156u8, 163u8],
            [47u8, 47u8, 241u8, 93u8],
            [54u8, 86u8, 138u8, 190u8],
            [57u8, 61u8, 248u8, 203u8],
            [63u8, 75u8, 168u8, 58u8],
            [79u8, 108u8, 24u8, 125u8],
            [92u8, 151u8, 90u8, 187u8],
            [115u8, 108u8, 13u8, 91u8],
            [124u8, 74u8, 202u8, 191u8],
            [132u8, 86u8, 203u8, 89u8],
            [145u8, 209u8, 72u8, 84u8],
            [161u8, 188u8, 227u8, 136u8],
            [162u8, 23u8, 253u8, 223u8],
            [163u8, 116u8, 127u8, 239u8],
            [187u8, 99u8, 11u8, 2u8],
            [213u8, 71u8, 116u8, 31u8],
            [216u8, 228u8, 134u8, 137u8],
            [226u8, 171u8, 65u8, 128u8],
            [230u8, 58u8, 177u8, 233u8],
            [232u8, 127u8, 188u8, 49u8],
            [250u8, 194u8, 99u8, 243u8],
            [251u8, 27u8, 205u8, 136u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(supportsInterface),
            ::core::stringify!(revoke),
            ::core::stringify!(isActive),
            ::core::stringify!(POLICY_ROLE),
            ::core::stringify!(getRoleAdmin),
            ::core::stringify!(grantRole),
            ::core::stringify!(renounceRole),
            ::core::stringify!(VALIDATOR),
            ::core::stringify!(unpause),
            ::core::stringify!(allowMeasurement),
            ::core::stringify!(paused),
            ::core::stringify!(signers),
            ::core::stringify!(REVOKER_ROLE),
            ::core::stringify!(pause),
            ::core::stringify!(hasRole),
            ::core::stringify!(CERT_MANAGER),
            ::core::stringify!(DEFAULT_ADMIN_ROLE),
            ::core::stringify!(register),
            ::core::stringify!(setMaxAge),
            ::core::stringify!(revokeRole),
            ::core::stringify!(maxAgeMs),
            ::core::stringify!(disallowMeasurement),
            ::core::stringify!(PAUSER_ROLE),
            ::core::stringify!(ACCEPTS_KMS_SEALED_KEYS),
            ::core::stringify!(nitroMeasurement),
            ::core::stringify!(isMeasurementAllowed),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <supportsInterfaceCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokeCall as alloy_sol_types::SolCall>::SIGNATURE,
            <isActiveCall as alloy_sol_types::SolCall>::SIGNATURE,
            <POLICY_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <getRoleAdminCall as alloy_sol_types::SolCall>::SIGNATURE,
            <grantRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <renounceRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <VALIDATORCall as alloy_sol_types::SolCall>::SIGNATURE,
            <unpauseCall as alloy_sol_types::SolCall>::SIGNATURE,
            <allowMeasurementCall as alloy_sol_types::SolCall>::SIGNATURE,
            <pausedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <signersCall as alloy_sol_types::SolCall>::SIGNATURE,
            <REVOKER_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <pauseCall as alloy_sol_types::SolCall>::SIGNATURE,
            <hasRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <CERT_MANAGERCall as alloy_sol_types::SolCall>::SIGNATURE,
            <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <registerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <setMaxAgeCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokeRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <maxAgeMsCall as alloy_sol_types::SolCall>::SIGNATURE,
            <disallowMeasurementCall as alloy_sol_types::SolCall>::SIGNATURE,
            <PAUSER_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::SIGNATURE,
            <nitroMeasurementCall as alloy_sol_types::SolCall>::SIGNATURE,
            <isMeasurementAllowedCall as alloy_sol_types::SolCall>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(selector: [u8; 4usize]) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolInterface for ZkvmTeeNitroValidatorRegistryCalls {
        const NAME: &'static str = "ZkvmTeeNitroValidatorRegistryCalls";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 26usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::ACCEPTS_KMS_SEALED_KEYS(_) => {
                    <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::CERT_MANAGER(_) => <CERT_MANAGERCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::DEFAULT_ADMIN_ROLE(_) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::PAUSER_ROLE(_) => <PAUSER_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
                Self::POLICY_ROLE(_) => <POLICY_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
                Self::REVOKER_ROLE(_) => <REVOKER_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
                Self::VALIDATOR(_) => <VALIDATORCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::allowMeasurement(_) => {
                    <allowMeasurementCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::disallowMeasurement(_) => {
                    <disallowMeasurementCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getRoleAdmin(_) => <getRoleAdminCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::grantRole(_) => <grantRoleCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::hasRole(_) => <hasRoleCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::isActive(_) => <isActiveCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::isMeasurementAllowed(_) => {
                    <isMeasurementAllowedCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::maxAgeMs(_) => <maxAgeMsCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::nitroMeasurement(_) => {
                    <nitroMeasurementCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::pause(_) => <pauseCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::paused(_) => <pausedCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::register(_) => <registerCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::renounceRole(_) => <renounceRoleCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revoke(_) => <revokeCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revokeRole(_) => <revokeRoleCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::setMaxAge(_) => <setMaxAgeCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::signers(_) => <signersCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::supportsInterface(_) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::unpause(_) => <unpauseCall as alloy_sol_types::SolCall>::SELECTOR,
            }
        }
        #[inline]
        fn selector_at(i: usize) -> ::core::option::Option<[u8; 4]> {
            Self::SELECTORS.get(i).copied()
        }
        #[inline]
        fn valid_selector(selector: [u8; 4]) -> bool {
            Self::SELECTORS.binary_search(&selector).is_ok()
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw(selector: [u8; 4], data: &[u8]) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_with_config(
            selector: [u8; 4],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
                alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<
                ZkvmTeeNitroValidatorRegistryCalls,
            >] = &[
                {
                    fn supportsInterface(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn revoke(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <revokeCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::revoke)
                    }
                    revoke
                },
                {
                    fn isActive(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <isActiveCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::isActive)
                    }
                    isActive
                },
                {
                    fn POLICY_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::POLICY_ROLE)
                    }
                    POLICY_ROLE
                },
                {
                    fn getRoleAdmin(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <getRoleAdminCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::getRoleAdmin)
                    }
                    getRoleAdmin
                },
                {
                    fn grantRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <grantRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::grantRole)
                    }
                    grantRole
                },
                {
                    fn renounceRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <renounceRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::renounceRole)
                    }
                    renounceRole
                },
                {
                    fn VALIDATOR(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <VALIDATORCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::VALIDATOR)
                    }
                    VALIDATOR
                },
                {
                    fn unpause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <unpauseCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::unpause)
                    }
                    unpause
                },
                {
                    fn allowMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <allowMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryCalls::allowMeasurement)
                    }
                    allowMeasurement
                },
                {
                    fn paused(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <pausedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::paused)
                    }
                    paused
                },
                {
                    fn signers(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <signersCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::signers)
                    }
                    signers
                },
                {
                    fn REVOKER_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::REVOKER_ROLE)
                    }
                    REVOKER_ROLE
                },
                {
                    fn pause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <pauseCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::pause)
                    }
                    pause
                },
                {
                    fn hasRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <hasRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::hasRole)
                    }
                    hasRole
                },
                {
                    fn CERT_MANAGER(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <CERT_MANAGERCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::CERT_MANAGER)
                    }
                    CERT_MANAGER
                },
                {
                    fn DEFAULT_ADMIN_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryCalls::DEFAULT_ADMIN_ROLE)
                    }
                    DEFAULT_ADMIN_ROLE
                },
                {
                    fn register(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <registerCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::register)
                    }
                    register
                },
                {
                    fn setMaxAge(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <setMaxAgeCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::setMaxAge)
                    }
                    setMaxAge
                },
                {
                    fn revokeRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <revokeRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::revokeRole)
                    }
                    revokeRole
                },
                {
                    fn maxAgeMs(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <maxAgeMsCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::maxAgeMs)
                    }
                    maxAgeMs
                },
                {
                    fn disallowMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <disallowMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryCalls::disallowMeasurement)
                    }
                    disallowMeasurement
                },
                {
                    fn PAUSER_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryCalls::PAUSER_ROLE)
                    }
                    PAUSER_ROLE
                },
                {
                    fn ACCEPTS_KMS_SEALED_KEYS(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryCalls::ACCEPTS_KMS_SEALED_KEYS,
                            )
                    }
                    ACCEPTS_KMS_SEALED_KEYS
                },
                {
                    fn nitroMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <nitroMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryCalls::nitroMeasurement)
                    }
                    nitroMeasurement
                },
                {
                    fn isMeasurementAllowed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryCalls>
                    {
                        <isMeasurementAllowedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryCalls::isMeasurementAllowed,
                            )
                    }
                    isMeasurementAllowed
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(alloy_sol_types::Error::unknown_selector(
                    <Self as alloy_sol_types::SolInterface>::NAME,
                    selector,
                ));
            };
            DECODE_SHIMS[idx](data, config)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
            )
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::ACCEPTS_KMS_SEALED_KEYS(inner) => {
                    <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CERT_MANAGER(inner) => {
                    <CERT_MANAGERCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::DEFAULT_ADMIN_ROLE(inner) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::PAUSER_ROLE(inner) => {
                    <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::POLICY_ROLE(inner) => {
                    <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::REVOKER_ROLE(inner) => {
                    <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::VALIDATOR(inner) => {
                    <VALIDATORCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::allowMeasurement(inner) => {
                    <allowMeasurementCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::disallowMeasurement(inner) => {
                    <disallowMeasurementCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::getRoleAdmin(inner) => {
                    <getRoleAdminCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::grantRole(inner) => {
                    <grantRoleCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::hasRole(inner) => {
                    <hasRoleCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::isActive(inner) => {
                    <isActiveCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::isMeasurementAllowed(inner) => {
                    <isMeasurementAllowedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::maxAgeMs(inner) => {
                    <maxAgeMsCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::nitroMeasurement(inner) => {
                    <nitroMeasurementCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::pause(inner) => {
                    <pauseCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::paused(inner) => {
                    <pausedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::register(inner) => {
                    <registerCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::renounceRole(inner) => {
                    <renounceRoleCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revoke(inner) => {
                    <revokeCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revokeRole(inner) => {
                    <revokeRoleCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::setMaxAge(inner) => {
                    <setMaxAgeCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::signers(inner) => {
                    <signersCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::supportsInterface(inner) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::unpause(inner) => {
                    <unpauseCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::ACCEPTS_KMS_SEALED_KEYS(inner) => {
                    <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::CERT_MANAGER(inner) => {
                    <CERT_MANAGERCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::DEFAULT_ADMIN_ROLE(inner) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::PAUSER_ROLE(inner) => {
                    <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::POLICY_ROLE(inner) => {
                    <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::REVOKER_ROLE(inner) => {
                    <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::VALIDATOR(inner) => {
                    <VALIDATORCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::allowMeasurement(inner) => {
                    <allowMeasurementCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::disallowMeasurement(inner) => {
                    <disallowMeasurementCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::getRoleAdmin(inner) => {
                    <getRoleAdminCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::grantRole(inner) => {
                    <grantRoleCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::hasRole(inner) => {
                    <hasRoleCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::isActive(inner) => {
                    <isActiveCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::isMeasurementAllowed(inner) => {
                    <isMeasurementAllowedCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::maxAgeMs(inner) => {
                    <maxAgeMsCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::nitroMeasurement(inner) => {
                    <nitroMeasurementCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::pause(inner) => {
                    <pauseCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::paused(inner) => {
                    <pausedCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::register(inner) => {
                    <registerCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::renounceRole(inner) => {
                    <renounceRoleCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revoke(inner) => {
                    <revokeCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revokeRole(inner) => {
                    <revokeRoleCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::setMaxAge(inner) => {
                    <setMaxAgeCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::signers(inner) => {
                    <signersCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::supportsInterface(inner) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::unpause(inner) => {
                    <unpauseCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
            }
        }
    }
    ///Container for all the [`ZkvmTeeNitroValidatorRegistry`](self) custom errors.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeNitroValidatorRegistryErrors {
        #[allow(missing_docs)]
        AccessControlBadConfirmation(AccessControlBadConfirmation),
        #[allow(missing_docs)]
        AccessControlUnauthorizedAccount(AccessControlUnauthorizedAccount),
        #[allow(missing_docs)]
        AlreadyRegistered(AlreadyRegistered),
        #[allow(missing_docs)]
        BindingMismatch(BindingMismatch),
        #[allow(missing_docs)]
        EnforcedPause(EnforcedPause),
        #[allow(missing_docs)]
        ExpectedPause(ExpectedPause),
        #[allow(missing_docs)]
        Expired(Expired),
        #[allow(missing_docs)]
        InvalidMaxAge(InvalidMaxAge),
        #[allow(missing_docs)]
        InvalidPcr(InvalidPcr),
        #[allow(missing_docs)]
        IssuedInFuture(IssuedInFuture),
        #[allow(missing_docs)]
        KmsSealedKeyNotAccepted(KmsSealedKeyNotAccepted),
        #[allow(missing_docs)]
        MalformedDocument(MalformedDocument),
        #[allow(missing_docs)]
        MeasurementNotAllowed(MeasurementNotAllowed),
        #[allow(missing_docs)]
        NoSigner(NoSigner),
        #[allow(missing_docs)]
        Revoked(Revoked),
        #[allow(missing_docs)]
        SafeCastOverflowedUintDowncast(SafeCastOverflowedUintDowncast),
    }
    impl ZkvmTeeNitroValidatorRegistryErrors {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [55u8, 180u8, 1u8, 6u8],
            [67u8, 140u8, 72u8, 115u8],
            [69u8, 237u8, 128u8, 233u8],
            [69u8, 244u8, 219u8, 194u8],
            [79u8, 252u8, 73u8, 63u8],
            [102u8, 151u8, 178u8, 50u8],
            [109u8, 252u8, 198u8, 80u8],
            [137u8, 116u8, 210u8, 164u8],
            [141u8, 252u8, 32u8, 43u8],
            [145u8, 204u8, 55u8, 188u8],
            [155u8, 219u8, 245u8, 118u8],
            [167u8, 68u8, 52u8, 140u8],
            [173u8, 184u8, 58u8, 98u8],
            [182u8, 250u8, 139u8, 139u8],
            [217u8, 60u8, 6u8, 101u8],
            [226u8, 81u8, 125u8, 63u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(InvalidPcr),
            ::core::stringify!(BindingMismatch),
            ::core::stringify!(AlreadyRegistered),
            ::core::stringify!(NoSigner),
            ::core::stringify!(MalformedDocument),
            ::core::stringify!(AccessControlBadConfirmation),
            ::core::stringify!(SafeCastOverflowedUintDowncast),
            ::core::stringify!(InvalidMaxAge),
            ::core::stringify!(ExpectedPause),
            ::core::stringify!(Expired),
            ::core::stringify!(MeasurementNotAllowed),
            ::core::stringify!(IssuedInFuture),
            ::core::stringify!(KmsSealedKeyNotAccepted),
            ::core::stringify!(Revoked),
            ::core::stringify!(EnforcedPause),
            ::core::stringify!(AccessControlUnauthorizedAccount),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <InvalidPcr as alloy_sol_types::SolError>::SIGNATURE,
            <BindingMismatch as alloy_sol_types::SolError>::SIGNATURE,
            <AlreadyRegistered as alloy_sol_types::SolError>::SIGNATURE,
            <NoSigner as alloy_sol_types::SolError>::SIGNATURE,
            <MalformedDocument as alloy_sol_types::SolError>::SIGNATURE,
            <AccessControlBadConfirmation as alloy_sol_types::SolError>::SIGNATURE,
            <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidMaxAge as alloy_sol_types::SolError>::SIGNATURE,
            <ExpectedPause as alloy_sol_types::SolError>::SIGNATURE,
            <Expired as alloy_sol_types::SolError>::SIGNATURE,
            <MeasurementNotAllowed as alloy_sol_types::SolError>::SIGNATURE,
            <IssuedInFuture as alloy_sol_types::SolError>::SIGNATURE,
            <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::SIGNATURE,
            <Revoked as alloy_sol_types::SolError>::SIGNATURE,
            <EnforcedPause as alloy_sol_types::SolError>::SIGNATURE,
            <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(selector: [u8; 4usize]) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolInterface for ZkvmTeeNitroValidatorRegistryErrors {
        const NAME: &'static str = "ZkvmTeeNitroValidatorRegistryErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 16usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::AccessControlBadConfirmation(_) => {
                    <AccessControlBadConfirmation as alloy_sol_types::SolError>::SELECTOR
                }
                Self::AccessControlUnauthorizedAccount(_) => {
                    <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::SELECTOR
                }
                Self::AlreadyRegistered(_) => {
                    <AlreadyRegistered as alloy_sol_types::SolError>::SELECTOR
                }
                Self::BindingMismatch(_) => {
                    <BindingMismatch as alloy_sol_types::SolError>::SELECTOR
                }
                Self::EnforcedPause(_) => <EnforcedPause as alloy_sol_types::SolError>::SELECTOR,
                Self::ExpectedPause(_) => <ExpectedPause as alloy_sol_types::SolError>::SELECTOR,
                Self::Expired(_) => <Expired as alloy_sol_types::SolError>::SELECTOR,
                Self::InvalidMaxAge(_) => <InvalidMaxAge as alloy_sol_types::SolError>::SELECTOR,
                Self::InvalidPcr(_) => <InvalidPcr as alloy_sol_types::SolError>::SELECTOR,
                Self::IssuedInFuture(_) => <IssuedInFuture as alloy_sol_types::SolError>::SELECTOR,
                Self::KmsSealedKeyNotAccepted(_) => {
                    <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MalformedDocument(_) => {
                    <MalformedDocument as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MeasurementNotAllowed(_) => {
                    <MeasurementNotAllowed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::NoSigner(_) => <NoSigner as alloy_sol_types::SolError>::SELECTOR,
                Self::Revoked(_) => <Revoked as alloy_sol_types::SolError>::SELECTOR,
                Self::SafeCastOverflowedUintDowncast(_) => {
                    <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::SELECTOR
                }
            }
        }
        #[inline]
        fn selector_at(i: usize) -> ::core::option::Option<[u8; 4]> {
            Self::SELECTORS.get(i).copied()
        }
        #[inline]
        fn valid_selector(selector: [u8; 4]) -> bool {
            Self::SELECTORS.binary_search(&selector).is_ok()
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw(selector: [u8; 4], data: &[u8]) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_with_config(
            selector: [u8; 4],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
                alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<
                ZkvmTeeNitroValidatorRegistryErrors,
            >] = &[
                {
                    fn InvalidPcr(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <InvalidPcr as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::InvalidPcr)
                    }
                    InvalidPcr
                },
                {
                    fn BindingMismatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <BindingMismatch as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::BindingMismatch)
                    }
                    BindingMismatch
                },
                {
                    fn AlreadyRegistered(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <AlreadyRegistered as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryErrors::AlreadyRegistered)
                    }
                    AlreadyRegistered
                },
                {
                    fn NoSigner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <NoSigner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::NoSigner)
                    }
                    NoSigner
                },
                {
                    fn MalformedDocument(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <MalformedDocument as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeNitroValidatorRegistryErrors::MalformedDocument)
                    }
                    MalformedDocument
                },
                {
                    fn AccessControlBadConfirmation(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <AccessControlBadConfirmation as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryErrors::AccessControlBadConfirmation,
                            )
                    }
                    AccessControlBadConfirmation
                },
                {
                    fn SafeCastOverflowedUintDowncast(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryErrors::SafeCastOverflowedUintDowncast,
                            )
                    }
                    SafeCastOverflowedUintDowncast
                },
                {
                    fn InvalidMaxAge(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <InvalidMaxAge as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::InvalidMaxAge)
                    }
                    InvalidMaxAge
                },
                {
                    fn ExpectedPause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <ExpectedPause as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::ExpectedPause)
                    }
                    ExpectedPause
                },
                {
                    fn Expired(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <Expired as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::Expired)
                    }
                    Expired
                },
                {
                    fn MeasurementNotAllowed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <MeasurementNotAllowed as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryErrors::MeasurementNotAllowed,
                            )
                    }
                    MeasurementNotAllowed
                },
                {
                    fn IssuedInFuture(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <IssuedInFuture as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::IssuedInFuture)
                    }
                    IssuedInFuture
                },
                {
                    fn KmsSealedKeyNotAccepted(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryErrors::KmsSealedKeyNotAccepted,
                            )
                    }
                    KmsSealedKeyNotAccepted
                },
                {
                    fn Revoked(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <Revoked as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::Revoked)
                    }
                    Revoked
                },
                {
                    fn EnforcedPause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <EnforcedPause as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeNitroValidatorRegistryErrors::EnforcedPause)
                    }
                    EnforcedPause
                },
                {
                    fn AccessControlUnauthorizedAccount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeNitroValidatorRegistryErrors>
                    {
                        <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeNitroValidatorRegistryErrors::AccessControlUnauthorizedAccount,
                            )
                    }
                    AccessControlUnauthorizedAccount
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(alloy_sol_types::Error::unknown_selector(
                    <Self as alloy_sol_types::SolInterface>::NAME,
                    selector,
                ));
            };
            DECODE_SHIMS[idx](data, config)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
            )
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::AccessControlBadConfirmation(inner) => {
                    <AccessControlBadConfirmation as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::AccessControlUnauthorizedAccount(inner) => {
                    <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::AlreadyRegistered(inner) => {
                    <AlreadyRegistered as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::BindingMismatch(inner) => {
                    <BindingMismatch as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::EnforcedPause(inner) => {
                    <EnforcedPause as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::ExpectedPause(inner) => {
                    <ExpectedPause as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::Expired(inner) => {
                    <Expired as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidMaxAge(inner) => {
                    <InvalidMaxAge as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidPcr(inner) => {
                    <InvalidPcr as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::IssuedInFuture(inner) => {
                    <IssuedInFuture as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::KmsSealedKeyNotAccepted(inner) => {
                    <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MalformedDocument(inner) => {
                    <MalformedDocument as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MeasurementNotAllowed(inner) => {
                    <MeasurementNotAllowed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::NoSigner(inner) => {
                    <NoSigner as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::Revoked(inner) => {
                    <Revoked as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::SafeCastOverflowedUintDowncast(inner) => {
                    <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::AccessControlBadConfirmation(inner) => {
                    <AccessControlBadConfirmation as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::AccessControlUnauthorizedAccount(inner) => {
                    <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::AlreadyRegistered(inner) => {
                    <AlreadyRegistered as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::BindingMismatch(inner) => {
                    <BindingMismatch as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::EnforcedPause(inner) => {
                    <EnforcedPause as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::ExpectedPause(inner) => {
                    <ExpectedPause as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::Expired(inner) => {
                    <Expired as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidMaxAge(inner) => {
                    <InvalidMaxAge as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidPcr(inner) => {
                    <InvalidPcr as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::IssuedInFuture(inner) => {
                    <IssuedInFuture as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::KmsSealedKeyNotAccepted(inner) => {
                    <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::MalformedDocument(inner) => {
                    <MalformedDocument as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::MeasurementNotAllowed(inner) => {
                    <MeasurementNotAllowed as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::NoSigner(inner) => {
                    <NoSigner as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::Revoked(inner) => {
                    <Revoked as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::SafeCastOverflowedUintDowncast(inner) => {
                    <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ZkvmTeeNitroValidatorRegistryErrors {
        /**Creates a [`AccessControlBadConfirmation`] error.

        ```solidity
        error AccessControlBadConfirmation()
        ```*/
        #[inline]
        pub fn access_control_bad_confirmation() -> Self {
            Self::AccessControlBadConfirmation(AccessControlBadConfirmation)
        }
        /**Creates a [`AccessControlUnauthorizedAccount`] error.

        ```solidity
        error AccessControlUnauthorizedAccount(address,bytes32)
        ```*/
        #[inline]
        pub fn access_control_unauthorized_account(
            account: alloy::sol_types::private::Address,
            needed_role: alloy::sol_types::private::FixedBytes<32>,
        ) -> Self {
            Self::AccessControlUnauthorizedAccount(AccessControlUnauthorizedAccount {
                account: account,
                neededRole: needed_role,
            })
        }
        /**Creates a [`AlreadyRegistered`] error.

        ```solidity
        error AlreadyRegistered(address)
        ```*/
        #[inline]
        pub fn already_registered(signer: alloy::sol_types::private::Address) -> Self {
            Self::AlreadyRegistered(AlreadyRegistered { signer: signer })
        }
        /**Creates a [`BindingMismatch`] error.

        ```solidity
        error BindingMismatch()
        ```*/
        #[inline]
        pub fn binding_mismatch() -> Self {
            Self::BindingMismatch(BindingMismatch)
        }
        /**Creates a [`EnforcedPause`] error.

        ```solidity
        error EnforcedPause()
        ```*/
        #[inline]
        pub fn enforced_pause() -> Self {
            Self::EnforcedPause(EnforcedPause)
        }
        /**Creates a [`ExpectedPause`] error.

        ```solidity
        error ExpectedPause()
        ```*/
        #[inline]
        pub fn expected_pause() -> Self {
            Self::ExpectedPause(ExpectedPause)
        }
        /**Creates a [`Expired`] error.

        ```solidity
        error Expired(uint64,uint256)
        ```*/
        #[inline]
        pub fn expired(
            expires_at_ms: u64,
            now_ms: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::Expired(Expired {
                expiresAtMs: expires_at_ms,
                nowMs: now_ms,
            })
        }
        /**Creates a [`InvalidMaxAge`] error.

        ```solidity
        error InvalidMaxAge()
        ```*/
        #[inline]
        pub fn invalid_max_age() -> Self {
            Self::InvalidMaxAge(InvalidMaxAge)
        }
        /**Creates a [`InvalidPcr`] error.

        ```solidity
        error InvalidPcr()
        ```*/
        #[inline]
        pub fn invalid_pcr() -> Self {
            Self::InvalidPcr(InvalidPcr)
        }
        /**Creates a [`IssuedInFuture`] error.

        ```solidity
        error IssuedInFuture(uint64,uint256)
        ```*/
        #[inline]
        pub fn issued_in_future(
            issued_at_ms: u64,
            now_ms: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::IssuedInFuture(IssuedInFuture {
                issuedAtMs: issued_at_ms,
                nowMs: now_ms,
            })
        }
        /**Creates a [`KmsSealedKeyNotAccepted`] error.

        ```solidity
        error KmsSealedKeyNotAccepted()
        ```*/
        #[inline]
        pub fn kms_sealed_key_not_accepted() -> Self {
            Self::KmsSealedKeyNotAccepted(KmsSealedKeyNotAccepted)
        }
        /**Creates a [`MalformedDocument`] error.

        ```solidity
        error MalformedDocument(uint8)
        ```*/
        #[inline]
        pub fn malformed_document(
            reason: <NitroDocument::Reason as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::MalformedDocument(MalformedDocument { reason: reason })
        }
        /**Creates a [`MeasurementNotAllowed`] error.

        ```solidity
        error MeasurementNotAllowed(bytes32)
        ```*/
        #[inline]
        pub fn measurement_not_allowed(
            measurement: alloy::sol_types::private::FixedBytes<32>,
        ) -> Self {
            Self::MeasurementNotAllowed(MeasurementNotAllowed {
                measurement: measurement,
            })
        }
        /**Creates a [`NoSigner`] error.

        ```solidity
        error NoSigner()
        ```*/
        #[inline]
        pub fn no_signer() -> Self {
            Self::NoSigner(NoSigner)
        }
        /**Creates a [`Revoked`] error.

        ```solidity
        error Revoked(address)
        ```*/
        #[inline]
        pub fn revoked(signer: alloy::sol_types::private::Address) -> Self {
            Self::Revoked(Revoked { signer: signer })
        }
        /**Creates a [`SafeCastOverflowedUintDowncast`] error.

        ```solidity
        error SafeCastOverflowedUintDowncast(uint8,uint256)
        ```*/
        #[inline]
        pub fn safe_cast_overflowed_uint_downcast(
            bits: u8,
            value: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::SafeCastOverflowedUintDowncast(SafeCastOverflowedUintDowncast {
                bits: bits,
                value: value,
            })
        }
    }
    ///Container for all the [`ZkvmTeeNitroValidatorRegistry`](self) events.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeNitroValidatorRegistryEvents {
        #[allow(missing_docs)]
        MaxAgeSet(MaxAgeSet),
        #[allow(missing_docs)]
        MeasurementAllowed(MeasurementAllowed),
        #[allow(missing_docs)]
        MeasurementDisallowed(MeasurementDisallowed),
        #[allow(missing_docs)]
        Paused(Paused),
        #[allow(missing_docs)]
        RoleAdminChanged(RoleAdminChanged),
        #[allow(missing_docs)]
        RoleGranted(RoleGranted),
        #[allow(missing_docs)]
        RoleRevoked(RoleRevoked),
        #[allow(missing_docs)]
        SignerRegistered(SignerRegistered),
        #[allow(missing_docs)]
        SignerRevoked(SignerRevoked),
        #[allow(missing_docs)]
        Unpaused(Unpaused),
    }
    impl ZkvmTeeNitroValidatorRegistryEvents {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 32usize]] = &[
            [
                13u8, 179u8, 55u8, 75u8, 239u8, 24u8, 146u8, 187u8, 200u8, 37u8, 5u8, 54u8, 154u8,
                51u8, 136u8, 52u8, 64u8, 127u8, 163u8, 167u8, 104u8, 147u8, 224u8, 155u8, 146u8,
                69u8, 79u8, 206u8, 122u8, 251u8, 47u8, 35u8,
            ],
            [
                24u8, 3u8, 114u8, 149u8, 15u8, 26u8, 103u8, 48u8, 16u8, 244u8, 203u8, 197u8, 118u8,
                86u8, 211u8, 2u8, 85u8, 138u8, 253u8, 163u8, 182u8, 49u8, 122u8, 80u8, 19u8, 128u8,
                158u8, 11u8, 177u8, 34u8, 221u8, 18u8,
            ],
            [
                47u8, 135u8, 136u8, 17u8, 126u8, 126u8, 255u8, 29u8, 130u8, 233u8, 38u8, 236u8,
                121u8, 73u8, 1u8, 209u8, 124u8, 120u8, 2u8, 74u8, 80u8, 39u8, 9u8, 64u8, 48u8,
                69u8, 64u8, 167u8, 51u8, 101u8, 111u8, 13u8,
            ],
            [
                48u8, 163u8, 1u8, 200u8, 67u8, 177u8, 228u8, 184u8, 88u8, 228u8, 120u8, 45u8, 93u8,
                129u8, 109u8, 156u8, 17u8, 128u8, 140u8, 136u8, 81u8, 227u8, 123u8, 115u8, 21u8,
                56u8, 201u8, 152u8, 78u8, 93u8, 58u8, 189u8,
            ],
            [
                93u8, 185u8, 238u8, 10u8, 73u8, 91u8, 242u8, 230u8, 255u8, 156u8, 145u8, 167u8,
                131u8, 76u8, 27u8, 164u8, 253u8, 210u8, 68u8, 165u8, 232u8, 170u8, 78u8, 83u8,
                123u8, 211u8, 138u8, 234u8, 228u8, 176u8, 115u8, 170u8,
            ],
            [
                98u8, 231u8, 140u8, 234u8, 1u8, 190u8, 227u8, 32u8, 205u8, 78u8, 66u8, 2u8, 112u8,
                181u8, 234u8, 116u8, 0u8, 13u8, 17u8, 176u8, 201u8, 247u8, 71u8, 84u8, 235u8,
                219u8, 252u8, 84u8, 75u8, 5u8, 162u8, 88u8,
            ],
            [
                99u8, 35u8, 249u8, 44u8, 97u8, 161u8, 64u8, 119u8, 243u8, 196u8, 44u8, 151u8,
                231u8, 162u8, 43u8, 92u8, 26u8, 217u8, 169u8, 254u8, 187u8, 29u8, 125u8, 2u8, 71u8,
                231u8, 45u8, 155u8, 0u8, 201u8, 130u8, 34u8,
            ],
            [
                153u8, 167u8, 5u8, 163u8, 194u8, 195u8, 51u8, 157u8, 0u8, 81u8, 245u8, 107u8, 54u8,
                166u8, 15u8, 239u8, 145u8, 227u8, 1u8, 66u8, 201u8, 51u8, 83u8, 0u8, 38u8, 23u8,
                153u8, 159u8, 39u8, 174u8, 196u8, 175u8,
            ],
            [
                189u8, 121u8, 184u8, 111u8, 254u8, 10u8, 184u8, 232u8, 119u8, 97u8, 81u8, 81u8,
                66u8, 23u8, 205u8, 124u8, 172u8, 213u8, 44u8, 144u8, 159u8, 102u8, 71u8, 92u8,
                58u8, 244u8, 78u8, 18u8, 159u8, 11u8, 0u8, 255u8,
            ],
            [
                246u8, 57u8, 31u8, 92u8, 50u8, 217u8, 198u8, 157u8, 42u8, 71u8, 234u8, 103u8, 11u8,
                68u8, 41u8, 116u8, 181u8, 57u8, 53u8, 209u8, 237u8, 199u8, 253u8, 100u8, 235u8,
                33u8, 224u8, 71u8, 168u8, 57u8, 23u8, 27u8,
            ],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(MaxAgeSet),
            ::core::stringify!(MeasurementAllowed),
            ::core::stringify!(RoleGranted),
            ::core::stringify!(MeasurementDisallowed),
            ::core::stringify!(Unpaused),
            ::core::stringify!(Paused),
            ::core::stringify!(SignerRegistered),
            ::core::stringify!(SignerRevoked),
            ::core::stringify!(RoleAdminChanged),
            ::core::stringify!(RoleRevoked),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <MaxAgeSet as alloy_sol_types::SolEvent>::SIGNATURE,
            <MeasurementAllowed as alloy_sol_types::SolEvent>::SIGNATURE,
            <RoleGranted as alloy_sol_types::SolEvent>::SIGNATURE,
            <MeasurementDisallowed as alloy_sol_types::SolEvent>::SIGNATURE,
            <Unpaused as alloy_sol_types::SolEvent>::SIGNATURE,
            <Paused as alloy_sol_types::SolEvent>::SIGNATURE,
            <SignerRegistered as alloy_sol_types::SolEvent>::SIGNATURE,
            <SignerRevoked as alloy_sol_types::SolEvent>::SIGNATURE,
            <RoleAdminChanged as alloy_sol_types::SolEvent>::SIGNATURE,
            <RoleRevoked as alloy_sol_types::SolEvent>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 32usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(selector: [u8; 32usize]) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolEventInterface for ZkvmTeeNitroValidatorRegistryEvents {
        const NAME: &'static str = "ZkvmTeeNitroValidatorRegistryEvents";
        const COUNT: usize = 10usize;
        fn decode_raw_log(
            topics: &[alloy_sol_types::Word],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            <Self as alloy_sol_types::SolEventInterface>::decode_raw_log_with_config(
                topics,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        fn decode_raw_log_with_config(
            topics: &[alloy_sol_types::Word],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            match topics.first().copied() {
                Some(<MaxAgeSet as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <MaxAgeSet as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MaxAgeSet)
                }
                Some(
                    <MeasurementAllowed as alloy_sol_types::SolEvent>::SIGNATURE_HASH,
                ) => {
                    <MeasurementAllowed as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MeasurementAllowed)
                }
                Some(
                    <MeasurementDisallowed as alloy_sol_types::SolEvent>::SIGNATURE_HASH,
                ) => {
                    <MeasurementDisallowed as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MeasurementDisallowed)
                }
                Some(<Paused as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <Paused as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::Paused)
                }
                Some(<RoleAdminChanged as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <RoleAdminChanged as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::RoleAdminChanged)
                }
                Some(<RoleGranted as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <RoleGranted as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::RoleGranted)
                }
                Some(<RoleRevoked as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <RoleRevoked as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::RoleRevoked)
                }
                Some(<SignerRegistered as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <SignerRegistered as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::SignerRegistered)
                }
                Some(<SignerRevoked as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <SignerRevoked as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::SignerRevoked)
                }
                Some(<Unpaused as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <Unpaused as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::Unpaused)
                }
                _ => {
                    if topics
                        .len()
                        .checked_mul(alloy_sol_types::Word::len_bytes())
                        .and_then(|len| len.checked_add(data.len()))
                        .is_none_or(|len| len > config.get_memory_limit())
                    {
                        return alloy_sol_types::private::Err(
                            alloy_sol_types::Error::MemoryLimitExceeded(
                                config.get_memory_limit(),
                            ),
                        );
                    }
                    alloy_sol_types::private::Err(alloy_sol_types::Error::InvalidLog {
                        name: <Self as alloy_sol_types::SolEventInterface>::NAME,
                        log: alloy_sol_types::private::Box::new(
                            alloy_sol_types::private::LogData::new_unchecked(
                                topics.to_vec(),
                                data.to_vec().into(),
                            ),
                        ),
                    })
                }
            }
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::private::IntoLogData for ZkvmTeeNitroValidatorRegistryEvents {
        fn to_log_data(&self) -> alloy_sol_types::private::LogData {
            match self {
                Self::MaxAgeSet(inner) => alloy_sol_types::private::IntoLogData::to_log_data(inner),
                Self::MeasurementAllowed(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::MeasurementDisallowed(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::Paused(inner) => alloy_sol_types::private::IntoLogData::to_log_data(inner),
                Self::RoleAdminChanged(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::RoleGranted(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::RoleRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::SignerRegistered(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::SignerRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::Unpaused(inner) => alloy_sol_types::private::IntoLogData::to_log_data(inner),
            }
        }
        fn into_log_data(self) -> alloy_sol_types::private::LogData {
            match self {
                Self::MaxAgeSet(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::MeasurementAllowed(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::MeasurementDisallowed(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::Paused(inner) => alloy_sol_types::private::IntoLogData::into_log_data(inner),
                Self::RoleAdminChanged(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::RoleGranted(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::RoleRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::SignerRegistered(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::SignerRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::Unpaused(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
            }
        }
    }
    #[automatically_derived]
    impl ZkvmTeeNitroValidatorRegistryEvents {
        /**Creates a [`MaxAgeSet`] event.

        ```solidity
        event MaxAgeSet(uint64)
        ```*/
        #[inline]
        pub fn max_age_set(max_age_ms: u64) -> Self {
            Self::MaxAgeSet(MaxAgeSet {
                maxAgeMs: max_age_ms,
            })
        }
        /**Creates a [`MeasurementAllowed`] event.

        ```solidity
        event MeasurementAllowed(bytes32,bytes,bytes,bytes)
        ```*/
        #[inline]
        pub fn measurement_allowed(
            measurement: alloy::sol_types::private::FixedBytes<32>,
            pcr_0: alloy::sol_types::private::Bytes,
            pcr_1: alloy::sol_types::private::Bytes,
            pcr_2: alloy::sol_types::private::Bytes,
        ) -> Self {
            Self::MeasurementAllowed(MeasurementAllowed {
                measurement: measurement,
                pcr0: pcr_0,
                pcr1: pcr_1,
                pcr2: pcr_2,
            })
        }
        /**Creates a [`MeasurementDisallowed`] event.

        ```solidity
        event MeasurementDisallowed(bytes32)
        ```*/
        #[inline]
        pub fn measurement_disallowed(
            measurement: alloy::sol_types::private::FixedBytes<32>,
        ) -> Self {
            Self::MeasurementDisallowed(MeasurementDisallowed {
                measurement: measurement,
            })
        }
        /**Creates a [`Paused`] event.

        ```solidity
        event Paused(address)
        ```*/
        #[inline]
        pub fn paused(account: alloy::sol_types::private::Address) -> Self {
            Self::Paused(Paused { account: account })
        }
        /**Creates a [`RoleAdminChanged`] event.

        ```solidity
        event RoleAdminChanged(bytes32,bytes32,bytes32)
        ```*/
        #[inline]
        pub fn role_admin_changed(
            role: alloy::sol_types::private::FixedBytes<32>,
            previous_admin_role: alloy::sol_types::private::FixedBytes<32>,
            new_admin_role: alloy::sol_types::private::FixedBytes<32>,
        ) -> Self {
            Self::RoleAdminChanged(RoleAdminChanged {
                role: role,
                previousAdminRole: previous_admin_role,
                newAdminRole: new_admin_role,
            })
        }
        /**Creates a [`RoleGranted`] event.

        ```solidity
        event RoleGranted(bytes32,address,address)
        ```*/
        #[inline]
        pub fn role_granted(
            role: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
            sender: alloy::sol_types::private::Address,
        ) -> Self {
            Self::RoleGranted(RoleGranted {
                role: role,
                account: account,
                sender: sender,
            })
        }
        /**Creates a [`RoleRevoked`] event.

        ```solidity
        event RoleRevoked(bytes32,address,address)
        ```*/
        #[inline]
        pub fn role_revoked(
            role: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
            sender: alloy::sol_types::private::Address,
        ) -> Self {
            Self::RoleRevoked(RoleRevoked {
                role: role,
                account: account,
                sender: sender,
            })
        }
        /**Creates a [`SignerRegistered`] event.

        ```solidity
        event SignerRegistered(address,bytes32,uint64,bytes)
        ```*/
        #[inline]
        pub fn signer_registered(
            signer: alloy::sol_types::private::Address,
            measurement: alloy::sol_types::private::FixedBytes<32>,
            issued_at_ms: u64,
            document: alloy::sol_types::private::Bytes,
        ) -> Self {
            Self::SignerRegistered(SignerRegistered {
                signer: signer,
                measurement: measurement,
                issuedAtMs: issued_at_ms,
                document: document,
            })
        }
        /**Creates a [`SignerRevoked`] event.

        ```solidity
        event SignerRevoked(address)
        ```*/
        #[inline]
        pub fn signer_revoked(signer: alloy::sol_types::private::Address) -> Self {
            Self::SignerRevoked(SignerRevoked { signer: signer })
        }
        /**Creates a [`Unpaused`] event.

        ```solidity
        event Unpaused(address)
        ```*/
        #[inline]
        pub fn unpaused(account: alloy::sol_types::private::Address) -> Self {
            Self::Unpaused(Unpaused { account: account })
        }
    }
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`ZkvmTeeNitroValidatorRegistry`](self) contract instance.

    See the [wrapper's documentation](`ZkvmTeeNitroValidatorRegistryInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> ZkvmTeeNitroValidatorRegistryInstance<P, N> {
        ZkvmTeeNitroValidatorRegistryInstance::<P, N>::new(address, __provider)
    }
    /**Deploys this contract using the given `provider` and constructor arguments, if any.

    Returns a new instance of the contract, if the deployment was successful.

    For more fine-grained control over the deployment process, use [`deploy_builder`] instead.*/
    #[inline]
    pub fn deploy<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>(
        __provider: P,
        admin: alloy::sol_types::private::Address,
        maxAgeMs_: u64,
        acceptsKmsSealedKeys_: bool,
        validator: alloy::sol_types::private::Address,
    ) -> impl ::core::future::Future<
        Output = alloy_contract::Result<ZkvmTeeNitroValidatorRegistryInstance<P, N>>,
    > {
        ZkvmTeeNitroValidatorRegistryInstance::<P, N>::deploy(
            __provider,
            admin,
            maxAgeMs_,
            acceptsKmsSealedKeys_,
            validator,
        )
    }
    /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
    and constructor arguments, if any.

    This is a simple wrapper around creating a `RawCallBuilder` with the data set to
    the bytecode concatenated with the constructor's ABI-encoded arguments.*/
    #[inline]
    pub fn deploy_builder<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        __provider: P,
        admin: alloy::sol_types::private::Address,
        maxAgeMs_: u64,
        acceptsKmsSealedKeys_: bool,
        validator: alloy::sol_types::private::Address,
    ) -> alloy_contract::RawCallBuilder<P, N> {
        ZkvmTeeNitroValidatorRegistryInstance::<P, N>::deploy_builder(
            __provider,
            admin,
            maxAgeMs_,
            acceptsKmsSealedKeys_,
            validator,
        )
    }
    /**A [`ZkvmTeeNitroValidatorRegistry`](self) instance.

    Contains type-safe methods for interacting with an on-chain instance of the
    [`ZkvmTeeNitroValidatorRegistry`](self) contract located at a given `address`, using a given
    provider `P`.

    If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
    documentation on how to provide it), the `deploy` and `deploy_builder` methods can
    be used to deploy a new instance of the contract.

    See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct ZkvmTeeNitroValidatorRegistryInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for ZkvmTeeNitroValidatorRegistryInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("ZkvmTeeNitroValidatorRegistryInstance")
                .field(&self.address)
                .finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ZkvmTeeNitroValidatorRegistryInstance<P, N>
    {
        /**Creates a new wrapper around an on-chain [`ZkvmTeeNitroValidatorRegistry`](self) contract instance.

        See the [wrapper's documentation](`ZkvmTeeNitroValidatorRegistryInstance`) for more details.*/
        #[inline]
        pub const fn new(address: alloy_sol_types::private::Address, __provider: P) -> Self {
            Self {
                address,
                provider: __provider,
                _network: ::core::marker::PhantomData,
            }
        }
        /**Deploys this contract using the given `provider` and constructor arguments, if any.

        Returns a new instance of the contract, if the deployment was successful.

        For more fine-grained control over the deployment process, use [`deploy_builder`] instead.*/
        #[inline]
        pub async fn deploy(
            __provider: P,
            admin: alloy::sol_types::private::Address,
            maxAgeMs_: u64,
            acceptsKmsSealedKeys_: bool,
            validator: alloy::sol_types::private::Address,
        ) -> alloy_contract::Result<ZkvmTeeNitroValidatorRegistryInstance<P, N>> {
            let call_builder = Self::deploy_builder(
                __provider,
                admin,
                maxAgeMs_,
                acceptsKmsSealedKeys_,
                validator,
            );
            let contract_address = call_builder.deploy().await?;
            Ok(Self::new(contract_address, call_builder.provider))
        }
        /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
        and constructor arguments, if any.

        This is a simple wrapper around creating a `RawCallBuilder` with the data set to
        the bytecode concatenated with the constructor's ABI-encoded arguments.*/
        #[inline]
        pub fn deploy_builder(
            __provider: P,
            admin: alloy::sol_types::private::Address,
            maxAgeMs_: u64,
            acceptsKmsSealedKeys_: bool,
            validator: alloy::sol_types::private::Address,
        ) -> alloy_contract::RawCallBuilder<P, N> {
            alloy_contract::RawCallBuilder::new_raw_deploy(
                __provider,
                [
                    &BYTECODE[..],
                    &alloy_sol_types::SolConstructor::abi_encode(&constructorCall {
                        admin,
                        maxAgeMs_,
                        acceptsKmsSealedKeys_,
                        validator,
                    })[..],
                ]
                .concat()
                .into(),
            )
        }
        /// Returns a reference to the address.
        #[inline]
        pub const fn address(&self) -> &alloy_sol_types::private::Address {
            &self.address
        }
        /// Sets the address.
        #[inline]
        pub fn set_address(&mut self, address: alloy_sol_types::private::Address) {
            self.address = address;
        }
        /// Sets the address and returns `self`.
        pub fn at(mut self, address: alloy_sol_types::private::Address) -> Self {
            self.set_address(address);
            self
        }
        /// Returns a reference to the provider.
        #[inline]
        pub const fn provider(&self) -> &P {
            &self.provider
        }
    }
    impl<P: ::core::clone::Clone, N> ZkvmTeeNitroValidatorRegistryInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> ZkvmTeeNitroValidatorRegistryInstance<P, N> {
            ZkvmTeeNitroValidatorRegistryInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ZkvmTeeNitroValidatorRegistryInstance<P, N>
    {
        /// Creates a new call builder using this contract instance's provider and address.
        ///
        /// Note that the call can be any function call, not just those defined in this
        /// contract. Prefer using the other methods for building type-safe contract calls.
        pub fn call_builder<C: alloy_sol_types::SolCall>(
            &self,
            call: &C,
        ) -> alloy_contract::SolCallBuilder<&P, C, N> {
            alloy_contract::SolCallBuilder::new_sol(&self.provider, &self.address, call)
        }
        ///Creates a new call builder for the [`ACCEPTS_KMS_SEALED_KEYS`] function.
        pub fn ACCEPTS_KMS_SEALED_KEYS(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ACCEPTS_KMS_SEALED_KEYSCall, N> {
            self.call_builder(&ACCEPTS_KMS_SEALED_KEYSCall)
        }
        ///Creates a new call builder for the [`CERT_MANAGER`] function.
        pub fn CERT_MANAGER(&self) -> alloy_contract::SolCallBuilder<&P, CERT_MANAGERCall, N> {
            self.call_builder(&CERT_MANAGERCall)
        }
        ///Creates a new call builder for the [`DEFAULT_ADMIN_ROLE`] function.
        pub fn DEFAULT_ADMIN_ROLE(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, DEFAULT_ADMIN_ROLECall, N> {
            self.call_builder(&DEFAULT_ADMIN_ROLECall)
        }
        ///Creates a new call builder for the [`PAUSER_ROLE`] function.
        pub fn PAUSER_ROLE(&self) -> alloy_contract::SolCallBuilder<&P, PAUSER_ROLECall, N> {
            self.call_builder(&PAUSER_ROLECall)
        }
        ///Creates a new call builder for the [`POLICY_ROLE`] function.
        pub fn POLICY_ROLE(&self) -> alloy_contract::SolCallBuilder<&P, POLICY_ROLECall, N> {
            self.call_builder(&POLICY_ROLECall)
        }
        ///Creates a new call builder for the [`REVOKER_ROLE`] function.
        pub fn REVOKER_ROLE(&self) -> alloy_contract::SolCallBuilder<&P, REVOKER_ROLECall, N> {
            self.call_builder(&REVOKER_ROLECall)
        }
        ///Creates a new call builder for the [`VALIDATOR`] function.
        pub fn VALIDATOR(&self) -> alloy_contract::SolCallBuilder<&P, VALIDATORCall, N> {
            self.call_builder(&VALIDATORCall)
        }
        ///Creates a new call builder for the [`allowMeasurement`] function.
        pub fn allowMeasurement(
            &self,
            pcr0: alloy::sol_types::private::Bytes,
            pcr1: alloy::sol_types::private::Bytes,
            pcr2: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, allowMeasurementCall, N> {
            self.call_builder(&allowMeasurementCall { pcr0, pcr1, pcr2 })
        }
        ///Creates a new call builder for the [`disallowMeasurement`] function.
        pub fn disallowMeasurement(
            &self,
            measurement: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, disallowMeasurementCall, N> {
            self.call_builder(&disallowMeasurementCall { measurement })
        }
        ///Creates a new call builder for the [`getRoleAdmin`] function.
        pub fn getRoleAdmin(
            &self,
            role: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, getRoleAdminCall, N> {
            self.call_builder(&getRoleAdminCall { role })
        }
        ///Creates a new call builder for the [`grantRole`] function.
        pub fn grantRole(
            &self,
            role: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, grantRoleCall, N> {
            self.call_builder(&grantRoleCall { role, account })
        }
        ///Creates a new call builder for the [`hasRole`] function.
        pub fn hasRole(
            &self,
            role: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, hasRoleCall, N> {
            self.call_builder(&hasRoleCall { role, account })
        }
        ///Creates a new call builder for the [`isActive`] function.
        pub fn isActive(
            &self,
            signer: alloy::sol_types::private::Address,
            peersOldestMs: u64,
        ) -> alloy_contract::SolCallBuilder<&P, isActiveCall, N> {
            self.call_builder(&isActiveCall {
                signer,
                peersOldestMs,
            })
        }
        ///Creates a new call builder for the [`isMeasurementAllowed`] function.
        pub fn isMeasurementAllowed(
            &self,
            measurement: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, isMeasurementAllowedCall, N> {
            self.call_builder(&isMeasurementAllowedCall { measurement })
        }
        ///Creates a new call builder for the [`maxAgeMs`] function.
        pub fn maxAgeMs(&self) -> alloy_contract::SolCallBuilder<&P, maxAgeMsCall, N> {
            self.call_builder(&maxAgeMsCall)
        }
        ///Creates a new call builder for the [`nitroMeasurement`] function.
        pub fn nitroMeasurement(
            &self,
            pcr0: alloy::sol_types::private::Bytes,
            pcr1: alloy::sol_types::private::Bytes,
            pcr2: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, nitroMeasurementCall, N> {
            self.call_builder(&nitroMeasurementCall { pcr0, pcr1, pcr2 })
        }
        ///Creates a new call builder for the [`pause`] function.
        pub fn pause(&self) -> alloy_contract::SolCallBuilder<&P, pauseCall, N> {
            self.call_builder(&pauseCall)
        }
        ///Creates a new call builder for the [`paused`] function.
        pub fn paused(&self) -> alloy_contract::SolCallBuilder<&P, pausedCall, N> {
            self.call_builder(&pausedCall)
        }
        ///Creates a new call builder for the [`register`] function.
        pub fn register(
            &self,
            document: alloy::sol_types::private::Bytes,
            proof: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, registerCall, N> {
            self.call_builder(&registerCall { document, proof })
        }
        ///Creates a new call builder for the [`renounceRole`] function.
        pub fn renounceRole(
            &self,
            role: alloy::sol_types::private::FixedBytes<32>,
            callerConfirmation: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, renounceRoleCall, N> {
            self.call_builder(&renounceRoleCall {
                role,
                callerConfirmation,
            })
        }
        ///Creates a new call builder for the [`revoke`] function.
        pub fn revoke(
            &self,
            signers_: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
        ) -> alloy_contract::SolCallBuilder<&P, revokeCall, N> {
            self.call_builder(&revokeCall { signers_ })
        }
        ///Creates a new call builder for the [`revokeRole`] function.
        pub fn revokeRole(
            &self,
            role: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, revokeRoleCall, N> {
            self.call_builder(&revokeRoleCall { role, account })
        }
        ///Creates a new call builder for the [`setMaxAge`] function.
        pub fn setMaxAge(
            &self,
            maxAgeMs_: u64,
        ) -> alloy_contract::SolCallBuilder<&P, setMaxAgeCall, N> {
            self.call_builder(&setMaxAgeCall { maxAgeMs_ })
        }
        ///Creates a new call builder for the [`signers`] function.
        pub fn signers(
            &self,
            signer: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, signersCall, N> {
            self.call_builder(&signersCall { signer })
        }
        ///Creates a new call builder for the [`supportsInterface`] function.
        pub fn supportsInterface(
            &self,
            interfaceId: alloy::sol_types::private::FixedBytes<4>,
        ) -> alloy_contract::SolCallBuilder<&P, supportsInterfaceCall, N> {
            self.call_builder(&supportsInterfaceCall { interfaceId })
        }
        ///Creates a new call builder for the [`unpause`] function.
        pub fn unpause(&self) -> alloy_contract::SolCallBuilder<&P, unpauseCall, N> {
            self.call_builder(&unpauseCall)
        }
    }
    /// Event filters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ZkvmTeeNitroValidatorRegistryInstance<P, N>
    {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
        ///Creates a new event filter for the [`MaxAgeSet`] event.
        pub fn MaxAgeSet_filter(&self) -> alloy_contract::Event<&P, MaxAgeSet, N> {
            self.event_filter::<MaxAgeSet>()
        }
        ///Creates a new event filter for the [`MeasurementAllowed`] event.
        pub fn MeasurementAllowed_filter(
            &self,
        ) -> alloy_contract::Event<&P, MeasurementAllowed, N> {
            self.event_filter::<MeasurementAllowed>()
        }
        ///Creates a new event filter for the [`MeasurementDisallowed`] event.
        pub fn MeasurementDisallowed_filter(
            &self,
        ) -> alloy_contract::Event<&P, MeasurementDisallowed, N> {
            self.event_filter::<MeasurementDisallowed>()
        }
        ///Creates a new event filter for the [`Paused`] event.
        pub fn Paused_filter(&self) -> alloy_contract::Event<&P, Paused, N> {
            self.event_filter::<Paused>()
        }
        ///Creates a new event filter for the [`RoleAdminChanged`] event.
        pub fn RoleAdminChanged_filter(&self) -> alloy_contract::Event<&P, RoleAdminChanged, N> {
            self.event_filter::<RoleAdminChanged>()
        }
        ///Creates a new event filter for the [`RoleGranted`] event.
        pub fn RoleGranted_filter(&self) -> alloy_contract::Event<&P, RoleGranted, N> {
            self.event_filter::<RoleGranted>()
        }
        ///Creates a new event filter for the [`RoleRevoked`] event.
        pub fn RoleRevoked_filter(&self) -> alloy_contract::Event<&P, RoleRevoked, N> {
            self.event_filter::<RoleRevoked>()
        }
        ///Creates a new event filter for the [`SignerRegistered`] event.
        pub fn SignerRegistered_filter(&self) -> alloy_contract::Event<&P, SignerRegistered, N> {
            self.event_filter::<SignerRegistered>()
        }
        ///Creates a new event filter for the [`SignerRevoked`] event.
        pub fn SignerRevoked_filter(&self) -> alloy_contract::Event<&P, SignerRevoked, N> {
            self.event_filter::<SignerRevoked>()
        }
        ///Creates a new event filter for the [`Unpaused`] event.
        pub fn Unpaused_filter(&self) -> alloy_contract::Event<&P, Unpaused, N> {
            self.event_filter::<Unpaused>()
        }
    }
}
