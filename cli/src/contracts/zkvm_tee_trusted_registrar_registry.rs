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

interface ZkvmTeeTrustedRegistrarRegistry {
    error AccessControlBadConfirmation();
    error AccessControlUnauthorizedAccount(address account, bytes32 neededRole);
    error AlreadyRegistered(address signer);
    error BindingMismatch();
    error EnforcedPause();
    error ExpectedPause();
    error Expired(uint64 expiresAtMs, uint256 nowMs);
    error InvalidMaxAge();
    error InvalidPcr();
    error InvalidProof();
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

    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_);

    function ACCEPTS_KMS_SEALED_KEYS() external view returns (bool);
    function DEFAULT_ADMIN_ROLE() external view returns (bytes32);
    function PAUSER_ROLE() external view returns (bytes32);
    function POLICY_ROLE() external view returns (bytes32);
    function REGISTRAR_ROLE() external view returns (bytes32);
    function REVOKER_ROLE() external view returns (bytes32);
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
    "name": "REGISTRAR_ROLE",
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
    "name": "InvalidProof",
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
pub mod ZkvmTeeTrustedRegistrarRegistry {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    /// The creation / init bytecode of the contract.
    ///
    /// ```text
    ///0x60a0346100f657601f6123a138819003918201601f19168301916001600160401b038311848410176100fa578084926060946040528339810103126100f6578051906001600160a01b03821682036100f65760208101516001600160401b03811691908290036100f657604001519182151583036100f6576100809061010e565b5080156100e757600280546001600160401b031916821790556040519081527f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f2390602090a16080526040516121e9908161019882396080518181816102370152610efa0152f35b63225d34a960e21b5f5260045ffd5b5f80fd5b634e487b7160e01b5f52604160045260245ffd5b6001600160a01b0381165f9081525f5160206123815f395f51905f52602052604090205460ff16610192576001600160a01b03165f8181525f5160206123815f395f51905f5260205260408120805460ff191660011790553391907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d8180a4600190565b505f9056fe6080806040526004361015610012575f80fd5b5f3560e01c90816301ffc9a7146118585750806305f203d91461170f5780631ed4237e1461162257806322985246146115e8578063248a9ca3146115be5780632f2ff15d1461158157806336568abe1461153d5780633f4ba83a146114d15780634f6c187d146113b35780635c975abb1461138e578063736c0d5b146113345780637c4acabf146112fa5780638456cb591461123257806391d14854146111ea578063a217fddf146111d0578063a3747fef146103d7578063bb630b0214610356578063d547741f14610312578063d8e48689146102ec578063e2ab418014610296578063e63ab1e91461025c578063e87fbc3114610220578063f68e9553146101e6578063fac263f3146101625763fb1bcd881461012f575f80fd5b3461015e57602036600319011261015e576004355f526001602052602060ff60405f2054166040519015158152f35b5f80fd5b3461015e57606036600319011261015e576004356001600160401b03811161015e5761019290369060040161196a565b6024356001600160401b03811161015e576101b190369060040161196a565b90604435906001600160401b03821161015e576020926101d86101de93369060040161196a565b916119cc565b604051908152f35b3461015e575f36600319011261015e5760206040517fe6ba9e534f164c29829dc96a0de4abe22e09246d4c38f49c1702343a562a4cb88152f35b3461015e575f36600319011261015e5760206040517f000000000000000000000000000000000000000000000000000000000000000015158152f35b3461015e575f36600319011261015e5760206040517fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a818152f35b3461015e57602036600319011261015e576004356102b2611a84565b805f52600160205260405f2060ff1981541690557f30a301c843b1e4b858e4782d5d816d9c11808c8851e37b731538c9984e5d3abd5f80a2005b3461015e575f36600319011261015e5760206001600160401b0360025416604051908152f35b3461015e57604036600319011261015e576103546004356103316118c1565b9061034f61034a825f525f602052600160405f20015490565b611af3565b611bf5565b005b3461015e57602036600319011261015e576004356001600160401b03811680910361015e57610383611a84565b80156103c8576020817f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23926001600160401b03196002541617600255604051908152a1005b63225d34a960e21b5f5260045ffd5b3461015e57604036600319011261015e576004356001600160401b03811161015e576104079036906004016118d7565b906024356001600160401b03811161015e576104279036906004016118d7565b9190506002549160ff8360401c166111c157335f9081527ffd81e4049593631837ca2562d26c7dce1252bf0b88703ec9f9c9d1a10bb24995602052604090205460ff161561118a5761117b5761047b611c75565b50614000831161116857821580159081611154575b501561114c5760ff60015b1660078101908181119081610ed4578286109081156110e5575b506110d157610ed4578160606104e66104d4878095816104de98611d27565b9891969087611b2b565b978185611d27565b929150036110bd5782036110a9576040519360e08501938585106001600160401b03861117611095576005946040525f86525f60208701525f60408701525f606087015261055a8760609260405161053e8582611904565b8436823760808a01525f60a08a01525f60c08a01528686611e2d565b9690910361108257946105758891875f9384925b8989611f4c565b90819015610bf7575090886105af610592826105a8958a8a611de3565b92916105a084979282611b2b565b908b8b611cc3565b3691611925565b602081519101207f8ce577cf664c36ba5130242bf5790c2675e9f4e6986a842b607821bee25372ee81145f1461064b5750505090600188511661063757886105ff9160018a51178a528787611de3565b92915015610623578896610617610575935b92611d77565b9291908098849261056e565b634ffc493f60e01b5f52600c60045260245ffd5b634ffc493f60e01b5f52601a60045260245ffd5b7f682a7e258d80bd2421d3103cbe71e3e3b82138116756b97b8256f061dc2f11fb81036106e75750505060028851166106375788966106176106cd7f501a3a7a4e0cf54b03f2488098bdd59bc1c2e8d741a300d6b25926d531733fef6106d56105a86106c58d8f998e8e8c60026105759e51179052611de3565b959082611b2b565b908d8d611cc3565b602081519101201460408c0152610611565b929893927f4ebf727c48eac2c66272456b06a885c5cc03e54d140f63b63b6fd10c1227958e810361078457505050600488511661063757886107319160048a51178a528787611e2d565b9791929097921580159061077c575b61076857610617610575936001600160401b0361075d8d9b611cdb565b1660608c0152610611565b634ffc493f60e01b5f52600d60045260245ffd5b508715610740565b7f61585f8bc67a4b6d5891a4639a074964ac66fc2241dc0b36c157dc101325367a819b999b9a9796989a959495145f14610937575050506008865116610637576107d989600593600889511789528a8a611e2d565b9491939094930361092357896107f78986838d9a975f9b8c94611f4c565b9081901561090857509061080c918b8b611e2d565b9491158015906108fd575b6108e95761082481611e1e565b948560208b0151166108d5578c61084a9160309760208d01511760208d01528d8d611d85565b919690036108c1578b988d968360038e951061087e575b5050866107f793926108738a93611d77565b9b8c94999699611f4c565b9350995090955060808a01519860038310156108ad5760059290921b9098015289968b948a91866107f7610861565b634e487b7160e01b5f52603260045260245ffd5b634ffc493f60e01b5f52601260045260245ffd5b634ffc493f60e01b5f52601160045260245ffd5b634ffc493f60e01b5f52601060045260245ffd5b506020811015610817565b90506106179199975061057594955099979995929195610611565b634ffc493f60e01b5f52600f60045260245ffd5b7f925cec779426f44d8d555e01d2683a3a765ce2fa7562ca7352aeb09dfc57ea6a819b999b9a98969795949a145f146109b357505050601088511661063757886109899160108a51178a528787611d85565b9291501561099f57889661061761057593610611565b634ffc493f60e01b5f52600e60045260245ffd5b7f8a8cb7aa1da17ada103546ae6b4e13ccc2fafa17adf5f93925e0a0a4e5681a6a819b9599989b9a94979a145f14610acc57505050602082511661063757610a068960049560208551178552878b611e2d565b98919590989503610ab857610a2289898c89985f998a94611f4c565b90819015610a8857506008861015610a74578a610a4091888c611d85565b915015610a605789898c610a2293610a588b9a611d77565b998a94611f4c565b634ffc493f60e01b5f52601560045260245ffd5b634ffc493f60e01b5f52601460045260245ffd5b93999697929850509315610aa457889661061761057593610611565b634ffc493f60e01b5f52601660045260245ffd5b634ffc493f60e01b5f52601360045260245ffd5b7fc7b28019ccfdbd30ffc65951d94bb85c9e2b8434111a000b5afd533ce65f57a4819b9899949a97959b145f14610b2c575050506040885116610637578896610617610b24896105759560408d51178d528a8a612197565b915050610611565b7f5e4ea5393e4327b3014bc32f2264336b0d1ee84a4cfd197c8ad7e1e16829a16a8103610b8b575050506080885116610637578896610617610b7a896105759560808d51178d528a8a612119565b919060c08d015260a08c0152610611565b7f7ab1577440dd7bedf920cb6de2f9fc6bf7ba98c78c85a3fa1f8311aac95e175903610bd9575050610100885116610637578896610617610b2489610575956101008d51178d528a8a612119565b6105759350610bf2601083610617938b8b9d969d611fac565b610611565b888486888d8b950361106e5760408401511561105a57600184511615611046576004845116156110325760088451161561101e5760108451161561100a57602084511615610ff657610c47611c75565b9360a08101519360c082015115610fe257610c63858885611cb7565b3560f81c9460808701958652601560c084015114610f6f575b5060078060208401511603610f5b5760608201516001600160401b03168652608082015151603081019190828111610ed457610ccb92610cbd918a87611cc3565b929060208901933691611925565b8252608083015160200151603081019290838111610ed457610d0093610cf2918b88611cc3565b939060408a01943691611925565b835260809390930151604001519260308401808511610ed457610d2b610d3691610d43968c89611cc3565b938a01933691611925565b82525191519051916119cc565b92835f52600160205260ff60405f20541615610f48575160ff1693600185141580610f3d575b610f2e5760a08101516001600160a01b0316948515610f1f5760021480610ef7575b610ee8576103e84202904282046103e81442151715610ed457516001600160401b031692818411610eb457610dca846001600160401b03809316611b38565b169081811015610e9e5750845f52600360205260405f20906001820190815460ff8160401c16610e80576001600160401b0316610e62577f6323f92c61a14077f3c42c97e7a22b5c1ad9a9febb1d7d0247e72d9b00c98222938660209994899794610e57946001600160401b031982541617905555604051938493845260408a85015260408401916119ac565b0390a3604051908152f35b6345ed80e960e01b5f9081526001600160a01b038816600452602490fd5b63b6fa8b8b60e01b5f9081526001600160a01b038916600452602490fd5b906324730def60e21b5f5260045260245260445ffd5b506001600160401b03836329d10d2360e21b5f521660045260245260445ffd5b634e487b7160e01b5f52601160045260245ffd5b6356dc1d3160e11b5f5260045ffd5b507f000000000000000000000000000000000000000000000000000000000000000015610d8b565b6322fa6de160e11b5f5260045ffd5b63438c487360e01b5f5260045ffd5b506002851415610d69565b83634dedfabb60e11b5f5260045260245ffd5b634ffc493f60e01b5f52601960045260245ffd5b6001810190818111610ed45760158101809111610ed457610f91918986611cc3565b6bffffffffffffffffffffffff1991359182169160148210610fbd575b5050811c60a087015287610c7c565b6bffffffffffffffffffffffff1960149290920360031b82901b161690508880610fae565b634ffc493f60e01b5f52601860045260245ffd5b634ffc493f60e01b5f52600b60045260245ffd5b634ffc493f60e01b5f52600a60045260245ffd5b634ffc493f60e01b5f52600960045260245ffd5b634ffc493f60e01b5f52600860045260245ffd5b634ffc493f60e01b5f52600760045260245ffd5b634ffc493f60e01b5f52600660045260245ffd5b634ffc493f60e01b5f52600560045260245ffd5b634ffc493f60e01b5f526004805260245ffd5b634e487b7160e01b5f52604160045260245ffd5b634ffc493f60e01b5f52600360045260245ffd5b634ffc493f60e01b5f52600260045260245ffd5b634ffc493f60e01b5f52600160045260245ffd5b9150506110f5825f928786611cc3565b6001600160c81b03199135918216916007821061112c575b50506001600160c81b031916660422250809c11560cd1b1415866104b5565b6001600160c81b031960079290920360031b82901b16169050868061110d565b60ff5f61049b565b90506108ad5760d2813560f81c1484610490565b634ffc493f60e01b5f525f60045260245ffd5b6309bde33960e01b5f5260045ffd5b63e2517d3f60e01b5f52336004527fe6ba9e534f164c29829dc96a0de4abe22e09246d4c38f49c1702343a562a4cb860245260445ffd5b63d93c066560e01b5f5260045ffd5b3461015e575f36600319011261015e5760206040515f8152f35b3461015e57604036600319011261015e576112036118c1565b6004355f525f60205260405f209060018060a01b03165f52602052602060ff60405f2054166040519015158152f35b3461015e575f36600319011261015e57335f9081527f21196f640a56a3757650b77423ad6ac17359e9031de033542cc6d80703b6b6fb602052604090205460ff16156112c35760025460ff8160401c166111c157600160401b9060ff60401b1916176002557f62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a2586020604051338152a1005b63e2517d3f60e01b5f52336004527fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a8160245260445ffd5b3461015e575f36600319011261015e5760206040517fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d98152f35b3461015e57602036600319011261015e576001600160a01b036113556118ab565b165f526003602052606060405f2060ff600182549201546040519283526001600160401b038116602084015260401c1615156040820152f35b3461015e575f36600319011261015e57602060ff60025460401c166040519015158152f35b3461015e57606036600319011261015e576004356001600160401b03811161015e576113e39036906004016118d7565b906024356001600160401b03811161015e576114039036906004016118d7565b9091604435906001600160401b03821161015e576020946114c661144c7f180372950f1a673010f4cbc57656d302558afda3b6317a5013809e0bb122dd129436906004016118d7565b611454611a84565b6114b861147b611465368789611925565b611470368b8d611925565b6101d8368688611925565b988998895f5260018c5260405f20600160ff198254161790556114ab60405198899860608a5260608a01916119ac565b918783038d8901526119ac565b9184830360408601526119ac565b0390a2604051908152f35b3461015e575f36600319011261015e576114e9611a84565b60025460ff8160401c161561152e5760ff60401b19166002557f5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa6020604051338152a1005b638dfc202b60e01b5f5260045ffd5b3461015e57604036600319011261015e576115566118c1565b336001600160a01b038216036115725761035490600435611bf5565b63334bd91960e11b5f5260045ffd5b3461015e57604036600319011261015e576103546004356115a06118c1565b906115b961034a825f525f602052600160405f20015490565b611b6d565b3461015e57602036600319011261015e5760206101de6004355f525f602052600160405f20015490565b3461015e575f36600319011261015e5760206040517f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd88152f35b3461015e57604036600319011261015e5761163b6118ab565b602435906001600160401b038216820361015e5760018060a01b03165f52600360205260405f206103e842024281046103e81442151715610ed45760209260025460ff8160401c161593846116fc575b846116e5575b846116cc575b50836116ab575b5050506040519015158152f35b6001600160401b03809394506116c2929116611b38565b161182808061169e565b909350545f526001845260ff60405f2054169285611697565b60018101546001600160401b031684109450611691565b600181015460401c60ff1615945061168b565b3461015e57602036600319011261015e576004356001600160401b03811161015e573660238201121561015e578060040135906001600160401b03821161015e576024810190602436918460051b01011161015e57335f9081527fd25440bfb1bf0b49fdbc9757f0bbb29879a44c997675660bcf59be5de7055f73602052604090205460ff1615611821575f5b8281106117a557005b6001906001600160a01b036117c36117be838787611988565b611998565b165f5260036020528160405f2001600160401b60ff60401b19825416179055818060a01b036117f66117be838787611988565b167f99a705a3c2c3339d0051f56b36a60fef91e30142c93353002617999f27aec4af5f80a20161179c565b63e2517d3f60e01b5f52336004527fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d960245260445ffd5b3461015e57602036600319011261015e576004359063ffffffff60e01b821680920361015e57602091637965db0b60e01b811490811561189a575b5015158152f35b6301ffc9a760e01b14905083611893565b600435906001600160a01b038216820361015e57565b602435906001600160a01b038216820361015e57565b9181601f8401121561015e578235916001600160401b03831161015e576020838186019501011161015e57565b90601f801991011681019081106001600160401b0382111761109557604052565b9291926001600160401b038211611095576040519161194e601f8201601f191660200184611904565b82948184528183011161015e578281602093845f960137010152565b9080601f8301121561015e5781602061198593359101611925565b90565b91908110156108ad5760051b0190565b356001600160a01b038116810361015e5790565b908060209392818452848401375f828201840152601f01601f1916010190565b916030835114801590611a78575b8015611a6c575b611a5d5760209182611a57926040805195869481808701997f9388d94a773ca017a66aad76dae2dd3bf775f44d2b75ef0bdd77007b7a1b0a658b528051918291018589015e8601908382015f8152815193849201905e0101905f8252805192839101825e015f815203601f198101835282611904565b51902090565b631bda008360e11b5f5260045ffd5b506030815114156119e1565b506030825114156119da565b335f9081527f9f02f9ff10b673579c549de5559a7228fb8ba7c3d801e6ce6192f2dca45f9f4d602052604090205460ff1615611abc57565b63e2517d3f60e01b5f52336004527f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd860245260445ffd5b5f8181526020818152604080832033845290915290205460ff1615611b155750565b63e2517d3f60e01b5f523360045260245260445ffd5b91908201809211610ed457565b611985916001600160401b0380611b5193169116611b2b565b6001600160401b038082109118026001600160401b0318611cdb565b5f818152602081815260408083206001600160a01b038616845290915290205460ff16611bef575f818152602081815260408083206001600160a01b0395909516808452949091528120805460ff19166001179055339291907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d9080a4600190565b50505f90565b5f818152602081815260408083206001600160a01b038616845290915290205460ff1615611bef575f818152602081815260408083206001600160a01b0395909516808452949091528120805460ff19169055339291907ff6391f5c32d9c69d2a47ea670b442974b53935d1edc7fd64eb21e047a839171b9080a4600190565b6040519060c082018281106001600160401b03821117611095576040525f60a08382815260606020820152606060408201526060808201528260808201520152565b908210156108ad570190565b9093929384831161015e57841161015e578101920390565b6001600160401b038111611cf5576001600160401b031690565b6306dfcc6560e41b5f52604060045260245260445ffd5b5f19810191908211610ed457565b91908203918211610ed457565b91809391611d3493611d85565b9390919391611d44819486611d1a565b906018811015611d5c575060ff60015b16036110d157565b6101001115611d6e5760ff6002611d54565b60ff6003611d54565b5f198114610ed45760010190565b9183949391611d9393611e2d565b9081939293946002829503611dcf5782611dac91611d1a565b8111611dbb5761198591611b2b565b634ffc493f60e01b5f52602060045260245ffd5b634ffc493f60e01b5f52601e60045260245ffd5b9183949391611df193611e2d565b9081939293946003829503611e0a5782611dac91611d1a565b634ffc493f60e01b5f52601f60045260245ffd5b60ff8111610ed4576001901b90565b9290939181811015611f3857611e44818686611cb7565b3594601f8660fd1c9660f81c1660018301809311610ed4578260188210611f2e5750601f811480611f1a575b611f0f57601b8111611efb576017198101908111610ed45782611e95611e9b92611e1e565b94611d1a565b8311611ee757935f945f915b848310611ebb575050509061198591611b2b565b909195600190611ed5611ece8987611b2b565b8585611cb7565b3560f81c9060081b1796019190611ea7565b634ffc493f60e01b5f52601d60045260245ffd5b634ffc493f60e01b5f52601c60045260245ffd5b50509250505f199190565b506004871480611e70575060058714611e70565b9095509392505050565b634ffc493f60e01b5f52601b60045260245ffd5b9390929195945f198203611fa3575050841015611f8f5783611f709160ff93611cb7565b3560f81c14611f7f5760019190565b60018201809211610ed4575f9190565b634ffc493f60e01b5f52602160045260245ffd5b10949392505050565b929182611fbd919592958686611e2d565b9490949560028314801561210f575b15612002575050505082611fdf91611d1a565b8111611fee5761198591611b2b565b634ffc493f60e01b5f52602060045260245ffd5b9092946004839593989798148015612105575b80156120fb575b612029575b505050505050565b859793959691929496156120e75760059661206191600682036120db57506001929394959791905b83895f94859314985b888b611f4c565b908190156120c6575094809493929161208789978861207f8d611d0c565b91888c611fac565b916120a9575b9161209a61206193611d77565b9291908094959697849261205a565b906120c090876120b88c611d0c565b91878b611fac565b9061208d565b985050505093505050505f8080808080612021565b92939495979190612051565b634ffc493f60e01b5f52602260045260245ffd5b506006851461201c565b5060058514612015565b5060038314611fcc565b9291908282108061217f575b6121685761213293611d85565b9192909190821583811561215c575b5061214857565b634ffc493f60e01b5f52601760045260245ffd5b6102009150115f612141565b508092506001915001809111610ed4575f915f9190565b5060f661218d838387611cb7565b3560f81c14612125565b929190828210806121d1575b612168576121b093611d85565b919290919082158381156121c5575061214857565b6104009150115f612141565b5060f66121df838387611cb7565b3560f81c146121a356ad3228b676f7d3cd4284a5443f17f1962b36e491b30a40b2405849e597ba5fb5
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\xA04a\0\xF6W`\x1Fa#\xA18\x81\x90\x03\x91\x82\x01`\x1F\x19\x16\x83\x01\x91`\x01`\x01`@\x1B\x03\x83\x11\x84\x84\x10\x17a\0\xFAW\x80\x84\x92``\x94`@R\x839\x81\x01\x03\x12a\0\xF6W\x80Q\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\0\xF6W` \x81\x01Q`\x01`\x01`@\x1B\x03\x81\x16\x91\x90\x82\x90\x03a\0\xF6W`@\x01Q\x91\x82\x15\x15\x83\x03a\0\xF6Wa\0\x80\x90a\x01\x0EV[P\x80\x15a\0\xE7W`\x02\x80T`\x01`\x01`@\x1B\x03\x19\x16\x82\x17\x90U`@Q\x90\x81R\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x90` \x90\xA1`\x80R`@Qa!\xE9\x90\x81a\x01\x98\x829`\x80Q\x81\x81\x81a\x027\x01Ra\x0E\xFA\x01R\xF3[c\"]4\xA9`\xE2\x1B_R`\x04_\xFD[_\x80\xFD[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[`\x01`\x01`\xA0\x1B\x03\x81\x16_\x90\x81R_Q` a#\x81_9_Q\x90_R` R`@\x90 T`\xFF\x16a\x01\x92W`\x01`\x01`\xA0\x1B\x03\x16_\x81\x81R_Q` a#\x81_9_Q\x90_R` R`@\x81 \x80T`\xFF\x19\x16`\x01\x17\x90U3\x91\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r\x81\x80\xA4`\x01\x90V[P_\x90V\xFE`\x80\x80`@R`\x046\x10\x15a\0\x12W_\x80\xFD[_5`\xE0\x1C\x90\x81c\x01\xFF\xC9\xA7\x14a\x18XWP\x80c\x05\xF2\x03\xD9\x14a\x17\x0FW\x80c\x1E\xD4#~\x14a\x16\"W\x80c\"\x98RF\x14a\x15\xE8W\x80c$\x8A\x9C\xA3\x14a\x15\xBEW\x80c//\xF1]\x14a\x15\x81W\x80c6V\x8A\xBE\x14a\x15=W\x80c?K\xA8:\x14a\x14\xD1W\x80cOl\x18}\x14a\x13\xB3W\x80c\\\x97Z\xBB\x14a\x13\x8EW\x80csl\r[\x14a\x134W\x80c|J\xCA\xBF\x14a\x12\xFAW\x80c\x84V\xCBY\x14a\x122W\x80c\x91\xD1HT\x14a\x11\xEAW\x80c\xA2\x17\xFD\xDF\x14a\x11\xD0W\x80c\xA3t\x7F\xEF\x14a\x03\xD7W\x80c\xBBc\x0B\x02\x14a\x03VW\x80c\xD5Gt\x1F\x14a\x03\x12W\x80c\xD8\xE4\x86\x89\x14a\x02\xECW\x80c\xE2\xABA\x80\x14a\x02\x96W\x80c\xE6:\xB1\xE9\x14a\x02\\W\x80c\xE8\x7F\xBC1\x14a\x02 W\x80c\xF6\x8E\x95S\x14a\x01\xE6W\x80c\xFA\xC2c\xF3\x14a\x01bWc\xFB\x1B\xCD\x88\x14a\x01/W_\x80\xFD[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045_R`\x01` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[_\x80\xFD[4a\x01^W``6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x01\x92\x906\x90`\x04\x01a\x19jV[`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x01\xB1\x906\x90`\x04\x01a\x19jV[\x90`D5\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W` \x92a\x01\xD8a\x01\xDE\x936\x90`\x04\x01a\x19jV[\x91a\x19\xCCV[`@Q\x90\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xE6\xBA\x9ESO\x16L)\x82\x9D\xC9j\r\xE4\xAB\xE2.\t$mL8\xF4\x9C\x17\x024:V*L\xB8\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15\x15\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81\x81R\xF3[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045a\x02\xB2a\x1A\x84V[\x80_R`\x01` R`@_ `\xFF\x19\x81T\x16\x90U\x7F0\xA3\x01\xC8C\xB1\xE4\xB8X\xE4x-]\x81m\x9C\x11\x80\x8C\x88Q\xE3{s\x158\xC9\x98N]:\xBD_\x80\xA2\0[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `\x01`\x01`@\x1B\x03`\x02T\x16`@Q\x90\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x03T`\x045a\x031a\x18\xC1V[\x90a\x03Oa\x03J\x82_R_` R`\x01`@_ \x01T\x90V[a\x1A\xF3V[a\x1B\xF5V[\0[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x16\x80\x91\x03a\x01^Wa\x03\x83a\x1A\x84V[\x80\x15a\x03\xC8W` \x81\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x92`\x01`\x01`@\x1B\x03\x19`\x02T\x16\x17`\x02U`@Q\x90\x81R\xA1\0[c\"]4\xA9`\xE2\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x04\x07\x906\x90`\x04\x01a\x18\xD7V[\x90`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x04'\x906\x90`\x04\x01a\x18\xD7V[\x91\x90P`\x02T\x91`\xFF\x83`@\x1C\x16a\x11\xC1W3_\x90\x81R\x7F\xFD\x81\xE4\x04\x95\x93c\x187\xCA%b\xD2l}\xCE\x12R\xBF\x0B\x88p>\xC9\xF9\xC9\xD1\xA1\x0B\xB2I\x95` R`@\x90 T`\xFF\x16\x15a\x11\x8AWa\x11{Wa\x04{a\x1CuV[Pa@\0\x83\x11a\x11hW\x82\x15\x80\x15\x90\x81a\x11TW[P\x15a\x11LW`\xFF`\x01[\x16`\x07\x81\x01\x90\x81\x81\x11\x90\x81a\x0E\xD4W\x82\x86\x10\x90\x81\x15a\x10\xE5W[Pa\x10\xD1Wa\x0E\xD4W\x81``a\x04\xE6a\x04\xD4\x87\x80\x95\x81a\x04\xDE\x98a\x1D'V[\x98\x91\x96\x90\x87a\x1B+V[\x97\x81\x85a\x1D'V[\x92\x91P\x03a\x10\xBDW\x82\x03a\x10\xA9W`@Q\x93`\xE0\x85\x01\x93\x85\x85\x10`\x01`\x01`@\x1B\x03\x86\x11\x17a\x10\x95W`\x05\x94`@R_\x86R_` \x87\x01R_`@\x87\x01R_``\x87\x01Ra\x05Z\x87``\x92`@Qa\x05>\x85\x82a\x19\x04V[\x846\x827`\x80\x8A\x01R_`\xA0\x8A\x01R_`\xC0\x8A\x01R\x86\x86a\x1E-V[\x96\x90\x91\x03a\x10\x82W\x94a\x05u\x88\x91\x87_\x93\x84\x92[\x89\x89a\x1FLV[\x90\x81\x90\x15a\x0B\xF7WP\x90\x88a\x05\xAFa\x05\x92\x82a\x05\xA8\x95\x8A\x8Aa\x1D\xE3V[\x92\x91a\x05\xA0\x84\x97\x92\x82a\x1B+V[\x90\x8B\x8Ba\x1C\xC3V[6\x91a\x19%V[` \x81Q\x91\x01 \x7F\x8C\xE5w\xCFfL6\xBAQ0$+\xF5y\x0C&u\xE9\xF4\xE6\x98j\x84+`x!\xBE\xE2Sr\xEE\x81\x14_\x14a\x06KWPPP\x90`\x01\x88Q\x16a\x067W\x88a\x05\xFF\x91`\x01\x8AQ\x17\x8AR\x87\x87a\x1D\xE3V[\x92\x91P\x15a\x06#W\x88\x96a\x06\x17a\x05u\x93[\x92a\x1DwV[\x92\x91\x90\x80\x98\x84\x92a\x05nV[cO\xFCI?`\xE0\x1B_R`\x0C`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1A`\x04R`$_\xFD[\x7Fh*~%\x8D\x80\xBD$!\xD3\x10<\xBEq\xE3\xE3\xB8!8\x11gV\xB9{\x82V\xF0a\xDC/\x11\xFB\x81\x03a\x06\xE7WPPP`\x02\x88Q\x16a\x067W\x88\x96a\x06\x17a\x06\xCD\x7FP\x1A:zN\x0C\xF5K\x03\xF2H\x80\x98\xBD\xD5\x9B\xC1\xC2\xE8\xD7A\xA3\0\xD6\xB2Y&\xD51s?\xEFa\x06\xD5a\x05\xA8a\x06\xC5\x8D\x8F\x99\x8E\x8E\x8C`\x02a\x05u\x9EQ\x17\x90Ra\x1D\xE3V[\x95\x90\x82a\x1B+V[\x90\x8D\x8Da\x1C\xC3V[` \x81Q\x91\x01 \x14`@\x8C\x01Ra\x06\x11V[\x92\x98\x93\x92\x7FN\xBFr|H\xEA\xC2\xC6brEk\x06\xA8\x85\xC5\xCC\x03\xE5M\x14\x0Fc\xB6;o\xD1\x0C\x12'\x95\x8E\x81\x03a\x07\x84WPPP`\x04\x88Q\x16a\x067W\x88a\x071\x91`\x04\x8AQ\x17\x8AR\x87\x87a\x1E-V[\x97\x91\x92\x90\x97\x92\x15\x80\x15\x90a\x07|W[a\x07hWa\x06\x17a\x05u\x93`\x01`\x01`@\x1B\x03a\x07]\x8D\x9Ba\x1C\xDBV[\x16``\x8C\x01Ra\x06\x11V[cO\xFCI?`\xE0\x1B_R`\r`\x04R`$_\xFD[P\x87\x15a\x07@V[\x7FaX_\x8B\xC6zKmX\x91\xA4c\x9A\x07Id\xACf\xFC\"A\xDC\x0B6\xC1W\xDC\x10\x13%6z\x81\x9B\x99\x9B\x9A\x97\x96\x98\x9A\x95\x94\x95\x14_\x14a\t7WPPP`\x08\x86Q\x16a\x067Wa\x07\xD9\x89`\x05\x93`\x08\x89Q\x17\x89R\x8A\x8Aa\x1E-V[\x94\x91\x93\x90\x94\x93\x03a\t#W\x89a\x07\xF7\x89\x86\x83\x8D\x9A\x97_\x9B\x8C\x94a\x1FLV[\x90\x81\x90\x15a\t\x08WP\x90a\x08\x0C\x91\x8B\x8Ba\x1E-V[\x94\x91\x15\x80\x15\x90a\x08\xFDW[a\x08\xE9Wa\x08$\x81a\x1E\x1EV[\x94\x85` \x8B\x01Q\x16a\x08\xD5W\x8Ca\x08J\x91`0\x97` \x8D\x01Q\x17` \x8D\x01R\x8D\x8Da\x1D\x85V[\x91\x96\x90\x03a\x08\xC1W\x8B\x98\x8D\x96\x83`\x03\x8E\x95\x10a\x08~W[PP\x86a\x07\xF7\x93\x92a\x08s\x8A\x93a\x1DwV[\x9B\x8C\x94\x99\x96\x99a\x1FLV[\x93P\x99P\x90\x95P`\x80\x8A\x01Q\x98`\x03\x83\x10\x15a\x08\xADW`\x05\x92\x90\x92\x1B\x90\x98\x01R\x89\x96\x8B\x94\x8A\x91\x86a\x07\xF7a\x08aV[cNH{q`\xE0\x1B_R`2`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x12`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x11`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x10`\x04R`$_\xFD[P` \x81\x10\x15a\x08\x17V[\x90Pa\x06\x17\x91\x99\x97Pa\x05u\x94\x95P\x99\x97\x99\x95\x92\x91\x95a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x0F`\x04R`$_\xFD[\x7F\x92\\\xECw\x94&\xF4M\x8DU^\x01\xD2h::v\\\xE2\xFAub\xCAsR\xAE\xB0\x9D\xFCW\xEAj\x81\x9B\x99\x9B\x9A\x98\x96\x97\x95\x94\x9A\x14_\x14a\t\xB3WPPP`\x10\x88Q\x16a\x067W\x88a\t\x89\x91`\x10\x8AQ\x17\x8AR\x87\x87a\x1D\x85V[\x92\x91P\x15a\t\x9FW\x88\x96a\x06\x17a\x05u\x93a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x0E`\x04R`$_\xFD[\x7F\x8A\x8C\xB7\xAA\x1D\xA1z\xDA\x105F\xAEkN\x13\xCC\xC2\xFA\xFA\x17\xAD\xF5\xF99%\xE0\xA0\xA4\xE5h\x1Aj\x81\x9B\x95\x99\x98\x9B\x9A\x94\x97\x9A\x14_\x14a\n\xCCWPPP` \x82Q\x16a\x067Wa\n\x06\x89`\x04\x95` \x85Q\x17\x85R\x87\x8Ba\x1E-V[\x98\x91\x95\x90\x98\x95\x03a\n\xB8Wa\n\"\x89\x89\x8C\x89\x98_\x99\x8A\x94a\x1FLV[\x90\x81\x90\x15a\n\x88WP`\x08\x86\x10\x15a\ntW\x8Aa\n@\x91\x88\x8Ca\x1D\x85V[\x91P\x15a\n`W\x89\x89\x8Ca\n\"\x93a\nX\x8B\x9Aa\x1DwV[\x99\x8A\x94a\x1FLV[cO\xFCI?`\xE0\x1B_R`\x15`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x14`\x04R`$_\xFD[\x93\x99\x96\x97\x92\x98PP\x93\x15a\n\xA4W\x88\x96a\x06\x17a\x05u\x93a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x16`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x13`\x04R`$_\xFD[\x7F\xC7\xB2\x80\x19\xCC\xFD\xBD0\xFF\xC6YQ\xD9K\xB8\\\x9E+\x844\x11\x1A\0\x0BZ\xFDS<\xE6_W\xA4\x81\x9B\x98\x99\x94\x9A\x97\x95\x9B\x14_\x14a\x0B,WPPP`@\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0B$\x89a\x05u\x95`@\x8DQ\x17\x8DR\x8A\x8Aa!\x97V[\x91PPa\x06\x11V[\x7F^N\xA59>C'\xB3\x01K\xC3/\"d3k\r\x1E\xE8JL\xFD\x19|\x8A\xD7\xE1\xE1h)\xA1j\x81\x03a\x0B\x8BWPPP`\x80\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0Bz\x89a\x05u\x95`\x80\x8DQ\x17\x8DR\x8A\x8Aa!\x19V[\x91\x90`\xC0\x8D\x01R`\xA0\x8C\x01Ra\x06\x11V[\x7Fz\xB1Wt@\xDD{\xED\xF9 \xCBm\xE2\xF9\xFCk\xF7\xBA\x98\xC7\x8C\x85\xA3\xFA\x1F\x83\x11\xAA\xC9^\x17Y\x03a\x0B\xD9WPPa\x01\0\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0B$\x89a\x05u\x95a\x01\0\x8DQ\x17\x8DR\x8A\x8Aa!\x19V[a\x05u\x93Pa\x0B\xF2`\x10\x83a\x06\x17\x93\x8B\x8B\x9D\x96\x9Da\x1F\xACV[a\x06\x11V[\x88\x84\x86\x88\x8D\x8B\x95\x03a\x10nW`@\x84\x01Q\x15a\x10ZW`\x01\x84Q\x16\x15a\x10FW`\x04\x84Q\x16\x15a\x102W`\x08\x84Q\x16\x15a\x10\x1EW`\x10\x84Q\x16\x15a\x10\nW` \x84Q\x16\x15a\x0F\xF6Wa\x0CGa\x1CuV[\x93`\xA0\x81\x01Q\x93`\xC0\x82\x01Q\x15a\x0F\xE2Wa\x0Cc\x85\x88\x85a\x1C\xB7V[5`\xF8\x1C\x94`\x80\x87\x01\x95\x86R`\x15`\xC0\x84\x01Q\x14a\x0FoW[P`\x07\x80` \x84\x01Q\x16\x03a\x0F[W``\x82\x01Q`\x01`\x01`@\x1B\x03\x16\x86R`\x80\x82\x01QQ`0\x81\x01\x91\x90\x82\x81\x11a\x0E\xD4Wa\x0C\xCB\x92a\x0C\xBD\x91\x8A\x87a\x1C\xC3V[\x92\x90` \x89\x01\x936\x91a\x19%V[\x82R`\x80\x83\x01Q` \x01Q`0\x81\x01\x92\x90\x83\x81\x11a\x0E\xD4Wa\r\0\x93a\x0C\xF2\x91\x8B\x88a\x1C\xC3V[\x93\x90`@\x8A\x01\x946\x91a\x19%V[\x83R`\x80\x93\x90\x93\x01Q`@\x01Q\x92`0\x84\x01\x80\x85\x11a\x0E\xD4Wa\r+a\r6\x91a\rC\x96\x8C\x89a\x1C\xC3V[\x93\x8A\x01\x936\x91a\x19%V[\x82RQ\x91Q\x90Q\x91a\x19\xCCV[\x92\x83_R`\x01` R`\xFF`@_ T\x16\x15a\x0FHWQ`\xFF\x16\x93`\x01\x85\x14\x15\x80a\x0F=W[a\x0F.W`\xA0\x81\x01Q`\x01`\x01`\xA0\x1B\x03\x16\x94\x85\x15a\x0F\x1FW`\x02\x14\x80a\x0E\xF7W[a\x0E\xE8Wa\x03\xE8B\x02\x90B\x82\x04a\x03\xE8\x14B\x15\x17\x15a\x0E\xD4WQ`\x01`\x01`@\x1B\x03\x16\x92\x81\x84\x11a\x0E\xB4Wa\r\xCA\x84`\x01`\x01`@\x1B\x03\x80\x93\x16a\x1B8V[\x16\x90\x81\x81\x10\x15a\x0E\x9EWP\x84_R`\x03` R`@_ \x90`\x01\x82\x01\x90\x81T`\xFF\x81`@\x1C\x16a\x0E\x80W`\x01`\x01`@\x1B\x03\x16a\x0EbW\x7Fc#\xF9,a\xA1@w\xF3\xC4,\x97\xE7\xA2+\\\x1A\xD9\xA9\xFE\xBB\x1D}\x02G\xE7-\x9B\0\xC9\x82\"\x93\x86` \x99\x94\x89\x97\x94a\x0EW\x94`\x01`\x01`@\x1B\x03\x19\x82T\x16\x17\x90UU`@Q\x93\x84\x93\x84R`@\x8A\x85\x01R`@\x84\x01\x91a\x19\xACV[\x03\x90\xA3`@Q\x90\x81R\xF3[cE\xED\x80\xE9`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x88\x16`\x04R`$\x90\xFD[c\xB6\xFA\x8B\x8B`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x89\x16`\x04R`$\x90\xFD[\x90c$s\r\xEF`\xE2\x1B_R`\x04R`$R`D_\xFD[P`\x01`\x01`@\x1B\x03\x83c)\xD1\r#`\xE2\x1B_R\x16`\x04R`$R`D_\xFD[cNH{q`\xE0\x1B_R`\x11`\x04R`$_\xFD[cV\xDC\x1D1`\xE1\x1B_R`\x04_\xFD[P\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15a\r\x8BV[c\"\xFAm\xE1`\xE1\x1B_R`\x04_\xFD[cC\x8CHs`\xE0\x1B_R`\x04_\xFD[P`\x02\x85\x14\x15a\riV[\x83cM\xED\xFA\xBB`\xE1\x1B_R`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x19`\x04R`$_\xFD[`\x01\x81\x01\x90\x81\x81\x11a\x0E\xD4W`\x15\x81\x01\x80\x91\x11a\x0E\xD4Wa\x0F\x91\x91\x89\x86a\x1C\xC3V[k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19\x915\x91\x82\x16\x91`\x14\x82\x10a\x0F\xBDW[PP\x81\x1C`\xA0\x87\x01R\x87a\x0C|V[k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19`\x14\x92\x90\x92\x03`\x03\x1B\x82\x90\x1B\x16\x16\x90P\x88\x80a\x0F\xAEV[cO\xFCI?`\xE0\x1B_R`\x18`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x0B`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\n`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\t`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x08`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x07`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x06`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x05`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x04\x80R`$_\xFD[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x03`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x02`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x01`\x04R`$_\xFD[\x91PPa\x10\xF5\x82_\x92\x87\x86a\x1C\xC3V[`\x01`\x01`\xC8\x1B\x03\x19\x915\x91\x82\x16\x91`\x07\x82\x10a\x11,W[PP`\x01`\x01`\xC8\x1B\x03\x19\x16f\x04\"%\x08\t\xC1\x15`\xCD\x1B\x14\x15\x86a\x04\xB5V[`\x01`\x01`\xC8\x1B\x03\x19`\x07\x92\x90\x92\x03`\x03\x1B\x82\x90\x1B\x16\x16\x90P\x86\x80a\x11\rV[`\xFF_a\x04\x9BV[\x90Pa\x08\xADW`\xD2\x815`\xF8\x1C\x14\x84a\x04\x90V[cO\xFCI?`\xE0\x1B_R_`\x04R`$_\xFD[c\t\xBD\xE39`\xE0\x1B_R`\x04_\xFD[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xE6\xBA\x9ESO\x16L)\x82\x9D\xC9j\r\xE4\xAB\xE2.\t$mL8\xF4\x9C\x17\x024:V*L\xB8`$R`D_\xFD[c\xD9<\x06e`\xE0\x1B_R`\x04_\xFD[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q_\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x12\x03a\x18\xC1V[`\x045_R_` R`@_ \x90`\x01\x80`\xA0\x1B\x03\x16_R` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W3_\x90\x81R\x7F!\x19od\nV\xA3uvP\xB7t#\xADj\xC1sY\xE9\x03\x1D\xE03T,\xC6\xD8\x07\x03\xB6\xB6\xFB` R`@\x90 T`\xFF\x16\x15a\x12\xC3W`\x02T`\xFF\x81`@\x1C\x16a\x11\xC1W`\x01`@\x1B\x90`\xFF`@\x1B\x19\x16\x17`\x02U\x7Fb\xE7\x8C\xEA\x01\xBE\xE3 \xCDNB\x02p\xB5\xEAt\0\r\x11\xB0\xC9\xF7GT\xEB\xDB\xFCTK\x05\xA2X` `@Q3\x81R\xA1\0[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81`$R`D_\xFD[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9\x81R\xF3[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x01`\x01`\xA0\x1B\x03a\x13Ua\x18\xABV[\x16_R`\x03` R```@_ `\xFF`\x01\x82T\x92\x01T`@Q\x92\x83R`\x01`\x01`@\x1B\x03\x81\x16` \x84\x01R`@\x1C\x16\x15\x15`@\x82\x01R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `\xFF`\x02T`@\x1C\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01^W``6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x13\xE3\x906\x90`\x04\x01a\x18\xD7V[\x90`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x14\x03\x906\x90`\x04\x01a\x18\xD7V[\x90\x91`D5\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W` \x94a\x14\xC6a\x14L\x7F\x18\x03r\x95\x0F\x1Ag0\x10\xF4\xCB\xC5vV\xD3\x02U\x8A\xFD\xA3\xB61zP\x13\x80\x9E\x0B\xB1\"\xDD\x12\x946\x90`\x04\x01a\x18\xD7V[a\x14Ta\x1A\x84V[a\x14\xB8a\x14{a\x14e6\x87\x89a\x19%V[a\x14p6\x8B\x8Da\x19%V[a\x01\xD86\x86\x88a\x19%V[\x98\x89\x98\x89_R`\x01\x8CR`@_ `\x01`\xFF\x19\x82T\x16\x17\x90Ua\x14\xAB`@Q\x98\x89\x98``\x8AR``\x8A\x01\x91a\x19\xACV[\x91\x87\x83\x03\x8D\x89\x01Ra\x19\xACV[\x91\x84\x83\x03`@\x86\x01Ra\x19\xACV[\x03\x90\xA2`@Q\x90\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^Wa\x14\xE9a\x1A\x84V[`\x02T`\xFF\x81`@\x1C\x16\x15a\x15.W`\xFF`@\x1B\x19\x16`\x02U\x7F]\xB9\xEE\nI[\xF2\xE6\xFF\x9C\x91\xA7\x83L\x1B\xA4\xFD\xD2D\xA5\xE8\xAANS{\xD3\x8A\xEA\xE4\xB0s\xAA` `@Q3\x81R\xA1\0[c\x8D\xFC +`\xE0\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x15Va\x18\xC1V[3`\x01`\x01`\xA0\x1B\x03\x82\x16\x03a\x15rWa\x03T\x90`\x045a\x1B\xF5V[c3K\xD9\x19`\xE1\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x03T`\x045a\x15\xA0a\x18\xC1V[\x90a\x15\xB9a\x03J\x82_R_` R`\x01`@_ \x01T\x90V[a\x1BmV[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W` a\x01\xDE`\x045_R_` R`\x01`@_ \x01T\x90V[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x16;a\x18\xABV[`$5\x90`\x01`\x01`@\x1B\x03\x82\x16\x82\x03a\x01^W`\x01\x80`\xA0\x1B\x03\x16_R`\x03` R`@_ a\x03\xE8B\x02B\x81\x04a\x03\xE8\x14B\x15\x17\x15a\x0E\xD4W` \x92`\x02T`\xFF\x81`@\x1C\x16\x15\x93\x84a\x16\xFCW[\x84a\x16\xE5W[\x84a\x16\xCCW[P\x83a\x16\xABW[PPP`@Q\x90\x15\x15\x81R\xF3[`\x01`\x01`@\x1B\x03\x80\x93\x94Pa\x16\xC2\x92\x91\x16a\x1B8V[\x16\x11\x82\x80\x80a\x16\x9EV[\x90\x93PT_R`\x01\x84R`\xFF`@_ T\x16\x92\x85a\x16\x97V[`\x01\x81\x01T`\x01`\x01`@\x1B\x03\x16\x84\x10\x94Pa\x16\x91V[`\x01\x81\x01T`@\x1C`\xFF\x16\x15\x94Pa\x16\x8BV[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^W6`#\x82\x01\x12\x15a\x01^W\x80`\x04\x015\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W`$\x81\x01\x90`$6\x91\x84`\x05\x1B\x01\x01\x11a\x01^W3_\x90\x81R\x7F\xD2T@\xBF\xB1\xBF\x0BI\xFD\xBC\x97W\xF0\xBB\xB2\x98y\xA4L\x99vuf\x0B\xCFY\xBE]\xE7\x05_s` R`@\x90 T`\xFF\x16\x15a\x18!W_[\x82\x81\x10a\x17\xA5W\0[`\x01\x90`\x01`\x01`\xA0\x1B\x03a\x17\xC3a\x17\xBE\x83\x87\x87a\x19\x88V[a\x19\x98V[\x16_R`\x03` R\x81`@_ \x01`\x01`@\x1B`\xFF`@\x1B\x19\x82T\x16\x17\x90U\x81\x80`\xA0\x1B\x03a\x17\xF6a\x17\xBE\x83\x87\x87a\x19\x88V[\x16\x7F\x99\xA7\x05\xA3\xC2\xC33\x9D\0Q\xF5k6\xA6\x0F\xEF\x91\xE3\x01B\xC93S\0&\x17\x99\x9F'\xAE\xC4\xAF_\x80\xA2\x01a\x17\x9CV[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9`$R`D_\xFD[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045\x90c\xFF\xFF\xFF\xFF`\xE0\x1B\x82\x16\x80\x92\x03a\x01^W` \x91cye\xDB\x0B`\xE0\x1B\x81\x14\x90\x81\x15a\x18\x9AW[P\x15\x15\x81R\xF3[c\x01\xFF\xC9\xA7`\xE0\x1B\x14\x90P\x83a\x18\x93V[`\x045\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01^WV[`$5\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01^WV[\x91\x81`\x1F\x84\x01\x12\x15a\x01^W\x825\x91`\x01`\x01`@\x1B\x03\x83\x11a\x01^W` \x83\x81\x86\x01\x95\x01\x01\x11a\x01^WV[\x90`\x1F\x80\x19\x91\x01\x16\x81\x01\x90\x81\x10`\x01`\x01`@\x1B\x03\x82\x11\x17a\x10\x95W`@RV[\x92\x91\x92`\x01`\x01`@\x1B\x03\x82\x11a\x10\x95W`@Q\x91a\x19N`\x1F\x82\x01`\x1F\x19\x16` \x01\x84a\x19\x04V[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01^W\x82\x81` \x93\x84_\x96\x017\x01\x01RV[\x90\x80`\x1F\x83\x01\x12\x15a\x01^W\x81` a\x19\x85\x935\x91\x01a\x19%V[\x90V[\x91\x90\x81\x10\x15a\x08\xADW`\x05\x1B\x01\x90V[5`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01^W\x90V[\x90\x80` \x93\x92\x81\x84R\x84\x84\x017_\x82\x82\x01\x84\x01R`\x1F\x01`\x1F\x19\x16\x01\x01\x90V[\x91`0\x83Q\x14\x80\x15\x90a\x1AxW[\x80\x15a\x1AlW[a\x1A]W` \x91\x82a\x1AW\x92`@\x80Q\x95\x86\x94\x81\x80\x87\x01\x99\x7F\x93\x88\xD9Jw<\xA0\x17\xA6j\xADv\xDA\xE2\xDD;\xF7u\xF4M+u\xEF\x0B\xDDw\0{z\x1B\ne\x8BR\x80Q\x91\x82\x91\x01\x85\x89\x01^\x86\x01\x90\x83\x82\x01_\x81R\x81Q\x93\x84\x92\x01\x90^\x01\x01\x90_\x82R\x80Q\x92\x83\x91\x01\x82^\x01_\x81R\x03`\x1F\x19\x81\x01\x83R\x82a\x19\x04V[Q\x90 \x90V[c\x1B\xDA\0\x83`\xE1\x1B_R`\x04_\xFD[P`0\x81Q\x14\x15a\x19\xE1V[P`0\x82Q\x14\x15a\x19\xDAV[3_\x90\x81R\x7F\x9F\x02\xF9\xFF\x10\xB6sW\x9CT\x9D\xE5U\x9Ar(\xFB\x8B\xA7\xC3\xD8\x01\xE6\xCEa\x92\xF2\xDC\xA4_\x9FM` R`@\x90 T`\xFF\x16\x15a\x1A\xBCWV[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8`$R`D_\xFD[_\x81\x81R` \x81\x81R`@\x80\x83 3\x84R\x90\x91R\x90 T`\xFF\x16\x15a\x1B\x15WPV[c\xE2Q}?`\xE0\x1B_R3`\x04R`$R`D_\xFD[\x91\x90\x82\x01\x80\x92\x11a\x0E\xD4WV[a\x19\x85\x91`\x01`\x01`@\x1B\x03\x80a\x1BQ\x93\x16\x91\x16a\x1B+V[`\x01`\x01`@\x1B\x03\x80\x82\x10\x91\x18\x02`\x01`\x01`@\x1B\x03\x18a\x1C\xDBV[_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x86\x16\x84R\x90\x91R\x90 T`\xFF\x16a\x1B\xEFW_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x95\x90\x95\x16\x80\x84R\x94\x90\x91R\x81 \x80T`\xFF\x19\x16`\x01\x17\x90U3\x92\x91\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r\x90\x80\xA4`\x01\x90V[PP_\x90V[_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x86\x16\x84R\x90\x91R\x90 T`\xFF\x16\x15a\x1B\xEFW_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x95\x90\x95\x16\x80\x84R\x94\x90\x91R\x81 \x80T`\xFF\x19\x16\x90U3\x92\x91\x90\x7F\xF69\x1F\\2\xD9\xC6\x9D*G\xEAg\x0BD)t\xB595\xD1\xED\xC7\xFDd\xEB!\xE0G\xA89\x17\x1B\x90\x80\xA4`\x01\x90V[`@Q\x90`\xC0\x82\x01\x82\x81\x10`\x01`\x01`@\x1B\x03\x82\x11\x17a\x10\x95W`@R_`\xA0\x83\x82\x81R``` \x82\x01R```@\x82\x01R``\x80\x82\x01R\x82`\x80\x82\x01R\x01RV[\x90\x82\x10\x15a\x08\xADW\x01\x90V[\x90\x93\x92\x93\x84\x83\x11a\x01^W\x84\x11a\x01^W\x81\x01\x92\x03\x90V[`\x01`\x01`@\x1B\x03\x81\x11a\x1C\xF5W`\x01`\x01`@\x1B\x03\x16\x90V[c\x06\xDF\xCCe`\xE4\x1B_R`@`\x04R`$R`D_\xFD[_\x19\x81\x01\x91\x90\x82\x11a\x0E\xD4WV[\x91\x90\x82\x03\x91\x82\x11a\x0E\xD4WV[\x91\x80\x93\x91a\x1D4\x93a\x1D\x85V[\x93\x90\x91\x93\x91a\x1DD\x81\x94\x86a\x1D\x1AV[\x90`\x18\x81\x10\x15a\x1D\\WP`\xFF`\x01[\x16\x03a\x10\xD1WV[a\x01\0\x11\x15a\x1DnW`\xFF`\x02a\x1DTV[`\xFF`\x03a\x1DTV[_\x19\x81\x14a\x0E\xD4W`\x01\x01\x90V[\x91\x83\x94\x93\x91a\x1D\x93\x93a\x1E-V[\x90\x81\x93\x92\x93\x94`\x02\x82\x95\x03a\x1D\xCFW\x82a\x1D\xAC\x91a\x1D\x1AV[\x81\x11a\x1D\xBBWa\x19\x85\x91a\x1B+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1E`\x04R`$_\xFD[\x91\x83\x94\x93\x91a\x1D\xF1\x93a\x1E-V[\x90\x81\x93\x92\x93\x94`\x03\x82\x95\x03a\x1E\nW\x82a\x1D\xAC\x91a\x1D\x1AV[cO\xFCI?`\xE0\x1B_R`\x1F`\x04R`$_\xFD[`\xFF\x81\x11a\x0E\xD4W`\x01\x90\x1B\x90V[\x92\x90\x93\x91\x81\x81\x10\x15a\x1F8Wa\x1ED\x81\x86\x86a\x1C\xB7V[5\x94`\x1F\x86`\xFD\x1C\x96`\xF8\x1C\x16`\x01\x83\x01\x80\x93\x11a\x0E\xD4W\x82`\x18\x82\x10a\x1F.WP`\x1F\x81\x14\x80a\x1F\x1AW[a\x1F\x0FW`\x1B\x81\x11a\x1E\xFBW`\x17\x19\x81\x01\x90\x81\x11a\x0E\xD4W\x82a\x1E\x95a\x1E\x9B\x92a\x1E\x1EV[\x94a\x1D\x1AV[\x83\x11a\x1E\xE7W\x93_\x94_\x91[\x84\x83\x10a\x1E\xBBWPPP\x90a\x19\x85\x91a\x1B+V[\x90\x91\x95`\x01\x90a\x1E\xD5a\x1E\xCE\x89\x87a\x1B+V[\x85\x85a\x1C\xB7V[5`\xF8\x1C\x90`\x08\x1B\x17\x96\x01\x91\x90a\x1E\xA7V[cO\xFCI?`\xE0\x1B_R`\x1D`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1C`\x04R`$_\xFD[PP\x92PP_\x19\x91\x90V[P`\x04\x87\x14\x80a\x1EpWP`\x05\x87\x14a\x1EpV[\x90\x95P\x93\x92PPPV[cO\xFCI?`\xE0\x1B_R`\x1B`\x04R`$_\xFD[\x93\x90\x92\x91\x95\x94_\x19\x82\x03a\x1F\xA3WPP\x84\x10\x15a\x1F\x8FW\x83a\x1Fp\x91`\xFF\x93a\x1C\xB7V[5`\xF8\x1C\x14a\x1F\x7FW`\x01\x91\x90V[`\x01\x82\x01\x80\x92\x11a\x0E\xD4W_\x91\x90V[cO\xFCI?`\xE0\x1B_R`!`\x04R`$_\xFD[\x10\x94\x93\x92PPPV[\x92\x91\x82a\x1F\xBD\x91\x95\x92\x95\x86\x86a\x1E-V[\x94\x90\x94\x95`\x02\x83\x14\x80\x15a!\x0FW[\x15a \x02WPPPP\x82a\x1F\xDF\x91a\x1D\x1AV[\x81\x11a\x1F\xEEWa\x19\x85\x91a\x1B+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[\x90\x92\x94`\x04\x83\x95\x93\x98\x97\x98\x14\x80\x15a!\x05W[\x80\x15a \xFBW[a )W[PPPPPPV[\x85\x97\x93\x95\x96\x91\x92\x94\x96\x15a \xE7W`\x05\x96a a\x91`\x06\x82\x03a \xDBWP`\x01\x92\x93\x94\x95\x97\x91\x90[\x83\x89_\x94\x85\x93\x14\x98[\x88\x8Ba\x1FLV[\x90\x81\x90\x15a \xC6WP\x94\x80\x94\x93\x92\x91a \x87\x89\x97\x88a \x7F\x8Da\x1D\x0CV[\x91\x88\x8Ca\x1F\xACV[\x91a \xA9W[\x91a \x9Aa a\x93a\x1DwV[\x92\x91\x90\x80\x94\x95\x96\x97\x84\x92a ZV[\x90a \xC0\x90\x87a \xB8\x8Ca\x1D\x0CV[\x91\x87\x8Ba\x1F\xACV[\x90a \x8DV[\x98PPPP\x93PPPP_\x80\x80\x80\x80\x80a !V[\x92\x93\x94\x95\x97\x91\x90a QV[cO\xFCI?`\xE0\x1B_R`\"`\x04R`$_\xFD[P`\x06\x85\x14a \x1CV[P`\x05\x85\x14a \x15V[P`\x03\x83\x14a\x1F\xCCV[\x92\x91\x90\x82\x82\x10\x80a!\x7FW[a!hWa!2\x93a\x1D\x85V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a!\\W[Pa!HWV[cO\xFCI?`\xE0\x1B_R`\x17`\x04R`$_\xFD[a\x02\0\x91P\x11_a!AV[P\x80\x92P`\x01\x91P\x01\x80\x91\x11a\x0E\xD4W_\x91_\x91\x90V[P`\xF6a!\x8D\x83\x83\x87a\x1C\xB7V[5`\xF8\x1C\x14a!%V[\x92\x91\x90\x82\x82\x10\x80a!\xD1W[a!hWa!\xB0\x93a\x1D\x85V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a!\xC5WPa!HWV[a\x04\0\x91P\x11_a!AV[P`\xF6a!\xDF\x83\x83\x87a\x1C\xB7V[5`\xF8\x1C\x14a!\xA3V\xAD2(\xB6v\xF7\xD3\xCDB\x84\xA5D?\x17\xF1\x96+6\xE4\x91\xB3\n@\xB2@XI\xE5\x97\xBA_\xB5",
    );
    /// The runtime bytecode of the contract, as deployed on the network.
    ///
    /// ```text
    ///0x6080806040526004361015610012575f80fd5b5f3560e01c90816301ffc9a7146118585750806305f203d91461170f5780631ed4237e1461162257806322985246146115e8578063248a9ca3146115be5780632f2ff15d1461158157806336568abe1461153d5780633f4ba83a146114d15780634f6c187d146113b35780635c975abb1461138e578063736c0d5b146113345780637c4acabf146112fa5780638456cb591461123257806391d14854146111ea578063a217fddf146111d0578063a3747fef146103d7578063bb630b0214610356578063d547741f14610312578063d8e48689146102ec578063e2ab418014610296578063e63ab1e91461025c578063e87fbc3114610220578063f68e9553146101e6578063fac263f3146101625763fb1bcd881461012f575f80fd5b3461015e57602036600319011261015e576004355f526001602052602060ff60405f2054166040519015158152f35b5f80fd5b3461015e57606036600319011261015e576004356001600160401b03811161015e5761019290369060040161196a565b6024356001600160401b03811161015e576101b190369060040161196a565b90604435906001600160401b03821161015e576020926101d86101de93369060040161196a565b916119cc565b604051908152f35b3461015e575f36600319011261015e5760206040517fe6ba9e534f164c29829dc96a0de4abe22e09246d4c38f49c1702343a562a4cb88152f35b3461015e575f36600319011261015e5760206040517f000000000000000000000000000000000000000000000000000000000000000015158152f35b3461015e575f36600319011261015e5760206040517fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a818152f35b3461015e57602036600319011261015e576004356102b2611a84565b805f52600160205260405f2060ff1981541690557f30a301c843b1e4b858e4782d5d816d9c11808c8851e37b731538c9984e5d3abd5f80a2005b3461015e575f36600319011261015e5760206001600160401b0360025416604051908152f35b3461015e57604036600319011261015e576103546004356103316118c1565b9061034f61034a825f525f602052600160405f20015490565b611af3565b611bf5565b005b3461015e57602036600319011261015e576004356001600160401b03811680910361015e57610383611a84565b80156103c8576020817f0db3374bef1892bbc82505369a338834407fa3a76893e09b92454fce7afb2f23926001600160401b03196002541617600255604051908152a1005b63225d34a960e21b5f5260045ffd5b3461015e57604036600319011261015e576004356001600160401b03811161015e576104079036906004016118d7565b906024356001600160401b03811161015e576104279036906004016118d7565b9190506002549160ff8360401c166111c157335f9081527ffd81e4049593631837ca2562d26c7dce1252bf0b88703ec9f9c9d1a10bb24995602052604090205460ff161561118a5761117b5761047b611c75565b50614000831161116857821580159081611154575b501561114c5760ff60015b1660078101908181119081610ed4578286109081156110e5575b506110d157610ed4578160606104e66104d4878095816104de98611d27565b9891969087611b2b565b978185611d27565b929150036110bd5782036110a9576040519360e08501938585106001600160401b03861117611095576005946040525f86525f60208701525f60408701525f606087015261055a8760609260405161053e8582611904565b8436823760808a01525f60a08a01525f60c08a01528686611e2d565b9690910361108257946105758891875f9384925b8989611f4c565b90819015610bf7575090886105af610592826105a8958a8a611de3565b92916105a084979282611b2b565b908b8b611cc3565b3691611925565b602081519101207f8ce577cf664c36ba5130242bf5790c2675e9f4e6986a842b607821bee25372ee81145f1461064b5750505090600188511661063757886105ff9160018a51178a528787611de3565b92915015610623578896610617610575935b92611d77565b9291908098849261056e565b634ffc493f60e01b5f52600c60045260245ffd5b634ffc493f60e01b5f52601a60045260245ffd5b7f682a7e258d80bd2421d3103cbe71e3e3b82138116756b97b8256f061dc2f11fb81036106e75750505060028851166106375788966106176106cd7f501a3a7a4e0cf54b03f2488098bdd59bc1c2e8d741a300d6b25926d531733fef6106d56105a86106c58d8f998e8e8c60026105759e51179052611de3565b959082611b2b565b908d8d611cc3565b602081519101201460408c0152610611565b929893927f4ebf727c48eac2c66272456b06a885c5cc03e54d140f63b63b6fd10c1227958e810361078457505050600488511661063757886107319160048a51178a528787611e2d565b9791929097921580159061077c575b61076857610617610575936001600160401b0361075d8d9b611cdb565b1660608c0152610611565b634ffc493f60e01b5f52600d60045260245ffd5b508715610740565b7f61585f8bc67a4b6d5891a4639a074964ac66fc2241dc0b36c157dc101325367a819b999b9a9796989a959495145f14610937575050506008865116610637576107d989600593600889511789528a8a611e2d565b9491939094930361092357896107f78986838d9a975f9b8c94611f4c565b9081901561090857509061080c918b8b611e2d565b9491158015906108fd575b6108e95761082481611e1e565b948560208b0151166108d5578c61084a9160309760208d01511760208d01528d8d611d85565b919690036108c1578b988d968360038e951061087e575b5050866107f793926108738a93611d77565b9b8c94999699611f4c565b9350995090955060808a01519860038310156108ad5760059290921b9098015289968b948a91866107f7610861565b634e487b7160e01b5f52603260045260245ffd5b634ffc493f60e01b5f52601260045260245ffd5b634ffc493f60e01b5f52601160045260245ffd5b634ffc493f60e01b5f52601060045260245ffd5b506020811015610817565b90506106179199975061057594955099979995929195610611565b634ffc493f60e01b5f52600f60045260245ffd5b7f925cec779426f44d8d555e01d2683a3a765ce2fa7562ca7352aeb09dfc57ea6a819b999b9a98969795949a145f146109b357505050601088511661063757886109899160108a51178a528787611d85565b9291501561099f57889661061761057593610611565b634ffc493f60e01b5f52600e60045260245ffd5b7f8a8cb7aa1da17ada103546ae6b4e13ccc2fafa17adf5f93925e0a0a4e5681a6a819b9599989b9a94979a145f14610acc57505050602082511661063757610a068960049560208551178552878b611e2d565b98919590989503610ab857610a2289898c89985f998a94611f4c565b90819015610a8857506008861015610a74578a610a4091888c611d85565b915015610a605789898c610a2293610a588b9a611d77565b998a94611f4c565b634ffc493f60e01b5f52601560045260245ffd5b634ffc493f60e01b5f52601460045260245ffd5b93999697929850509315610aa457889661061761057593610611565b634ffc493f60e01b5f52601660045260245ffd5b634ffc493f60e01b5f52601360045260245ffd5b7fc7b28019ccfdbd30ffc65951d94bb85c9e2b8434111a000b5afd533ce65f57a4819b9899949a97959b145f14610b2c575050506040885116610637578896610617610b24896105759560408d51178d528a8a612197565b915050610611565b7f5e4ea5393e4327b3014bc32f2264336b0d1ee84a4cfd197c8ad7e1e16829a16a8103610b8b575050506080885116610637578896610617610b7a896105759560808d51178d528a8a612119565b919060c08d015260a08c0152610611565b7f7ab1577440dd7bedf920cb6de2f9fc6bf7ba98c78c85a3fa1f8311aac95e175903610bd9575050610100885116610637578896610617610b2489610575956101008d51178d528a8a612119565b6105759350610bf2601083610617938b8b9d969d611fac565b610611565b888486888d8b950361106e5760408401511561105a57600184511615611046576004845116156110325760088451161561101e5760108451161561100a57602084511615610ff657610c47611c75565b9360a08101519360c082015115610fe257610c63858885611cb7565b3560f81c9460808701958652601560c084015114610f6f575b5060078060208401511603610f5b5760608201516001600160401b03168652608082015151603081019190828111610ed457610ccb92610cbd918a87611cc3565b929060208901933691611925565b8252608083015160200151603081019290838111610ed457610d0093610cf2918b88611cc3565b939060408a01943691611925565b835260809390930151604001519260308401808511610ed457610d2b610d3691610d43968c89611cc3565b938a01933691611925565b82525191519051916119cc565b92835f52600160205260ff60405f20541615610f48575160ff1693600185141580610f3d575b610f2e5760a08101516001600160a01b0316948515610f1f5760021480610ef7575b610ee8576103e84202904282046103e81442151715610ed457516001600160401b031692818411610eb457610dca846001600160401b03809316611b38565b169081811015610e9e5750845f52600360205260405f20906001820190815460ff8160401c16610e80576001600160401b0316610e62577f6323f92c61a14077f3c42c97e7a22b5c1ad9a9febb1d7d0247e72d9b00c98222938660209994899794610e57946001600160401b031982541617905555604051938493845260408a85015260408401916119ac565b0390a3604051908152f35b6345ed80e960e01b5f9081526001600160a01b038816600452602490fd5b63b6fa8b8b60e01b5f9081526001600160a01b038916600452602490fd5b906324730def60e21b5f5260045260245260445ffd5b506001600160401b03836329d10d2360e21b5f521660045260245260445ffd5b634e487b7160e01b5f52601160045260245ffd5b6356dc1d3160e11b5f5260045ffd5b507f000000000000000000000000000000000000000000000000000000000000000015610d8b565b6322fa6de160e11b5f5260045ffd5b63438c487360e01b5f5260045ffd5b506002851415610d69565b83634dedfabb60e11b5f5260045260245ffd5b634ffc493f60e01b5f52601960045260245ffd5b6001810190818111610ed45760158101809111610ed457610f91918986611cc3565b6bffffffffffffffffffffffff1991359182169160148210610fbd575b5050811c60a087015287610c7c565b6bffffffffffffffffffffffff1960149290920360031b82901b161690508880610fae565b634ffc493f60e01b5f52601860045260245ffd5b634ffc493f60e01b5f52600b60045260245ffd5b634ffc493f60e01b5f52600a60045260245ffd5b634ffc493f60e01b5f52600960045260245ffd5b634ffc493f60e01b5f52600860045260245ffd5b634ffc493f60e01b5f52600760045260245ffd5b634ffc493f60e01b5f52600660045260245ffd5b634ffc493f60e01b5f52600560045260245ffd5b634ffc493f60e01b5f526004805260245ffd5b634e487b7160e01b5f52604160045260245ffd5b634ffc493f60e01b5f52600360045260245ffd5b634ffc493f60e01b5f52600260045260245ffd5b634ffc493f60e01b5f52600160045260245ffd5b9150506110f5825f928786611cc3565b6001600160c81b03199135918216916007821061112c575b50506001600160c81b031916660422250809c11560cd1b1415866104b5565b6001600160c81b031960079290920360031b82901b16169050868061110d565b60ff5f61049b565b90506108ad5760d2813560f81c1484610490565b634ffc493f60e01b5f525f60045260245ffd5b6309bde33960e01b5f5260045ffd5b63e2517d3f60e01b5f52336004527fe6ba9e534f164c29829dc96a0de4abe22e09246d4c38f49c1702343a562a4cb860245260445ffd5b63d93c066560e01b5f5260045ffd5b3461015e575f36600319011261015e5760206040515f8152f35b3461015e57604036600319011261015e576112036118c1565b6004355f525f60205260405f209060018060a01b03165f52602052602060ff60405f2054166040519015158152f35b3461015e575f36600319011261015e57335f9081527f21196f640a56a3757650b77423ad6ac17359e9031de033542cc6d80703b6b6fb602052604090205460ff16156112c35760025460ff8160401c166111c157600160401b9060ff60401b1916176002557f62e78cea01bee320cd4e420270b5ea74000d11b0c9f74754ebdbfc544b05a2586020604051338152a1005b63e2517d3f60e01b5f52336004527fb5293e21dd7c0ebd02f3ca030c90384d5e25ec695e41a6ffc1d942b310e87a8160245260445ffd5b3461015e575f36600319011261015e5760206040517fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d98152f35b3461015e57602036600319011261015e576001600160a01b036113556118ab565b165f526003602052606060405f2060ff600182549201546040519283526001600160401b038116602084015260401c1615156040820152f35b3461015e575f36600319011261015e57602060ff60025460401c166040519015158152f35b3461015e57606036600319011261015e576004356001600160401b03811161015e576113e39036906004016118d7565b906024356001600160401b03811161015e576114039036906004016118d7565b9091604435906001600160401b03821161015e576020946114c661144c7f180372950f1a673010f4cbc57656d302558afda3b6317a5013809e0bb122dd129436906004016118d7565b611454611a84565b6114b861147b611465368789611925565b611470368b8d611925565b6101d8368688611925565b988998895f5260018c5260405f20600160ff198254161790556114ab60405198899860608a5260608a01916119ac565b918783038d8901526119ac565b9184830360408601526119ac565b0390a2604051908152f35b3461015e575f36600319011261015e576114e9611a84565b60025460ff8160401c161561152e5760ff60401b19166002557f5db9ee0a495bf2e6ff9c91a7834c1ba4fdd244a5e8aa4e537bd38aeae4b073aa6020604051338152a1005b638dfc202b60e01b5f5260045ffd5b3461015e57604036600319011261015e576115566118c1565b336001600160a01b038216036115725761035490600435611bf5565b63334bd91960e11b5f5260045ffd5b3461015e57604036600319011261015e576103546004356115a06118c1565b906115b961034a825f525f602052600160405f20015490565b611b6d565b3461015e57602036600319011261015e5760206101de6004355f525f602052600160405f20015490565b3461015e575f36600319011261015e5760206040517f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd88152f35b3461015e57604036600319011261015e5761163b6118ab565b602435906001600160401b038216820361015e5760018060a01b03165f52600360205260405f206103e842024281046103e81442151715610ed45760209260025460ff8160401c161593846116fc575b846116e5575b846116cc575b50836116ab575b5050506040519015158152f35b6001600160401b03809394506116c2929116611b38565b161182808061169e565b909350545f526001845260ff60405f2054169285611697565b60018101546001600160401b031684109450611691565b600181015460401c60ff1615945061168b565b3461015e57602036600319011261015e576004356001600160401b03811161015e573660238201121561015e578060040135906001600160401b03821161015e576024810190602436918460051b01011161015e57335f9081527fd25440bfb1bf0b49fdbc9757f0bbb29879a44c997675660bcf59be5de7055f73602052604090205460ff1615611821575f5b8281106117a557005b6001906001600160a01b036117c36117be838787611988565b611998565b165f5260036020528160405f2001600160401b60ff60401b19825416179055818060a01b036117f66117be838787611988565b167f99a705a3c2c3339d0051f56b36a60fef91e30142c93353002617999f27aec4af5f80a20161179c565b63e2517d3f60e01b5f52336004527fe2104ceba8cc6c14f6e87c498d1a0fcb8be13fdfbf8e06f3869b0ac264e5d0d960245260445ffd5b3461015e57602036600319011261015e576004359063ffffffff60e01b821680920361015e57602091637965db0b60e01b811490811561189a575b5015158152f35b6301ffc9a760e01b14905083611893565b600435906001600160a01b038216820361015e57565b602435906001600160a01b038216820361015e57565b9181601f8401121561015e578235916001600160401b03831161015e576020838186019501011161015e57565b90601f801991011681019081106001600160401b0382111761109557604052565b9291926001600160401b038211611095576040519161194e601f8201601f191660200184611904565b82948184528183011161015e578281602093845f960137010152565b9080601f8301121561015e5781602061198593359101611925565b90565b91908110156108ad5760051b0190565b356001600160a01b038116810361015e5790565b908060209392818452848401375f828201840152601f01601f1916010190565b916030835114801590611a78575b8015611a6c575b611a5d5760209182611a57926040805195869481808701997f9388d94a773ca017a66aad76dae2dd3bf775f44d2b75ef0bdd77007b7a1b0a658b528051918291018589015e8601908382015f8152815193849201905e0101905f8252805192839101825e015f815203601f198101835282611904565b51902090565b631bda008360e11b5f5260045ffd5b506030815114156119e1565b506030825114156119da565b335f9081527f9f02f9ff10b673579c549de5559a7228fb8ba7c3d801e6ce6192f2dca45f9f4d602052604090205460ff1615611abc57565b63e2517d3f60e01b5f52336004527f0595840c6a73781d3c110eff92b770ec18dd53e4424dedb4aa2f258b5b612dd860245260445ffd5b5f8181526020818152604080832033845290915290205460ff1615611b155750565b63e2517d3f60e01b5f523360045260245260445ffd5b91908201809211610ed457565b611985916001600160401b0380611b5193169116611b2b565b6001600160401b038082109118026001600160401b0318611cdb565b5f818152602081815260408083206001600160a01b038616845290915290205460ff16611bef575f818152602081815260408083206001600160a01b0395909516808452949091528120805460ff19166001179055339291907f2f8788117e7eff1d82e926ec794901d17c78024a50270940304540a733656f0d9080a4600190565b50505f90565b5f818152602081815260408083206001600160a01b038616845290915290205460ff1615611bef575f818152602081815260408083206001600160a01b0395909516808452949091528120805460ff19169055339291907ff6391f5c32d9c69d2a47ea670b442974b53935d1edc7fd64eb21e047a839171b9080a4600190565b6040519060c082018281106001600160401b03821117611095576040525f60a08382815260606020820152606060408201526060808201528260808201520152565b908210156108ad570190565b9093929384831161015e57841161015e578101920390565b6001600160401b038111611cf5576001600160401b031690565b6306dfcc6560e41b5f52604060045260245260445ffd5b5f19810191908211610ed457565b91908203918211610ed457565b91809391611d3493611d85565b9390919391611d44819486611d1a565b906018811015611d5c575060ff60015b16036110d157565b6101001115611d6e5760ff6002611d54565b60ff6003611d54565b5f198114610ed45760010190565b9183949391611d9393611e2d565b9081939293946002829503611dcf5782611dac91611d1a565b8111611dbb5761198591611b2b565b634ffc493f60e01b5f52602060045260245ffd5b634ffc493f60e01b5f52601e60045260245ffd5b9183949391611df193611e2d565b9081939293946003829503611e0a5782611dac91611d1a565b634ffc493f60e01b5f52601f60045260245ffd5b60ff8111610ed4576001901b90565b9290939181811015611f3857611e44818686611cb7565b3594601f8660fd1c9660f81c1660018301809311610ed4578260188210611f2e5750601f811480611f1a575b611f0f57601b8111611efb576017198101908111610ed45782611e95611e9b92611e1e565b94611d1a565b8311611ee757935f945f915b848310611ebb575050509061198591611b2b565b909195600190611ed5611ece8987611b2b565b8585611cb7565b3560f81c9060081b1796019190611ea7565b634ffc493f60e01b5f52601d60045260245ffd5b634ffc493f60e01b5f52601c60045260245ffd5b50509250505f199190565b506004871480611e70575060058714611e70565b9095509392505050565b634ffc493f60e01b5f52601b60045260245ffd5b9390929195945f198203611fa3575050841015611f8f5783611f709160ff93611cb7565b3560f81c14611f7f5760019190565b60018201809211610ed4575f9190565b634ffc493f60e01b5f52602160045260245ffd5b10949392505050565b929182611fbd919592958686611e2d565b9490949560028314801561210f575b15612002575050505082611fdf91611d1a565b8111611fee5761198591611b2b565b634ffc493f60e01b5f52602060045260245ffd5b9092946004839593989798148015612105575b80156120fb575b612029575b505050505050565b859793959691929496156120e75760059661206191600682036120db57506001929394959791905b83895f94859314985b888b611f4c565b908190156120c6575094809493929161208789978861207f8d611d0c565b91888c611fac565b916120a9575b9161209a61206193611d77565b9291908094959697849261205a565b906120c090876120b88c611d0c565b91878b611fac565b9061208d565b985050505093505050505f8080808080612021565b92939495979190612051565b634ffc493f60e01b5f52602260045260245ffd5b506006851461201c565b5060058514612015565b5060038314611fcc565b9291908282108061217f575b6121685761213293611d85565b9192909190821583811561215c575b5061214857565b634ffc493f60e01b5f52601760045260245ffd5b6102009150115f612141565b508092506001915001809111610ed4575f915f9190565b5060f661218d838387611cb7565b3560f81c14612125565b929190828210806121d1575b612168576121b093611d85565b919290919082158381156121c5575061214857565b6104009150115f612141565b5060f66121df838387611cb7565b3560f81c146121a356
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static DEPLOYED_BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\x80\x80`@R`\x046\x10\x15a\0\x12W_\x80\xFD[_5`\xE0\x1C\x90\x81c\x01\xFF\xC9\xA7\x14a\x18XWP\x80c\x05\xF2\x03\xD9\x14a\x17\x0FW\x80c\x1E\xD4#~\x14a\x16\"W\x80c\"\x98RF\x14a\x15\xE8W\x80c$\x8A\x9C\xA3\x14a\x15\xBEW\x80c//\xF1]\x14a\x15\x81W\x80c6V\x8A\xBE\x14a\x15=W\x80c?K\xA8:\x14a\x14\xD1W\x80cOl\x18}\x14a\x13\xB3W\x80c\\\x97Z\xBB\x14a\x13\x8EW\x80csl\r[\x14a\x134W\x80c|J\xCA\xBF\x14a\x12\xFAW\x80c\x84V\xCBY\x14a\x122W\x80c\x91\xD1HT\x14a\x11\xEAW\x80c\xA2\x17\xFD\xDF\x14a\x11\xD0W\x80c\xA3t\x7F\xEF\x14a\x03\xD7W\x80c\xBBc\x0B\x02\x14a\x03VW\x80c\xD5Gt\x1F\x14a\x03\x12W\x80c\xD8\xE4\x86\x89\x14a\x02\xECW\x80c\xE2\xABA\x80\x14a\x02\x96W\x80c\xE6:\xB1\xE9\x14a\x02\\W\x80c\xE8\x7F\xBC1\x14a\x02 W\x80c\xF6\x8E\x95S\x14a\x01\xE6W\x80c\xFA\xC2c\xF3\x14a\x01bWc\xFB\x1B\xCD\x88\x14a\x01/W_\x80\xFD[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045_R`\x01` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[_\x80\xFD[4a\x01^W``6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x01\x92\x906\x90`\x04\x01a\x19jV[`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x01\xB1\x906\x90`\x04\x01a\x19jV[\x90`D5\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W` \x92a\x01\xD8a\x01\xDE\x936\x90`\x04\x01a\x19jV[\x91a\x19\xCCV[`@Q\x90\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xE6\xBA\x9ESO\x16L)\x82\x9D\xC9j\r\xE4\xAB\xE2.\t$mL8\xF4\x9C\x17\x024:V*L\xB8\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15\x15\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81\x81R\xF3[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045a\x02\xB2a\x1A\x84V[\x80_R`\x01` R`@_ `\xFF\x19\x81T\x16\x90U\x7F0\xA3\x01\xC8C\xB1\xE4\xB8X\xE4x-]\x81m\x9C\x11\x80\x8C\x88Q\xE3{s\x158\xC9\x98N]:\xBD_\x80\xA2\0[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `\x01`\x01`@\x1B\x03`\x02T\x16`@Q\x90\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x03T`\x045a\x031a\x18\xC1V[\x90a\x03Oa\x03J\x82_R_` R`\x01`@_ \x01T\x90V[a\x1A\xF3V[a\x1B\xF5V[\0[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x16\x80\x91\x03a\x01^Wa\x03\x83a\x1A\x84V[\x80\x15a\x03\xC8W` \x81\x7F\r\xB37K\xEF\x18\x92\xBB\xC8%\x056\x9A3\x884@\x7F\xA3\xA7h\x93\xE0\x9B\x92EO\xCEz\xFB/#\x92`\x01`\x01`@\x1B\x03\x19`\x02T\x16\x17`\x02U`@Q\x90\x81R\xA1\0[c\"]4\xA9`\xE2\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x04\x07\x906\x90`\x04\x01a\x18\xD7V[\x90`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x04'\x906\x90`\x04\x01a\x18\xD7V[\x91\x90P`\x02T\x91`\xFF\x83`@\x1C\x16a\x11\xC1W3_\x90\x81R\x7F\xFD\x81\xE4\x04\x95\x93c\x187\xCA%b\xD2l}\xCE\x12R\xBF\x0B\x88p>\xC9\xF9\xC9\xD1\xA1\x0B\xB2I\x95` R`@\x90 T`\xFF\x16\x15a\x11\x8AWa\x11{Wa\x04{a\x1CuV[Pa@\0\x83\x11a\x11hW\x82\x15\x80\x15\x90\x81a\x11TW[P\x15a\x11LW`\xFF`\x01[\x16`\x07\x81\x01\x90\x81\x81\x11\x90\x81a\x0E\xD4W\x82\x86\x10\x90\x81\x15a\x10\xE5W[Pa\x10\xD1Wa\x0E\xD4W\x81``a\x04\xE6a\x04\xD4\x87\x80\x95\x81a\x04\xDE\x98a\x1D'V[\x98\x91\x96\x90\x87a\x1B+V[\x97\x81\x85a\x1D'V[\x92\x91P\x03a\x10\xBDW\x82\x03a\x10\xA9W`@Q\x93`\xE0\x85\x01\x93\x85\x85\x10`\x01`\x01`@\x1B\x03\x86\x11\x17a\x10\x95W`\x05\x94`@R_\x86R_` \x87\x01R_`@\x87\x01R_``\x87\x01Ra\x05Z\x87``\x92`@Qa\x05>\x85\x82a\x19\x04V[\x846\x827`\x80\x8A\x01R_`\xA0\x8A\x01R_`\xC0\x8A\x01R\x86\x86a\x1E-V[\x96\x90\x91\x03a\x10\x82W\x94a\x05u\x88\x91\x87_\x93\x84\x92[\x89\x89a\x1FLV[\x90\x81\x90\x15a\x0B\xF7WP\x90\x88a\x05\xAFa\x05\x92\x82a\x05\xA8\x95\x8A\x8Aa\x1D\xE3V[\x92\x91a\x05\xA0\x84\x97\x92\x82a\x1B+V[\x90\x8B\x8Ba\x1C\xC3V[6\x91a\x19%V[` \x81Q\x91\x01 \x7F\x8C\xE5w\xCFfL6\xBAQ0$+\xF5y\x0C&u\xE9\xF4\xE6\x98j\x84+`x!\xBE\xE2Sr\xEE\x81\x14_\x14a\x06KWPPP\x90`\x01\x88Q\x16a\x067W\x88a\x05\xFF\x91`\x01\x8AQ\x17\x8AR\x87\x87a\x1D\xE3V[\x92\x91P\x15a\x06#W\x88\x96a\x06\x17a\x05u\x93[\x92a\x1DwV[\x92\x91\x90\x80\x98\x84\x92a\x05nV[cO\xFCI?`\xE0\x1B_R`\x0C`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1A`\x04R`$_\xFD[\x7Fh*~%\x8D\x80\xBD$!\xD3\x10<\xBEq\xE3\xE3\xB8!8\x11gV\xB9{\x82V\xF0a\xDC/\x11\xFB\x81\x03a\x06\xE7WPPP`\x02\x88Q\x16a\x067W\x88\x96a\x06\x17a\x06\xCD\x7FP\x1A:zN\x0C\xF5K\x03\xF2H\x80\x98\xBD\xD5\x9B\xC1\xC2\xE8\xD7A\xA3\0\xD6\xB2Y&\xD51s?\xEFa\x06\xD5a\x05\xA8a\x06\xC5\x8D\x8F\x99\x8E\x8E\x8C`\x02a\x05u\x9EQ\x17\x90Ra\x1D\xE3V[\x95\x90\x82a\x1B+V[\x90\x8D\x8Da\x1C\xC3V[` \x81Q\x91\x01 \x14`@\x8C\x01Ra\x06\x11V[\x92\x98\x93\x92\x7FN\xBFr|H\xEA\xC2\xC6brEk\x06\xA8\x85\xC5\xCC\x03\xE5M\x14\x0Fc\xB6;o\xD1\x0C\x12'\x95\x8E\x81\x03a\x07\x84WPPP`\x04\x88Q\x16a\x067W\x88a\x071\x91`\x04\x8AQ\x17\x8AR\x87\x87a\x1E-V[\x97\x91\x92\x90\x97\x92\x15\x80\x15\x90a\x07|W[a\x07hWa\x06\x17a\x05u\x93`\x01`\x01`@\x1B\x03a\x07]\x8D\x9Ba\x1C\xDBV[\x16``\x8C\x01Ra\x06\x11V[cO\xFCI?`\xE0\x1B_R`\r`\x04R`$_\xFD[P\x87\x15a\x07@V[\x7FaX_\x8B\xC6zKmX\x91\xA4c\x9A\x07Id\xACf\xFC\"A\xDC\x0B6\xC1W\xDC\x10\x13%6z\x81\x9B\x99\x9B\x9A\x97\x96\x98\x9A\x95\x94\x95\x14_\x14a\t7WPPP`\x08\x86Q\x16a\x067Wa\x07\xD9\x89`\x05\x93`\x08\x89Q\x17\x89R\x8A\x8Aa\x1E-V[\x94\x91\x93\x90\x94\x93\x03a\t#W\x89a\x07\xF7\x89\x86\x83\x8D\x9A\x97_\x9B\x8C\x94a\x1FLV[\x90\x81\x90\x15a\t\x08WP\x90a\x08\x0C\x91\x8B\x8Ba\x1E-V[\x94\x91\x15\x80\x15\x90a\x08\xFDW[a\x08\xE9Wa\x08$\x81a\x1E\x1EV[\x94\x85` \x8B\x01Q\x16a\x08\xD5W\x8Ca\x08J\x91`0\x97` \x8D\x01Q\x17` \x8D\x01R\x8D\x8Da\x1D\x85V[\x91\x96\x90\x03a\x08\xC1W\x8B\x98\x8D\x96\x83`\x03\x8E\x95\x10a\x08~W[PP\x86a\x07\xF7\x93\x92a\x08s\x8A\x93a\x1DwV[\x9B\x8C\x94\x99\x96\x99a\x1FLV[\x93P\x99P\x90\x95P`\x80\x8A\x01Q\x98`\x03\x83\x10\x15a\x08\xADW`\x05\x92\x90\x92\x1B\x90\x98\x01R\x89\x96\x8B\x94\x8A\x91\x86a\x07\xF7a\x08aV[cNH{q`\xE0\x1B_R`2`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x12`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x11`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x10`\x04R`$_\xFD[P` \x81\x10\x15a\x08\x17V[\x90Pa\x06\x17\x91\x99\x97Pa\x05u\x94\x95P\x99\x97\x99\x95\x92\x91\x95a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x0F`\x04R`$_\xFD[\x7F\x92\\\xECw\x94&\xF4M\x8DU^\x01\xD2h::v\\\xE2\xFAub\xCAsR\xAE\xB0\x9D\xFCW\xEAj\x81\x9B\x99\x9B\x9A\x98\x96\x97\x95\x94\x9A\x14_\x14a\t\xB3WPPP`\x10\x88Q\x16a\x067W\x88a\t\x89\x91`\x10\x8AQ\x17\x8AR\x87\x87a\x1D\x85V[\x92\x91P\x15a\t\x9FW\x88\x96a\x06\x17a\x05u\x93a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x0E`\x04R`$_\xFD[\x7F\x8A\x8C\xB7\xAA\x1D\xA1z\xDA\x105F\xAEkN\x13\xCC\xC2\xFA\xFA\x17\xAD\xF5\xF99%\xE0\xA0\xA4\xE5h\x1Aj\x81\x9B\x95\x99\x98\x9B\x9A\x94\x97\x9A\x14_\x14a\n\xCCWPPP` \x82Q\x16a\x067Wa\n\x06\x89`\x04\x95` \x85Q\x17\x85R\x87\x8Ba\x1E-V[\x98\x91\x95\x90\x98\x95\x03a\n\xB8Wa\n\"\x89\x89\x8C\x89\x98_\x99\x8A\x94a\x1FLV[\x90\x81\x90\x15a\n\x88WP`\x08\x86\x10\x15a\ntW\x8Aa\n@\x91\x88\x8Ca\x1D\x85V[\x91P\x15a\n`W\x89\x89\x8Ca\n\"\x93a\nX\x8B\x9Aa\x1DwV[\x99\x8A\x94a\x1FLV[cO\xFCI?`\xE0\x1B_R`\x15`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x14`\x04R`$_\xFD[\x93\x99\x96\x97\x92\x98PP\x93\x15a\n\xA4W\x88\x96a\x06\x17a\x05u\x93a\x06\x11V[cO\xFCI?`\xE0\x1B_R`\x16`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x13`\x04R`$_\xFD[\x7F\xC7\xB2\x80\x19\xCC\xFD\xBD0\xFF\xC6YQ\xD9K\xB8\\\x9E+\x844\x11\x1A\0\x0BZ\xFDS<\xE6_W\xA4\x81\x9B\x98\x99\x94\x9A\x97\x95\x9B\x14_\x14a\x0B,WPPP`@\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0B$\x89a\x05u\x95`@\x8DQ\x17\x8DR\x8A\x8Aa!\x97V[\x91PPa\x06\x11V[\x7F^N\xA59>C'\xB3\x01K\xC3/\"d3k\r\x1E\xE8JL\xFD\x19|\x8A\xD7\xE1\xE1h)\xA1j\x81\x03a\x0B\x8BWPPP`\x80\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0Bz\x89a\x05u\x95`\x80\x8DQ\x17\x8DR\x8A\x8Aa!\x19V[\x91\x90`\xC0\x8D\x01R`\xA0\x8C\x01Ra\x06\x11V[\x7Fz\xB1Wt@\xDD{\xED\xF9 \xCBm\xE2\xF9\xFCk\xF7\xBA\x98\xC7\x8C\x85\xA3\xFA\x1F\x83\x11\xAA\xC9^\x17Y\x03a\x0B\xD9WPPa\x01\0\x88Q\x16a\x067W\x88\x96a\x06\x17a\x0B$\x89a\x05u\x95a\x01\0\x8DQ\x17\x8DR\x8A\x8Aa!\x19V[a\x05u\x93Pa\x0B\xF2`\x10\x83a\x06\x17\x93\x8B\x8B\x9D\x96\x9Da\x1F\xACV[a\x06\x11V[\x88\x84\x86\x88\x8D\x8B\x95\x03a\x10nW`@\x84\x01Q\x15a\x10ZW`\x01\x84Q\x16\x15a\x10FW`\x04\x84Q\x16\x15a\x102W`\x08\x84Q\x16\x15a\x10\x1EW`\x10\x84Q\x16\x15a\x10\nW` \x84Q\x16\x15a\x0F\xF6Wa\x0CGa\x1CuV[\x93`\xA0\x81\x01Q\x93`\xC0\x82\x01Q\x15a\x0F\xE2Wa\x0Cc\x85\x88\x85a\x1C\xB7V[5`\xF8\x1C\x94`\x80\x87\x01\x95\x86R`\x15`\xC0\x84\x01Q\x14a\x0FoW[P`\x07\x80` \x84\x01Q\x16\x03a\x0F[W``\x82\x01Q`\x01`\x01`@\x1B\x03\x16\x86R`\x80\x82\x01QQ`0\x81\x01\x91\x90\x82\x81\x11a\x0E\xD4Wa\x0C\xCB\x92a\x0C\xBD\x91\x8A\x87a\x1C\xC3V[\x92\x90` \x89\x01\x936\x91a\x19%V[\x82R`\x80\x83\x01Q` \x01Q`0\x81\x01\x92\x90\x83\x81\x11a\x0E\xD4Wa\r\0\x93a\x0C\xF2\x91\x8B\x88a\x1C\xC3V[\x93\x90`@\x8A\x01\x946\x91a\x19%V[\x83R`\x80\x93\x90\x93\x01Q`@\x01Q\x92`0\x84\x01\x80\x85\x11a\x0E\xD4Wa\r+a\r6\x91a\rC\x96\x8C\x89a\x1C\xC3V[\x93\x8A\x01\x936\x91a\x19%V[\x82RQ\x91Q\x90Q\x91a\x19\xCCV[\x92\x83_R`\x01` R`\xFF`@_ T\x16\x15a\x0FHWQ`\xFF\x16\x93`\x01\x85\x14\x15\x80a\x0F=W[a\x0F.W`\xA0\x81\x01Q`\x01`\x01`\xA0\x1B\x03\x16\x94\x85\x15a\x0F\x1FW`\x02\x14\x80a\x0E\xF7W[a\x0E\xE8Wa\x03\xE8B\x02\x90B\x82\x04a\x03\xE8\x14B\x15\x17\x15a\x0E\xD4WQ`\x01`\x01`@\x1B\x03\x16\x92\x81\x84\x11a\x0E\xB4Wa\r\xCA\x84`\x01`\x01`@\x1B\x03\x80\x93\x16a\x1B8V[\x16\x90\x81\x81\x10\x15a\x0E\x9EWP\x84_R`\x03` R`@_ \x90`\x01\x82\x01\x90\x81T`\xFF\x81`@\x1C\x16a\x0E\x80W`\x01`\x01`@\x1B\x03\x16a\x0EbW\x7Fc#\xF9,a\xA1@w\xF3\xC4,\x97\xE7\xA2+\\\x1A\xD9\xA9\xFE\xBB\x1D}\x02G\xE7-\x9B\0\xC9\x82\"\x93\x86` \x99\x94\x89\x97\x94a\x0EW\x94`\x01`\x01`@\x1B\x03\x19\x82T\x16\x17\x90UU`@Q\x93\x84\x93\x84R`@\x8A\x85\x01R`@\x84\x01\x91a\x19\xACV[\x03\x90\xA3`@Q\x90\x81R\xF3[cE\xED\x80\xE9`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x88\x16`\x04R`$\x90\xFD[c\xB6\xFA\x8B\x8B`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x89\x16`\x04R`$\x90\xFD[\x90c$s\r\xEF`\xE2\x1B_R`\x04R`$R`D_\xFD[P`\x01`\x01`@\x1B\x03\x83c)\xD1\r#`\xE2\x1B_R\x16`\x04R`$R`D_\xFD[cNH{q`\xE0\x1B_R`\x11`\x04R`$_\xFD[cV\xDC\x1D1`\xE1\x1B_R`\x04_\xFD[P\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x15a\r\x8BV[c\"\xFAm\xE1`\xE1\x1B_R`\x04_\xFD[cC\x8CHs`\xE0\x1B_R`\x04_\xFD[P`\x02\x85\x14\x15a\riV[\x83cM\xED\xFA\xBB`\xE1\x1B_R`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x19`\x04R`$_\xFD[`\x01\x81\x01\x90\x81\x81\x11a\x0E\xD4W`\x15\x81\x01\x80\x91\x11a\x0E\xD4Wa\x0F\x91\x91\x89\x86a\x1C\xC3V[k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19\x915\x91\x82\x16\x91`\x14\x82\x10a\x0F\xBDW[PP\x81\x1C`\xA0\x87\x01R\x87a\x0C|V[k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19`\x14\x92\x90\x92\x03`\x03\x1B\x82\x90\x1B\x16\x16\x90P\x88\x80a\x0F\xAEV[cO\xFCI?`\xE0\x1B_R`\x18`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x0B`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\n`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\t`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x08`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x07`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x06`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x05`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x04\x80R`$_\xFD[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x03`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x02`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x01`\x04R`$_\xFD[\x91PPa\x10\xF5\x82_\x92\x87\x86a\x1C\xC3V[`\x01`\x01`\xC8\x1B\x03\x19\x915\x91\x82\x16\x91`\x07\x82\x10a\x11,W[PP`\x01`\x01`\xC8\x1B\x03\x19\x16f\x04\"%\x08\t\xC1\x15`\xCD\x1B\x14\x15\x86a\x04\xB5V[`\x01`\x01`\xC8\x1B\x03\x19`\x07\x92\x90\x92\x03`\x03\x1B\x82\x90\x1B\x16\x16\x90P\x86\x80a\x11\rV[`\xFF_a\x04\x9BV[\x90Pa\x08\xADW`\xD2\x815`\xF8\x1C\x14\x84a\x04\x90V[cO\xFCI?`\xE0\x1B_R_`\x04R`$_\xFD[c\t\xBD\xE39`\xE0\x1B_R`\x04_\xFD[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xE6\xBA\x9ESO\x16L)\x82\x9D\xC9j\r\xE4\xAB\xE2.\t$mL8\xF4\x9C\x17\x024:V*L\xB8`$R`D_\xFD[c\xD9<\x06e`\xE0\x1B_R`\x04_\xFD[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q_\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x12\x03a\x18\xC1V[`\x045_R_` R`@_ \x90`\x01\x80`\xA0\x1B\x03\x16_R` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W3_\x90\x81R\x7F!\x19od\nV\xA3uvP\xB7t#\xADj\xC1sY\xE9\x03\x1D\xE03T,\xC6\xD8\x07\x03\xB6\xB6\xFB` R`@\x90 T`\xFF\x16\x15a\x12\xC3W`\x02T`\xFF\x81`@\x1C\x16a\x11\xC1W`\x01`@\x1B\x90`\xFF`@\x1B\x19\x16\x17`\x02U\x7Fb\xE7\x8C\xEA\x01\xBE\xE3 \xCDNB\x02p\xB5\xEAt\0\r\x11\xB0\xC9\xF7GT\xEB\xDB\xFCTK\x05\xA2X` `@Q3\x81R\xA1\0[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xB5)>!\xDD|\x0E\xBD\x02\xF3\xCA\x03\x0C\x908M^%\xECi^A\xA6\xFF\xC1\xD9B\xB3\x10\xE8z\x81`$R`D_\xFD[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9\x81R\xF3[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x01`\x01`\xA0\x1B\x03a\x13Ua\x18\xABV[\x16_R`\x03` R```@_ `\xFF`\x01\x82T\x92\x01T`@Q\x92\x83R`\x01`\x01`@\x1B\x03\x81\x16` \x84\x01R`@\x1C\x16\x15\x15`@\x82\x01R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `\xFF`\x02T`@\x1C\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01^W``6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x13\xE3\x906\x90`\x04\x01a\x18\xD7V[\x90`$5`\x01`\x01`@\x1B\x03\x81\x11a\x01^Wa\x14\x03\x906\x90`\x04\x01a\x18\xD7V[\x90\x91`D5\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W` \x94a\x14\xC6a\x14L\x7F\x18\x03r\x95\x0F\x1Ag0\x10\xF4\xCB\xC5vV\xD3\x02U\x8A\xFD\xA3\xB61zP\x13\x80\x9E\x0B\xB1\"\xDD\x12\x946\x90`\x04\x01a\x18\xD7V[a\x14Ta\x1A\x84V[a\x14\xB8a\x14{a\x14e6\x87\x89a\x19%V[a\x14p6\x8B\x8Da\x19%V[a\x01\xD86\x86\x88a\x19%V[\x98\x89\x98\x89_R`\x01\x8CR`@_ `\x01`\xFF\x19\x82T\x16\x17\x90Ua\x14\xAB`@Q\x98\x89\x98``\x8AR``\x8A\x01\x91a\x19\xACV[\x91\x87\x83\x03\x8D\x89\x01Ra\x19\xACV[\x91\x84\x83\x03`@\x86\x01Ra\x19\xACV[\x03\x90\xA2`@Q\x90\x81R\xF3[4a\x01^W_6`\x03\x19\x01\x12a\x01^Wa\x14\xE9a\x1A\x84V[`\x02T`\xFF\x81`@\x1C\x16\x15a\x15.W`\xFF`@\x1B\x19\x16`\x02U\x7F]\xB9\xEE\nI[\xF2\xE6\xFF\x9C\x91\xA7\x83L\x1B\xA4\xFD\xD2D\xA5\xE8\xAANS{\xD3\x8A\xEA\xE4\xB0s\xAA` `@Q3\x81R\xA1\0[c\x8D\xFC +`\xE0\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x15Va\x18\xC1V[3`\x01`\x01`\xA0\x1B\x03\x82\x16\x03a\x15rWa\x03T\x90`\x045a\x1B\xF5V[c3K\xD9\x19`\xE1\x1B_R`\x04_\xFD[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x03T`\x045a\x15\xA0a\x18\xC1V[\x90a\x15\xB9a\x03J\x82_R_` R`\x01`@_ \x01T\x90V[a\x1BmV[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W` a\x01\xDE`\x045_R_` R`\x01`@_ \x01T\x90V[4a\x01^W_6`\x03\x19\x01\x12a\x01^W` `@Q\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8\x81R\xF3[4a\x01^W`@6`\x03\x19\x01\x12a\x01^Wa\x16;a\x18\xABV[`$5\x90`\x01`\x01`@\x1B\x03\x82\x16\x82\x03a\x01^W`\x01\x80`\xA0\x1B\x03\x16_R`\x03` R`@_ a\x03\xE8B\x02B\x81\x04a\x03\xE8\x14B\x15\x17\x15a\x0E\xD4W` \x92`\x02T`\xFF\x81`@\x1C\x16\x15\x93\x84a\x16\xFCW[\x84a\x16\xE5W[\x84a\x16\xCCW[P\x83a\x16\xABW[PPP`@Q\x90\x15\x15\x81R\xF3[`\x01`\x01`@\x1B\x03\x80\x93\x94Pa\x16\xC2\x92\x91\x16a\x1B8V[\x16\x11\x82\x80\x80a\x16\x9EV[\x90\x93PT_R`\x01\x84R`\xFF`@_ T\x16\x92\x85a\x16\x97V[`\x01\x81\x01T`\x01`\x01`@\x1B\x03\x16\x84\x10\x94Pa\x16\x91V[`\x01\x81\x01T`@\x1C`\xFF\x16\x15\x94Pa\x16\x8BV[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045`\x01`\x01`@\x1B\x03\x81\x11a\x01^W6`#\x82\x01\x12\x15a\x01^W\x80`\x04\x015\x90`\x01`\x01`@\x1B\x03\x82\x11a\x01^W`$\x81\x01\x90`$6\x91\x84`\x05\x1B\x01\x01\x11a\x01^W3_\x90\x81R\x7F\xD2T@\xBF\xB1\xBF\x0BI\xFD\xBC\x97W\xF0\xBB\xB2\x98y\xA4L\x99vuf\x0B\xCFY\xBE]\xE7\x05_s` R`@\x90 T`\xFF\x16\x15a\x18!W_[\x82\x81\x10a\x17\xA5W\0[`\x01\x90`\x01`\x01`\xA0\x1B\x03a\x17\xC3a\x17\xBE\x83\x87\x87a\x19\x88V[a\x19\x98V[\x16_R`\x03` R\x81`@_ \x01`\x01`@\x1B`\xFF`@\x1B\x19\x82T\x16\x17\x90U\x81\x80`\xA0\x1B\x03a\x17\xF6a\x17\xBE\x83\x87\x87a\x19\x88V[\x16\x7F\x99\xA7\x05\xA3\xC2\xC33\x9D\0Q\xF5k6\xA6\x0F\xEF\x91\xE3\x01B\xC93S\0&\x17\x99\x9F'\xAE\xC4\xAF_\x80\xA2\x01a\x17\x9CV[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\xE2\x10L\xEB\xA8\xCCl\x14\xF6\xE8|I\x8D\x1A\x0F\xCB\x8B\xE1?\xDF\xBF\x8E\x06\xF3\x86\x9B\n\xC2d\xE5\xD0\xD9`$R`D_\xFD[4a\x01^W` 6`\x03\x19\x01\x12a\x01^W`\x045\x90c\xFF\xFF\xFF\xFF`\xE0\x1B\x82\x16\x80\x92\x03a\x01^W` \x91cye\xDB\x0B`\xE0\x1B\x81\x14\x90\x81\x15a\x18\x9AW[P\x15\x15\x81R\xF3[c\x01\xFF\xC9\xA7`\xE0\x1B\x14\x90P\x83a\x18\x93V[`\x045\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01^WV[`$5\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01^WV[\x91\x81`\x1F\x84\x01\x12\x15a\x01^W\x825\x91`\x01`\x01`@\x1B\x03\x83\x11a\x01^W` \x83\x81\x86\x01\x95\x01\x01\x11a\x01^WV[\x90`\x1F\x80\x19\x91\x01\x16\x81\x01\x90\x81\x10`\x01`\x01`@\x1B\x03\x82\x11\x17a\x10\x95W`@RV[\x92\x91\x92`\x01`\x01`@\x1B\x03\x82\x11a\x10\x95W`@Q\x91a\x19N`\x1F\x82\x01`\x1F\x19\x16` \x01\x84a\x19\x04V[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01^W\x82\x81` \x93\x84_\x96\x017\x01\x01RV[\x90\x80`\x1F\x83\x01\x12\x15a\x01^W\x81` a\x19\x85\x935\x91\x01a\x19%V[\x90V[\x91\x90\x81\x10\x15a\x08\xADW`\x05\x1B\x01\x90V[5`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01^W\x90V[\x90\x80` \x93\x92\x81\x84R\x84\x84\x017_\x82\x82\x01\x84\x01R`\x1F\x01`\x1F\x19\x16\x01\x01\x90V[\x91`0\x83Q\x14\x80\x15\x90a\x1AxW[\x80\x15a\x1AlW[a\x1A]W` \x91\x82a\x1AW\x92`@\x80Q\x95\x86\x94\x81\x80\x87\x01\x99\x7F\x93\x88\xD9Jw<\xA0\x17\xA6j\xADv\xDA\xE2\xDD;\xF7u\xF4M+u\xEF\x0B\xDDw\0{z\x1B\ne\x8BR\x80Q\x91\x82\x91\x01\x85\x89\x01^\x86\x01\x90\x83\x82\x01_\x81R\x81Q\x93\x84\x92\x01\x90^\x01\x01\x90_\x82R\x80Q\x92\x83\x91\x01\x82^\x01_\x81R\x03`\x1F\x19\x81\x01\x83R\x82a\x19\x04V[Q\x90 \x90V[c\x1B\xDA\0\x83`\xE1\x1B_R`\x04_\xFD[P`0\x81Q\x14\x15a\x19\xE1V[P`0\x82Q\x14\x15a\x19\xDAV[3_\x90\x81R\x7F\x9F\x02\xF9\xFF\x10\xB6sW\x9CT\x9D\xE5U\x9Ar(\xFB\x8B\xA7\xC3\xD8\x01\xE6\xCEa\x92\xF2\xDC\xA4_\x9FM` R`@\x90 T`\xFF\x16\x15a\x1A\xBCWV[c\xE2Q}?`\xE0\x1B_R3`\x04R\x7F\x05\x95\x84\x0Cjsx\x1D<\x11\x0E\xFF\x92\xB7p\xEC\x18\xDDS\xE4BM\xED\xB4\xAA/%\x8B[a-\xD8`$R`D_\xFD[_\x81\x81R` \x81\x81R`@\x80\x83 3\x84R\x90\x91R\x90 T`\xFF\x16\x15a\x1B\x15WPV[c\xE2Q}?`\xE0\x1B_R3`\x04R`$R`D_\xFD[\x91\x90\x82\x01\x80\x92\x11a\x0E\xD4WV[a\x19\x85\x91`\x01`\x01`@\x1B\x03\x80a\x1BQ\x93\x16\x91\x16a\x1B+V[`\x01`\x01`@\x1B\x03\x80\x82\x10\x91\x18\x02`\x01`\x01`@\x1B\x03\x18a\x1C\xDBV[_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x86\x16\x84R\x90\x91R\x90 T`\xFF\x16a\x1B\xEFW_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x95\x90\x95\x16\x80\x84R\x94\x90\x91R\x81 \x80T`\xFF\x19\x16`\x01\x17\x90U3\x92\x91\x90\x7F/\x87\x88\x11~~\xFF\x1D\x82\xE9&\xECyI\x01\xD1|x\x02JP'\t@0E@\xA73eo\r\x90\x80\xA4`\x01\x90V[PP_\x90V[_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x86\x16\x84R\x90\x91R\x90 T`\xFF\x16\x15a\x1B\xEFW_\x81\x81R` \x81\x81R`@\x80\x83 `\x01`\x01`\xA0\x1B\x03\x95\x90\x95\x16\x80\x84R\x94\x90\x91R\x81 \x80T`\xFF\x19\x16\x90U3\x92\x91\x90\x7F\xF69\x1F\\2\xD9\xC6\x9D*G\xEAg\x0BD)t\xB595\xD1\xED\xC7\xFDd\xEB!\xE0G\xA89\x17\x1B\x90\x80\xA4`\x01\x90V[`@Q\x90`\xC0\x82\x01\x82\x81\x10`\x01`\x01`@\x1B\x03\x82\x11\x17a\x10\x95W`@R_`\xA0\x83\x82\x81R``` \x82\x01R```@\x82\x01R``\x80\x82\x01R\x82`\x80\x82\x01R\x01RV[\x90\x82\x10\x15a\x08\xADW\x01\x90V[\x90\x93\x92\x93\x84\x83\x11a\x01^W\x84\x11a\x01^W\x81\x01\x92\x03\x90V[`\x01`\x01`@\x1B\x03\x81\x11a\x1C\xF5W`\x01`\x01`@\x1B\x03\x16\x90V[c\x06\xDF\xCCe`\xE4\x1B_R`@`\x04R`$R`D_\xFD[_\x19\x81\x01\x91\x90\x82\x11a\x0E\xD4WV[\x91\x90\x82\x03\x91\x82\x11a\x0E\xD4WV[\x91\x80\x93\x91a\x1D4\x93a\x1D\x85V[\x93\x90\x91\x93\x91a\x1DD\x81\x94\x86a\x1D\x1AV[\x90`\x18\x81\x10\x15a\x1D\\WP`\xFF`\x01[\x16\x03a\x10\xD1WV[a\x01\0\x11\x15a\x1DnW`\xFF`\x02a\x1DTV[`\xFF`\x03a\x1DTV[_\x19\x81\x14a\x0E\xD4W`\x01\x01\x90V[\x91\x83\x94\x93\x91a\x1D\x93\x93a\x1E-V[\x90\x81\x93\x92\x93\x94`\x02\x82\x95\x03a\x1D\xCFW\x82a\x1D\xAC\x91a\x1D\x1AV[\x81\x11a\x1D\xBBWa\x19\x85\x91a\x1B+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1E`\x04R`$_\xFD[\x91\x83\x94\x93\x91a\x1D\xF1\x93a\x1E-V[\x90\x81\x93\x92\x93\x94`\x03\x82\x95\x03a\x1E\nW\x82a\x1D\xAC\x91a\x1D\x1AV[cO\xFCI?`\xE0\x1B_R`\x1F`\x04R`$_\xFD[`\xFF\x81\x11a\x0E\xD4W`\x01\x90\x1B\x90V[\x92\x90\x93\x91\x81\x81\x10\x15a\x1F8Wa\x1ED\x81\x86\x86a\x1C\xB7V[5\x94`\x1F\x86`\xFD\x1C\x96`\xF8\x1C\x16`\x01\x83\x01\x80\x93\x11a\x0E\xD4W\x82`\x18\x82\x10a\x1F.WP`\x1F\x81\x14\x80a\x1F\x1AW[a\x1F\x0FW`\x1B\x81\x11a\x1E\xFBW`\x17\x19\x81\x01\x90\x81\x11a\x0E\xD4W\x82a\x1E\x95a\x1E\x9B\x92a\x1E\x1EV[\x94a\x1D\x1AV[\x83\x11a\x1E\xE7W\x93_\x94_\x91[\x84\x83\x10a\x1E\xBBWPPP\x90a\x19\x85\x91a\x1B+V[\x90\x91\x95`\x01\x90a\x1E\xD5a\x1E\xCE\x89\x87a\x1B+V[\x85\x85a\x1C\xB7V[5`\xF8\x1C\x90`\x08\x1B\x17\x96\x01\x91\x90a\x1E\xA7V[cO\xFCI?`\xE0\x1B_R`\x1D`\x04R`$_\xFD[cO\xFCI?`\xE0\x1B_R`\x1C`\x04R`$_\xFD[PP\x92PP_\x19\x91\x90V[P`\x04\x87\x14\x80a\x1EpWP`\x05\x87\x14a\x1EpV[\x90\x95P\x93\x92PPPV[cO\xFCI?`\xE0\x1B_R`\x1B`\x04R`$_\xFD[\x93\x90\x92\x91\x95\x94_\x19\x82\x03a\x1F\xA3WPP\x84\x10\x15a\x1F\x8FW\x83a\x1Fp\x91`\xFF\x93a\x1C\xB7V[5`\xF8\x1C\x14a\x1F\x7FW`\x01\x91\x90V[`\x01\x82\x01\x80\x92\x11a\x0E\xD4W_\x91\x90V[cO\xFCI?`\xE0\x1B_R`!`\x04R`$_\xFD[\x10\x94\x93\x92PPPV[\x92\x91\x82a\x1F\xBD\x91\x95\x92\x95\x86\x86a\x1E-V[\x94\x90\x94\x95`\x02\x83\x14\x80\x15a!\x0FW[\x15a \x02WPPPP\x82a\x1F\xDF\x91a\x1D\x1AV[\x81\x11a\x1F\xEEWa\x19\x85\x91a\x1B+V[cO\xFCI?`\xE0\x1B_R` `\x04R`$_\xFD[\x90\x92\x94`\x04\x83\x95\x93\x98\x97\x98\x14\x80\x15a!\x05W[\x80\x15a \xFBW[a )W[PPPPPPV[\x85\x97\x93\x95\x96\x91\x92\x94\x96\x15a \xE7W`\x05\x96a a\x91`\x06\x82\x03a \xDBWP`\x01\x92\x93\x94\x95\x97\x91\x90[\x83\x89_\x94\x85\x93\x14\x98[\x88\x8Ba\x1FLV[\x90\x81\x90\x15a \xC6WP\x94\x80\x94\x93\x92\x91a \x87\x89\x97\x88a \x7F\x8Da\x1D\x0CV[\x91\x88\x8Ca\x1F\xACV[\x91a \xA9W[\x91a \x9Aa a\x93a\x1DwV[\x92\x91\x90\x80\x94\x95\x96\x97\x84\x92a ZV[\x90a \xC0\x90\x87a \xB8\x8Ca\x1D\x0CV[\x91\x87\x8Ba\x1F\xACV[\x90a \x8DV[\x98PPPP\x93PPPP_\x80\x80\x80\x80\x80a !V[\x92\x93\x94\x95\x97\x91\x90a QV[cO\xFCI?`\xE0\x1B_R`\"`\x04R`$_\xFD[P`\x06\x85\x14a \x1CV[P`\x05\x85\x14a \x15V[P`\x03\x83\x14a\x1F\xCCV[\x92\x91\x90\x82\x82\x10\x80a!\x7FW[a!hWa!2\x93a\x1D\x85V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a!\\W[Pa!HWV[cO\xFCI?`\xE0\x1B_R`\x17`\x04R`$_\xFD[a\x02\0\x91P\x11_a!AV[P\x80\x92P`\x01\x91P\x01\x80\x91\x11a\x0E\xD4W_\x91_\x91\x90V[P`\xF6a!\x8D\x83\x83\x87a\x1C\xB7V[5`\xF8\x1C\x14a!%V[\x92\x91\x90\x82\x82\x10\x80a!\xD1W[a!hWa!\xB0\x93a\x1D\x85V[\x91\x92\x90\x91\x90\x82\x15\x83\x81\x15a!\xC5WPa!HWV[a\x04\0\x91P\x11_a!AV[P`\xF6a!\xDF\x83\x83\x87a\x1C\xB7V[5`\xF8\x1C\x14a!\xA3V",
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
    /**Custom error with signature `InvalidProof()` and selector `0x09bde339`.
    ```solidity
    error InvalidProof();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidProof;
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
        impl ::core::convert::From<InvalidProof> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidProof) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidProof {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidProof {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidProof()";
            const SELECTOR: [u8; 4] = [9u8, 189u8, 227u8, 57u8];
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
    constructor(address admin, uint64 maxAgeMs_, bool acceptsKmsSealedKeys_);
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
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address, u64, bool);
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
                    (value.admin, value.maxAgeMs_, value.acceptsKmsSealedKeys_)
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
    /**Function with signature `REGISTRAR_ROLE()` and selector `0xf68e9553`.
    ```solidity
    function REGISTRAR_ROLE() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct REGISTRAR_ROLECall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`REGISTRAR_ROLE()`](REGISTRAR_ROLECall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct REGISTRAR_ROLEReturn {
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
            impl ::core::convert::From<REGISTRAR_ROLECall> for UnderlyingRustTuple<'_> {
                fn from(value: REGISTRAR_ROLECall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for REGISTRAR_ROLECall {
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
            impl ::core::convert::From<REGISTRAR_ROLEReturn> for UnderlyingRustTuple<'_> {
                fn from(value: REGISTRAR_ROLEReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for REGISTRAR_ROLEReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for REGISTRAR_ROLECall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "REGISTRAR_ROLE()";
            const SELECTOR: [u8; 4] = [246u8, 142u8, 149u8, 83u8];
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
                        let r: REGISTRAR_ROLEReturn = r.into();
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
                        let r: REGISTRAR_ROLEReturn = r.into();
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
    ///Container for all the [`ZkvmTeeTrustedRegistrarRegistry`](self) function calls.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeTrustedRegistrarRegistryCalls {
        #[allow(missing_docs)]
        ACCEPTS_KMS_SEALED_KEYS(ACCEPTS_KMS_SEALED_KEYSCall),
        #[allow(missing_docs)]
        DEFAULT_ADMIN_ROLE(DEFAULT_ADMIN_ROLECall),
        #[allow(missing_docs)]
        PAUSER_ROLE(PAUSER_ROLECall),
        #[allow(missing_docs)]
        POLICY_ROLE(POLICY_ROLECall),
        #[allow(missing_docs)]
        REGISTRAR_ROLE(REGISTRAR_ROLECall),
        #[allow(missing_docs)]
        REVOKER_ROLE(REVOKER_ROLECall),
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
    impl ZkvmTeeTrustedRegistrarRegistryCalls {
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
            [63u8, 75u8, 168u8, 58u8],
            [79u8, 108u8, 24u8, 125u8],
            [92u8, 151u8, 90u8, 187u8],
            [115u8, 108u8, 13u8, 91u8],
            [124u8, 74u8, 202u8, 191u8],
            [132u8, 86u8, 203u8, 89u8],
            [145u8, 209u8, 72u8, 84u8],
            [162u8, 23u8, 253u8, 223u8],
            [163u8, 116u8, 127u8, 239u8],
            [187u8, 99u8, 11u8, 2u8],
            [213u8, 71u8, 116u8, 31u8],
            [216u8, 228u8, 134u8, 137u8],
            [226u8, 171u8, 65u8, 128u8],
            [230u8, 58u8, 177u8, 233u8],
            [232u8, 127u8, 188u8, 49u8],
            [246u8, 142u8, 149u8, 83u8],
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
            ::core::stringify!(unpause),
            ::core::stringify!(allowMeasurement),
            ::core::stringify!(paused),
            ::core::stringify!(signers),
            ::core::stringify!(REVOKER_ROLE),
            ::core::stringify!(pause),
            ::core::stringify!(hasRole),
            ::core::stringify!(DEFAULT_ADMIN_ROLE),
            ::core::stringify!(register),
            ::core::stringify!(setMaxAge),
            ::core::stringify!(revokeRole),
            ::core::stringify!(maxAgeMs),
            ::core::stringify!(disallowMeasurement),
            ::core::stringify!(PAUSER_ROLE),
            ::core::stringify!(ACCEPTS_KMS_SEALED_KEYS),
            ::core::stringify!(REGISTRAR_ROLE),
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
            <unpauseCall as alloy_sol_types::SolCall>::SIGNATURE,
            <allowMeasurementCall as alloy_sol_types::SolCall>::SIGNATURE,
            <pausedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <signersCall as alloy_sol_types::SolCall>::SIGNATURE,
            <REVOKER_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <pauseCall as alloy_sol_types::SolCall>::SIGNATURE,
            <hasRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <registerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <setMaxAgeCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokeRoleCall as alloy_sol_types::SolCall>::SIGNATURE,
            <maxAgeMsCall as alloy_sol_types::SolCall>::SIGNATURE,
            <disallowMeasurementCall as alloy_sol_types::SolCall>::SIGNATURE,
            <PAUSER_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
            <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::SIGNATURE,
            <REGISTRAR_ROLECall as alloy_sol_types::SolCall>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for ZkvmTeeTrustedRegistrarRegistryCalls {
        const NAME: &'static str = "ZkvmTeeTrustedRegistrarRegistryCalls";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 25usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::ACCEPTS_KMS_SEALED_KEYS(_) => {
                    <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::DEFAULT_ADMIN_ROLE(_) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::PAUSER_ROLE(_) => <PAUSER_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
                Self::POLICY_ROLE(_) => <POLICY_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
                Self::REGISTRAR_ROLE(_) => {
                    <REGISTRAR_ROLECall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::REVOKER_ROLE(_) => <REVOKER_ROLECall as alloy_sol_types::SolCall>::SELECTOR,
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
                ZkvmTeeTrustedRegistrarRegistryCalls,
            >] = &[
                {
                    fn supportsInterface(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeTrustedRegistrarRegistryCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn revoke(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <revokeCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::revoke)
                    }
                    revoke
                },
                {
                    fn isActive(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <isActiveCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::isActive)
                    }
                    isActive
                },
                {
                    fn POLICY_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::POLICY_ROLE)
                    }
                    POLICY_ROLE
                },
                {
                    fn getRoleAdmin(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <getRoleAdminCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::getRoleAdmin)
                    }
                    getRoleAdmin
                },
                {
                    fn grantRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <grantRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::grantRole)
                    }
                    grantRole
                },
                {
                    fn renounceRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <renounceRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::renounceRole)
                    }
                    renounceRole
                },
                {
                    fn unpause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <unpauseCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::unpause)
                    }
                    unpause
                },
                {
                    fn allowMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <allowMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeTrustedRegistrarRegistryCalls::allowMeasurement)
                    }
                    allowMeasurement
                },
                {
                    fn paused(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <pausedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::paused)
                    }
                    paused
                },
                {
                    fn signers(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <signersCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::signers)
                    }
                    signers
                },
                {
                    fn REVOKER_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::REVOKER_ROLE)
                    }
                    REVOKER_ROLE
                },
                {
                    fn pause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <pauseCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::pause)
                    }
                    pause
                },
                {
                    fn hasRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <hasRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::hasRole)
                    }
                    hasRole
                },
                {
                    fn DEFAULT_ADMIN_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryCalls::DEFAULT_ADMIN_ROLE,
                            )
                    }
                    DEFAULT_ADMIN_ROLE
                },
                {
                    fn register(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <registerCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::register)
                    }
                    register
                },
                {
                    fn setMaxAge(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <setMaxAgeCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::setMaxAge)
                    }
                    setMaxAge
                },
                {
                    fn revokeRole(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <revokeRoleCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::revokeRole)
                    }
                    revokeRole
                },
                {
                    fn maxAgeMs(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <maxAgeMsCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::maxAgeMs)
                    }
                    maxAgeMs
                },
                {
                    fn disallowMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <disallowMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryCalls::disallowMeasurement,
                            )
                    }
                    disallowMeasurement
                },
                {
                    fn PAUSER_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryCalls::PAUSER_ROLE)
                    }
                    PAUSER_ROLE
                },
                {
                    fn ACCEPTS_KMS_SEALED_KEYS(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <ACCEPTS_KMS_SEALED_KEYSCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryCalls::ACCEPTS_KMS_SEALED_KEYS,
                            )
                    }
                    ACCEPTS_KMS_SEALED_KEYS
                },
                {
                    fn REGISTRAR_ROLE(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <REGISTRAR_ROLECall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeTrustedRegistrarRegistryCalls::REGISTRAR_ROLE)
                    }
                    REGISTRAR_ROLE
                },
                {
                    fn nitroMeasurement(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <nitroMeasurementCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ZkvmTeeTrustedRegistrarRegistryCalls::nitroMeasurement)
                    }
                    nitroMeasurement
                },
                {
                    fn isMeasurementAllowed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryCalls>
                    {
                        <isMeasurementAllowedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryCalls::isMeasurementAllowed,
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
                Self::DEFAULT_ADMIN_ROLE(inner) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::PAUSER_ROLE(inner) => {
                    <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::POLICY_ROLE(inner) => {
                    <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::REGISTRAR_ROLE(inner) => {
                    <REGISTRAR_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::REVOKER_ROLE(inner) => {
                    <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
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
                Self::DEFAULT_ADMIN_ROLE(inner) => {
                    <DEFAULT_ADMIN_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::PAUSER_ROLE(inner) => {
                    <PAUSER_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::POLICY_ROLE(inner) => {
                    <POLICY_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::REGISTRAR_ROLE(inner) => {
                    <REGISTRAR_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::REVOKER_ROLE(inner) => {
                    <REVOKER_ROLECall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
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
    ///Container for all the [`ZkvmTeeTrustedRegistrarRegistry`](self) custom errors.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeTrustedRegistrarRegistryErrors {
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
        InvalidProof(InvalidProof),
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
    impl ZkvmTeeTrustedRegistrarRegistryErrors {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [9u8, 189u8, 227u8, 57u8],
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
            ::core::stringify!(InvalidProof),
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
            <InvalidProof as alloy_sol_types::SolError>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for ZkvmTeeTrustedRegistrarRegistryErrors {
        const NAME: &'static str = "ZkvmTeeTrustedRegistrarRegistryErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 17usize;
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
                Self::InvalidProof(_) => <InvalidProof as alloy_sol_types::SolError>::SELECTOR,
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
                ZkvmTeeTrustedRegistrarRegistryErrors,
            >] = &[
                {
                    fn InvalidProof(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <InvalidProof as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::InvalidProof)
                    }
                    InvalidProof
                },
                {
                    fn InvalidPcr(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <InvalidPcr as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::InvalidPcr)
                    }
                    InvalidPcr
                },
                {
                    fn BindingMismatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <BindingMismatch as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::BindingMismatch)
                    }
                    BindingMismatch
                },
                {
                    fn AlreadyRegistered(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <AlreadyRegistered as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::AlreadyRegistered,
                            )
                    }
                    AlreadyRegistered
                },
                {
                    fn NoSigner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <NoSigner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::NoSigner)
                    }
                    NoSigner
                },
                {
                    fn MalformedDocument(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <MalformedDocument as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::MalformedDocument,
                            )
                    }
                    MalformedDocument
                },
                {
                    fn AccessControlBadConfirmation(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <AccessControlBadConfirmation as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::AccessControlBadConfirmation,
                            )
                    }
                    AccessControlBadConfirmation
                },
                {
                    fn SafeCastOverflowedUintDowncast(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <SafeCastOverflowedUintDowncast as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::SafeCastOverflowedUintDowncast,
                            )
                    }
                    SafeCastOverflowedUintDowncast
                },
                {
                    fn InvalidMaxAge(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <InvalidMaxAge as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::InvalidMaxAge)
                    }
                    InvalidMaxAge
                },
                {
                    fn ExpectedPause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <ExpectedPause as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::ExpectedPause)
                    }
                    ExpectedPause
                },
                {
                    fn Expired(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <Expired as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::Expired)
                    }
                    Expired
                },
                {
                    fn MeasurementNotAllowed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <MeasurementNotAllowed as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::MeasurementNotAllowed,
                            )
                    }
                    MeasurementNotAllowed
                },
                {
                    fn IssuedInFuture(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <IssuedInFuture as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::IssuedInFuture)
                    }
                    IssuedInFuture
                },
                {
                    fn KmsSealedKeyNotAccepted(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <KmsSealedKeyNotAccepted as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::KmsSealedKeyNotAccepted,
                            )
                    }
                    KmsSealedKeyNotAccepted
                },
                {
                    fn Revoked(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <Revoked as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::Revoked)
                    }
                    Revoked
                },
                {
                    fn EnforcedPause(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <EnforcedPause as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(ZkvmTeeTrustedRegistrarRegistryErrors::EnforcedPause)
                    }
                    EnforcedPause
                },
                {
                    fn AccessControlUnauthorizedAccount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ZkvmTeeTrustedRegistrarRegistryErrors>
                    {
                        <AccessControlUnauthorizedAccount as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ZkvmTeeTrustedRegistrarRegistryErrors::AccessControlUnauthorizedAccount,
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
                Self::InvalidProof(inner) => {
                    <InvalidProof as alloy_sol_types::SolError>::abi_encoded_size(inner)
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
                Self::InvalidProof(inner) => {
                    <InvalidProof as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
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
    impl ZkvmTeeTrustedRegistrarRegistryErrors {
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
        /**Creates a [`InvalidProof`] error.

        ```solidity
        error InvalidProof()
        ```*/
        #[inline]
        pub fn invalid_proof() -> Self {
            Self::InvalidProof(InvalidProof)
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
    ///Container for all the [`ZkvmTeeTrustedRegistrarRegistry`](self) events.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum ZkvmTeeTrustedRegistrarRegistryEvents {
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
    impl ZkvmTeeTrustedRegistrarRegistryEvents {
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
    impl alloy_sol_types::SolEventInterface for ZkvmTeeTrustedRegistrarRegistryEvents {
        const NAME: &'static str = "ZkvmTeeTrustedRegistrarRegistryEvents";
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
    impl alloy_sol_types::private::IntoLogData for ZkvmTeeTrustedRegistrarRegistryEvents {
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
    impl ZkvmTeeTrustedRegistrarRegistryEvents {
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
    /**Creates a new wrapper around an on-chain [`ZkvmTeeTrustedRegistrarRegistry`](self) contract instance.

    See the [wrapper's documentation](`ZkvmTeeTrustedRegistrarRegistryInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> ZkvmTeeTrustedRegistrarRegistryInstance<P, N> {
        ZkvmTeeTrustedRegistrarRegistryInstance::<P, N>::new(address, __provider)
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
    ) -> impl ::core::future::Future<
        Output = alloy_contract::Result<ZkvmTeeTrustedRegistrarRegistryInstance<P, N>>,
    > {
        ZkvmTeeTrustedRegistrarRegistryInstance::<P, N>::deploy(
            __provider,
            admin,
            maxAgeMs_,
            acceptsKmsSealedKeys_,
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
    ) -> alloy_contract::RawCallBuilder<P, N> {
        ZkvmTeeTrustedRegistrarRegistryInstance::<P, N>::deploy_builder(
            __provider,
            admin,
            maxAgeMs_,
            acceptsKmsSealedKeys_,
        )
    }
    /**A [`ZkvmTeeTrustedRegistrarRegistry`](self) instance.

    Contains type-safe methods for interacting with an on-chain instance of the
    [`ZkvmTeeTrustedRegistrarRegistry`](self) contract located at a given `address`, using a given
    provider `P`.

    If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
    documentation on how to provide it), the `deploy` and `deploy_builder` methods can
    be used to deploy a new instance of the contract.

    See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct ZkvmTeeTrustedRegistrarRegistryInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for ZkvmTeeTrustedRegistrarRegistryInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("ZkvmTeeTrustedRegistrarRegistryInstance")
                .field(&self.address)
                .finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ZkvmTeeTrustedRegistrarRegistryInstance<P, N>
    {
        /**Creates a new wrapper around an on-chain [`ZkvmTeeTrustedRegistrarRegistry`](self) contract instance.

        See the [wrapper's documentation](`ZkvmTeeTrustedRegistrarRegistryInstance`) for more details.*/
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
        ) -> alloy_contract::Result<ZkvmTeeTrustedRegistrarRegistryInstance<P, N>> {
            let call_builder =
                Self::deploy_builder(__provider, admin, maxAgeMs_, acceptsKmsSealedKeys_);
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
        ) -> alloy_contract::RawCallBuilder<P, N> {
            alloy_contract::RawCallBuilder::new_raw_deploy(
                __provider,
                [
                    &BYTECODE[..],
                    &alloy_sol_types::SolConstructor::abi_encode(&constructorCall {
                        admin,
                        maxAgeMs_,
                        acceptsKmsSealedKeys_,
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
    impl<P: ::core::clone::Clone, N> ZkvmTeeTrustedRegistrarRegistryInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> ZkvmTeeTrustedRegistrarRegistryInstance<P, N> {
            ZkvmTeeTrustedRegistrarRegistryInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ZkvmTeeTrustedRegistrarRegistryInstance<P, N>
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
        ///Creates a new call builder for the [`REGISTRAR_ROLE`] function.
        pub fn REGISTRAR_ROLE(&self) -> alloy_contract::SolCallBuilder<&P, REGISTRAR_ROLECall, N> {
            self.call_builder(&REGISTRAR_ROLECall)
        }
        ///Creates a new call builder for the [`REVOKER_ROLE`] function.
        pub fn REVOKER_ROLE(&self) -> alloy_contract::SolCallBuilder<&P, REVOKER_ROLECall, N> {
            self.call_builder(&REVOKER_ROLECall)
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
        ZkvmTeeTrustedRegistrarRegistryInstance<P, N>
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
