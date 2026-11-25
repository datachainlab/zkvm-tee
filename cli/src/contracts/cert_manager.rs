///Module containing a contract's types and functions.
/**

```solidity
library ICertManager {
    struct VerifiedCert { bool ca; uint64 notAfter; int64 maxPathLen; bytes32 subjectHash; bytes pubKey; }
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod ICertManager {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**```solidity
    struct VerifiedCert { bool ca; uint64 notAfter; int64 maxPathLen; bytes32 subjectHash; bytes pubKey; }
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct VerifiedCert {
        #[allow(missing_docs)]
        pub ca: bool,
        #[allow(missing_docs)]
        pub notAfter: u64,
        #[allow(missing_docs)]
        pub maxPathLen: i64,
        #[allow(missing_docs)]
        pub subjectHash: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub pubKey: alloy::sol_types::private::Bytes,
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
            alloy::sol_types::sol_data::Bool,
            alloy::sol_types::sol_data::Uint<64>,
            alloy::sol_types::sol_data::Int<64>,
            alloy::sol_types::sol_data::FixedBytes<32>,
            alloy::sol_types::sol_data::Bytes,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            bool,
            u64,
            i64,
            alloy::sol_types::private::FixedBytes<32>,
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
        impl ::core::convert::From<VerifiedCert> for UnderlyingRustTuple<'_> {
            fn from(value: VerifiedCert) -> Self {
                (
                    value.ca,
                    value.notAfter,
                    value.maxPathLen,
                    value.subjectHash,
                    value.pubKey,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for VerifiedCert {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    ca: tuple.0,
                    notAfter: tuple.1,
                    maxPathLen: tuple.2,
                    subjectHash: tuple.3,
                    pubKey: tuple.4,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for VerifiedCert {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for VerifiedCert {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.ca,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.notAfter),
                    <alloy::sol_types::sol_data::Int<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.maxPathLen),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.subjectHash),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.pubKey,
                    ),
                )
            }
            #[inline]
            fn stv_abi_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::ENCODED_SIZE {
                    return size;
                }
                let tuple =
                    <UnderlyingRustTuple<'_> as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::abi_encoded_size(&tuple)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <Self as alloy_sol_types::SolStruct>::eip712_hash_struct(self)
            }
            #[inline]
            fn stv_abi_encode_packed_to(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
                let tuple =
                    <UnderlyingRustTuple<'_> as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::abi_encode_packed_to(
                    &tuple, out,
                )
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE {
                    return size;
                }
                let tuple =
                    <UnderlyingRustTuple<'_> as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::abi_packed_encoded_size(
                    &tuple,
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for VerifiedCert {
            type RustType = Self;
            type Token<'a> = <UnderlyingSolTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <Self as alloy_sol_types::SolStruct>::NAME;
            const ENCODED_SIZE: Option<usize> =
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> =
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::valid_token(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                let tuple = <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::detokenize(token);
                <Self as ::core::convert::From<UnderlyingRustTuple<'_>>>::from(tuple)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolStruct for VerifiedCert {
            const NAME: &'static str = "VerifiedCert";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "VerifiedCert(bool ca,uint64 notAfter,int64 maxPathLen,bytes32 subjectHash,bytes pubKey)",
                )
            }
            #[inline]
            fn eip712_components()
            -> alloy_sol_types::private::Vec<alloy_sol_types::private::Cow<'static, str>>
            {
                alloy_sol_types::private::Vec::new()
            }
            #[inline]
            fn eip712_encode_type() -> alloy_sol_types::private::Cow<'static, str> {
                <Self as alloy_sol_types::SolStruct>::eip712_root_type()
            }
            #[inline]
            fn eip712_encode_data(&self) -> alloy_sol_types::private::Vec<u8> {
                [
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::eip712_data_word(
                            &self.ca,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.notAfter)
                        .0,
                    <alloy::sol_types::sol_data::Int<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.maxPathLen)
                        .0,
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.subjectHash)
                        .0,
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::eip712_data_word(
                            &self.pubKey,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for VerifiedCert {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.ca,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.notAfter,
                    )
                    + <alloy::sol_types::sol_data::Int<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.maxPathLen,
                    )
                    + <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.subjectHash,
                    )
                    + <alloy::sol_types::sol_data::Bytes as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.pubKey,
                    )
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.reserve(<Self as alloy_sol_types::EventTopic>::topic_preimage_length(rust));
                <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.ca,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.notAfter,
                    out,
                );
                <alloy::sol_types::sol_data::Int<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.maxPathLen,
                    out,
                );
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.subjectHash,
                    out,
                );
                <alloy::sol_types::sol_data::Bytes as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.pubKey,
                    out,
                );
            }
            #[inline]
            fn encode_topic(rust: &Self::RustType) -> alloy_sol_types::abi::token::WordToken {
                let mut out = alloy_sol_types::private::Vec::new();
                <Self as alloy_sol_types::EventTopic>::encode_topic_preimage(rust, &mut out);
                alloy_sol_types::abi::token::WordToken(alloy_sol_types::private::keccak256(out))
            }
        }
    };
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`ICertManager`](self) contract instance.

    See the [wrapper's documentation](`ICertManagerInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> ICertManagerInstance<P, N> {
        ICertManagerInstance::<P, N>::new(address, __provider)
    }
    /**A [`ICertManager`](self) instance.

    Contains type-safe methods for interacting with an on-chain instance of the
    [`ICertManager`](self) contract located at a given `address`, using a given
    provider `P`.

    If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
    documentation on how to provide it), the `deploy` and `deploy_builder` methods can
    be used to deploy a new instance of the contract.

    See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct ICertManagerInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for ICertManagerInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("ICertManagerInstance")
                .field(&self.address)
                .finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ICertManagerInstance<P, N>
    {
        /**Creates a new wrapper around an on-chain [`ICertManager`](self) contract instance.

        See the [wrapper's documentation](`ICertManagerInstance`) for more details.*/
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
    impl<P: ::core::clone::Clone, N> ICertManagerInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> ICertManagerInstance<P, N> {
            ICertManagerInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        ICertManagerInstance<P, N>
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
        ICertManagerInstance<P, N>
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
library ICertManager {
    struct VerifiedCert {
        bool ca;
        uint64 notAfter;
        int64 maxPathLen;
        bytes32 subjectHash;
        bytes pubKey;
    }
}

interface CertManager {
    error DeprecatedEntrypoint();
    error IncompleteCertChain();
    error InvalidAsn1Length();
    error InvalidAsn1Tag();
    error InvalidAsn1Type();
    error InvalidAsn1Value();
    error InvalidBasicConstraints();
    error InvalidCertAlgorithm();
    error InvalidCertVersion();
    error InvalidExtension();
    error InvalidOwner();
    error InvalidRevoker();
    error InvalidSubjectPublicKey();
    error NotOwner();
    error NotRevoker();
    error UnsupportedAsn1Tag();
    error UnsupportedCriticalExtension();

    event CertRevoked(bytes32 indexed certHash, address indexed account);
    event CertUnrevoked(bytes32 indexed certHash, address indexed account);
    event CertVerified(bytes32 indexed certHash);
    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);
    event RevokerUpdated(address indexed previousRevoker, address indexed newRevoker);

    constructor(address p384Verifier_, address initialOwner, address initialRevoker);

    function BASIC_CONSTRAINTS_OID() external view returns (bytes32);
    function CERT_ALGO_OID() external view returns (bytes32);
    function EC_PUB_KEY_OID() external view returns (bytes32);
    function KEY_USAGE_OID() external view returns (bytes32);
    function ROOT_CA_CERT_HASH() external view returns (bytes32);
    function ROOT_CA_CERT_MAX_PATH_LEN() external view returns (int64);
    function ROOT_CA_CERT_NOT_AFTER() external view returns (uint64);
    function ROOT_CA_CERT_PUB_KEY() external view returns (bytes memory);
    function ROOT_CA_CERT_SUBJECT_HASH() external view returns (bytes32);
    function SECP_384_R1_OID() external view returns (bytes32);
    function computeCertId(bytes memory cert) external pure returns (bytes32);
    function isRevoked(bytes32 certId) external view returns (bool);
    function loadVerified(bytes32 certHash) external view returns (ICertManager.VerifiedCert memory);
    function owner() external view returns (address);
    function p384Verifier() external view returns (address);
    function revokeCert(bytes32 certId) external;
    function revokeCerts(bytes32[] memory certIds) external;
    function revoked(bytes32) external view returns (bool);
    function revoker() external view returns (address);
    function setRevoker(address newRevoker) external;
    function transferOwnership(address newOwner) external;
    function unrevokeCert(bytes32 certId) external;
    function verified(bytes32) external view returns (bytes memory);
    function verifyCACert(bytes memory, bytes32) external pure returns (bytes32);
    function verifyCACertWithHints(bytes memory cert, bytes32 parentCertHash, bytes memory signatureHints) external returns (bytes32);
    function verifyClientCert(bytes memory, bytes32) external pure returns (ICertManager.VerifiedCert memory);
    function verifyClientCertWithHints(bytes memory cert, bytes32 parentCertHash, bytes memory signatureHints) external returns (ICertManager.VerifiedCert memory);
}
```

...which was generated by the following JSON ABI:
```json
[
  {
    "type": "constructor",
    "inputs": [
      {
        "name": "p384Verifier_",
        "type": "address",
        "internalType": "contract IP384Verifier"
      },
      {
        "name": "initialOwner",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "initialRevoker",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "BASIC_CONSTRAINTS_OID",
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
    "name": "CERT_ALGO_OID",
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
    "name": "EC_PUB_KEY_OID",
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
    "name": "KEY_USAGE_OID",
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
    "name": "ROOT_CA_CERT_HASH",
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
    "name": "ROOT_CA_CERT_MAX_PATH_LEN",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "int64",
        "internalType": "int64"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "ROOT_CA_CERT_NOT_AFTER",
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
    "name": "ROOT_CA_CERT_PUB_KEY",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "ROOT_CA_CERT_SUBJECT_HASH",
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
    "name": "SECP_384_R1_OID",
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
    "name": "computeCertId",
    "inputs": [
      {
        "name": "cert",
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
    "name": "isRevoked",
    "inputs": [
      {
        "name": "certId",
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
    "name": "loadVerified",
    "inputs": [
      {
        "name": "certHash",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ICertManager.VerifiedCert",
        "components": [
          {
            "name": "ca",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "notAfter",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "maxPathLen",
            "type": "int64",
            "internalType": "int64"
          },
          {
            "name": "subjectHash",
            "type": "bytes32",
            "internalType": "bytes32"
          },
          {
            "name": "pubKey",
            "type": "bytes",
            "internalType": "bytes"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "owner",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "p384Verifier",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "contract IP384Verifier"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "revokeCert",
    "inputs": [
      {
        "name": "certId",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "revokeCerts",
    "inputs": [
      {
        "name": "certIds",
        "type": "bytes32[]",
        "internalType": "bytes32[]"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "revoked",
    "inputs": [
      {
        "name": "",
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
    "name": "revoker",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "setRevoker",
    "inputs": [
      {
        "name": "newRevoker",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "transferOwnership",
    "inputs": [
      {
        "name": "newOwner",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "unrevokeCert",
    "inputs": [
      {
        "name": "certId",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "verified",
    "inputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "verifyCACert",
    "inputs": [
      {
        "name": "",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "",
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
    "stateMutability": "pure"
  },
  {
    "type": "function",
    "name": "verifyCACertWithHints",
    "inputs": [
      {
        "name": "cert",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "parentCertHash",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "signatureHints",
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
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "verifyClientCert",
    "inputs": [
      {
        "name": "",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ICertManager.VerifiedCert",
        "components": [
          {
            "name": "ca",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "notAfter",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "maxPathLen",
            "type": "int64",
            "internalType": "int64"
          },
          {
            "name": "subjectHash",
            "type": "bytes32",
            "internalType": "bytes32"
          },
          {
            "name": "pubKey",
            "type": "bytes",
            "internalType": "bytes"
          }
        ]
      }
    ],
    "stateMutability": "pure"
  },
  {
    "type": "function",
    "name": "verifyClientCertWithHints",
    "inputs": [
      {
        "name": "cert",
        "type": "bytes",
        "internalType": "bytes"
      },
      {
        "name": "parentCertHash",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "signatureHints",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ICertManager.VerifiedCert",
        "components": [
          {
            "name": "ca",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "notAfter",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "maxPathLen",
            "type": "int64",
            "internalType": "int64"
          },
          {
            "name": "subjectHash",
            "type": "bytes32",
            "internalType": "bytes32"
          },
          {
            "name": "pubKey",
            "type": "bytes",
            "internalType": "bytes"
          }
        ]
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "event",
    "name": "CertRevoked",
    "inputs": [
      {
        "name": "certHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "CertUnrevoked",
    "inputs": [
      {
        "name": "certHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      },
      {
        "name": "account",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "CertVerified",
    "inputs": [
      {
        "name": "certHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "bytes32"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "OwnershipTransferred",
    "inputs": [
      {
        "name": "previousOwner",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "newOwner",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "RevokerUpdated",
    "inputs": [
      {
        "name": "previousRevoker",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "newRevoker",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "error",
    "name": "DeprecatedEntrypoint",
    "inputs": []
  },
  {
    "type": "error",
    "name": "IncompleteCertChain",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidAsn1Length",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidAsn1Tag",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidAsn1Type",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidAsn1Value",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidBasicConstraints",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidCertAlgorithm",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidCertVersion",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidExtension",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidOwner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidRevoker",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidSubjectPublicKey",
    "inputs": []
  },
  {
    "type": "error",
    "name": "NotOwner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "NotRevoker",
    "inputs": []
  },
  {
    "type": "error",
    "name": "UnsupportedAsn1Tag",
    "inputs": []
  },
  {
    "type": "error",
    "name": "UnsupportedCriticalExtension",
    "inputs": []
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
pub mod CertManager {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    /// The creation / init bytecode of the contract.
    ///
    /// ```text
    ///0x60a060405234801561000f575f5ffd5b5060405161626538038061626583398101604081905261002e9161027c565b6001600160a01b0383166100885760405162461bcd60e51b815260206004820152601560248201527f6d697373696e6720503338342076657269666965720000000000000000000000604482015260640160405180910390fd5b6001600160a01b0382166100af576040516349e27cff60e01b815260040160405180910390fd5b6001600160a01b0381166100d657604051632c8c06e360e11b815260040160405180910390fd5b6001600160a01b038381166080908152600480546001600160a01b03199081168685161790915560058054909116928416929092179091556040805160a081018252600181526396258ff56020808301919091525f19828401527f3c3e2e5f1dd14dee5db88341ba71521e939afdb7881aa24c9f1e1c007a2fa8b660608084019190915283518086019094528084526101a0947f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1859490840192909190616205908301399052610212565b6040516001600160a01b038316905f907f8be0079c531659141344cd1fd0a4f28419497f9722a3daafe3b4186f6b6457e0908290a36040516001600160a01b038216905f907f99f8e0b3045f0b2f05192da79e25a5564759735adfee8dd3a642ba1093a7c936908290a3505050610472565b805160208083015160408085015160608601516080870151925161023b969592939192016102c6565b60408051601f198184030181529181525f8481526020819052209061026090826103b4565b505050565b6001600160a01b0381168114610279575f5ffd5b50565b5f5f5f6060848603121561028e575f5ffd5b835161029981610265565b60208501519093506102aa81610265565b60408501519092506102bb81610265565b809150509250925092565b85151560f81b815260c085811b6001600160c01b031916600183015284901b60098201526011810183905281515f908060208501603185015e5f92016031019182525095945050505050565b634e487b7160e01b5f52604160045260245ffd5b600181811c9082168061033a57607f821691505b60208210810361035857634e487b7160e01b5f52602260045260245ffd5b50919050565b601f821115610260578282111561026057805f5260205f20601f840160051c602085101561038957505f5b90810190601f840160051c035f5b818110156103ac575f83820155600101610397565b505050505050565b81516001600160401b038111156103cd576103cd610312565b6103e1816103db8454610326565b8461035e565b6020601f821160018114610413575f83156103fc5750848201515b5f19600385901b1c1916600184901b17845561046b565b5f84815260208120601f198516915b828110156104425787850151825560209485019460019092019101610422565b508482101561045f57868401515f19600387901b60f8161c191681555b505060018360011b0184555b5050505050565b608051615d746104915f395f818161030e01526120dc0152615d745ff3fe608060405234801561000f575f5ffd5b50600436106101b0575f3560e01c80638cb50c44116100f3578063ab68988d11610093578063af9bdbc21161006e578063af9bdbc21461048b578063c59e43e5146104b2578063f2fde38b146104c5578063f69a82fe146104d8575f5ffd5b8063ab68988d1461043c578063ad1fd8bd14610451578063aeb255ea14610464575f5ffd5b80639083dd9d116100ce5780639083dd9d146103e85780639c3256ed146103fb5780639ce4db621461040e5780639ecc005014610421575f5ffd5b80638cb50c441461038e5780638da5cb5b146103a15780638fb57b62146103c1575f5ffd5b80634294857f1161015e5780634e33f7ca116101395780634e33f7ca1461030957806358e3139e146103305780635ab709041461035457806377f2dd741461037b575f5ffd5b80634294857f14610299578063441b31df146102bb5780634519a352146102e2575f5ffd5b806328c546371161018e57806328c5463714610202578063328a93e81461022257806335dec5d114610254575f5ffd5b8063031cf067146101b45780630890702c146101da5780632075ae04146101ed575b5f5ffd5b6101c76101c236600461542c565b6104ff565b6040519081526020015b60405180910390f35b6101c76101e8366004615499565b610525565b6102006101fb3660046154db565b610558565b005b610215610210366004615499565b6105d7565b6040516101d1919061553e565b6102446102303660046154db565b60036020525f908152604090205460ff1681565b60405190151581526020016101d1565b6005546102749073ffffffffffffffffffffffffffffffffffffffff1681565b60405173ffffffffffffffffffffffffffffffffffffffff90911681526020016101d1565b6102446102a73660046154db565b5f9081526003602052604090205460ff1690565b6101c77f3c3e2e5f1dd14dee5db88341ba71521e939afdb7881aa24c9f1e1c007a2fa8b681565b6101c77f6351d72a43cb42fb9a2531a28608c278c89629f8f025b5f5dc705f3fe45e950a81565b6102747f000000000000000000000000000000000000000000000000000000000000000081565b61033b6396258ff581565b60405167ffffffffffffffff90911681526020016101d1565b6101c77fbd74344bb507daeb9ed315bc535f24a236ccab72c5cd6945fb0efe5c037e209781565b61021561038936600461542c565b610646565b61020061039c3660046154db565b6106a0565b6004546102749073ffffffffffffffffffffffffffffffffffffffff1681565b6101c77f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18581565b6102006103f636600461558f565b6106b2565b6102156104093660046154db565b610794565b61020061041c3660046155c2565b6107e0565b6104295f1981565b60405160079190910b81526020016101d1565b610444610839565b6040516101d19190615633565b6101c761045f366004615645565b610855565b6101c77f45529d8772b07ebd6d507a1680da791f4a2192882bf89d518801579f7a5167d281565b6101c77f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e81565b6104446104c03660046154db565b610897565b6102006104d336600461558f565b61092e565b6101c77fb60fee1fd85f867dd7c8d16884a49a20287ebe4c0fb49294e9825988aa8e42b481565b5f5f61050a85610a10565b905061051a858260018787610af2565b5090505b9392505050565b5f6040517fd587652000000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b610560610ee0565b5f8181526003602052604090205460ff16156105d4575f8181526003602052604080822080547fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0016905551339183917f875e80e04c071a07000116daf291ae83b2e0b2f016b5369482c5b855dfd846979190a35b50565b6106146040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6040517fd587652000000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b6106836040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6106988461069086610a10565b5f8686610af2565b949350505050565b6106a981610f33565b6105d481610f6a565b6106ba610ee0565b73ffffffffffffffffffffffffffffffffffffffff8116610707576040517f59180dc600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60055460405173ffffffffffffffffffffffffffffffffffffffff8084169216907f99f8e0b3045f0b2f05192da79e25a5564759735adfee8dd3a642ba1093a7c936905f90a3600580547fffffffffffffffffffffffff00000000000000000000000000000000000000001673ffffffffffffffffffffffffffffffffffffffff92909216919091179055565b6107d16040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6107da82610fe6565b92915050565b5f5b818110156108345761080b8383838181106107ff576107ff615677565b90506020020135610f33565b61082c83838381811061082057610820615677565b90506020020135610f6a565b6001016107e2565b505050565b604051806080016040528060608152602001615d146060913981565b5f5f61086083611173565b90506108718382600360fc1b61117e565b5f61087c848361121d565b905061088d8482600360fc1b61117e565b61069884826112bb565b5f60208190529081526040902080546108af906156a4565b80601f01602080910402602001604051908101604052809291908181526020018280546108db906156a4565b80156109265780601f106108fd57610100808354040283529160200191610926565b820191905f5260205f20905b81548152906001019060200180831161090957829003601f168201915b505050505081565b610936610ee0565b73ffffffffffffffffffffffffffffffffffffffff8116610983576040517f49e27cff00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60045460405173ffffffffffffffffffffffffffffffffffffffff8084169216907f8be0079c531659141344cd1fd0a4f28419497f9722a3daafe3b4186f6b6457e0905f90a3600480547fffffffffffffffffffffffff00000000000000000000000000000000000000001673ffffffffffffffffffffffffffffffffffffffff92909216919091179055565b805160208201205f907fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8101610a6857507f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18592915050565b5f610a7284611173565b9050610a838482600360fc1b61117e565b8351610a8e826113b9565b14610aac57604051632aaefa3360e21b815260040160405180910390fd5b5f610ab7858361121d565b9050610ac88582600360fc1b61117e565b610ae969ffffffffffffffffffff8216610ae1836113b9565b8791906113fd565b95945050505050565b610b2f6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b610b6c6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858614610cad57610b9c84610fe6565b90505f81608001515111610bf75760405162461bcd60e51b815260206004820152601660248201527f706172656e74206365727420756e76657269666965640000000000000000000060448201526064015b60405180910390fd5b610c0084611463565b8051610c4e5760405162461bcd60e51b815260206004820152601760248201527f706172656e742063657274206973206e6f7420612043410000000000000000006044820152606401610bee565b841580610c615750604081015160070b15155b610cad5760405162461bcd60e51b815260206004820152601360248201527f6d6178506174684c656e206578636565646564000000000000000000000000006044820152606401610bee565b5f610cb787610fe6565b90508060800151515f14610e1457610cd6610cd18861158e565b6115f0565b602081015167ffffffffffffffff16421115610d345760405162461bcd60e51b815260206004820152600c60248201527f63657274206578706972656400000000000000000000000000000000000000006044820152606401610bee565b8051151586151514610d885760405162461bcd60e51b815260206004820152601060248201527f63657274206973206e6f742061204341000000000000000000000000000000006044820152606401610bee565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858714610e0b575f878152600160205260409020548514610e0b5760405162461bcd60e51b815260206004820152601460248201527f706172656e742063657274206d69736d617463680000000000000000000000006044820152606401610bee565b9150610ae99050565b5f610e218988858861164e565b9092509050610e3088836117e4565b15610e7d5760405162461bcd60e51b815260206004820152600f60248201527f726f6f74206365727420616c69617300000000000000000000000000000000006044820152606401610bee565b610e86816115f0565b610e9088836118a7565b5f88815260016020908152604080832089905560029091528082208390555189917f694e63280ec3524c75db17994cf1341b1dbc3efa9f68ad3f4b8da1f00804828e91a250979650505050505050565b60045473ffffffffffffffffffffffffffffffffffffffff163314610f31576040517f30cd747100000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b565b7fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8101610f62576105d4610ee0565b6105d4611913565b5f8181526003602052604090205460ff1615610f835750565b5f8181526003602052604080822080547fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0016600117905551339183917fd583933aeca95bc15deb9ec8cbfb68dde382b5f3e2d26d7a331e7d7e62d3732d9190a350565b6110236040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b5f828152602081905260408120805461103b906156a4565b80601f0160208091040260200160405190810160405280929190818152602001828054611067906156a4565b80156110b25780601f10611089576101008083540402835291602001916110b2565b820191905f5260205f20905b81548152906001019060200180831161109557829003601f168201915b5050505050905080515f036110fd5750506040805160a0810182525f808252602080830182905282840182905260608301829052835190810190935282526080810191909152919050565b600181015160098201516011830151603180850151855190915f916111309190611128908290615722565b889190611964565b6040805160a08101825260ff9097161515875267ffffffffffffffff909516602087015260079390930b9385019390935260608401526080830152509392505050565b5f6107da825f611a25565b7fff0000000000000000000000000000000000000000000000000000000000000081168369ffffffffffffffffffff8416815181106111bf576111bf615677565b01602001517fff000000000000000000000000000000000000000000000000000000000000001614610834576040517f90cb89b300000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8269ffffffffffffffffffff83168151811061123c5761123c615677565b01602001517f20000000000000000000000000000000000000000000000000000000000000009081161461129c576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b61051e83605084901c69ffffffffffffffffffff16611a25565b611a25565b5f806112c7848461121d565b90505f6112d48583611d4c565b905061130185827f020000000000000000000000000000000000000000000000000000000000000061117e565b5f61130c8683611d4c565b90505f6113198783611d4c565b905061132a8782600360fc1b61117e565b5f61134d8869ffffffffffffffffffff605087901c81169060a088901c166113fd565b90505f61137e605084901c69ffffffffffffffffffff1660a085901c69ffffffffffffffffffff165b8b91906113fd565b604080516020810183905290810184905290915060600160405160208183030381529060405280519060200120965050505050505092915050565b5f69ffffffffffffffffffff8216605083901c69ffffffffffffffffffff1660a084901c69ffffffffffffffffffff166113f39190615735565b6107da9190615722565b82515f9061140b8385615735565b11156114595760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b5091016020012090565b801561155c57611475610cd18261158e565b5f61147f82610fe6565b90508060800151515f036114bf576040517ff01bc33900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b602081015167ffffffffffffffff1642111561151d5760405162461bcd60e51b815260206004820152600c60248201527f63657274206578706972656400000000000000000000000000000000000000006044820152606401610bee565b7fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8201611548575050565b505f90815260016020526040902054611463565b6040517ff01bc33900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18582146115c9575f828152600260205260409020546107da565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18592915050565b5f8181526003602052604090205460ff16156105d45760405162461bcd60e51b815260206004820152600c60248201527f63657274207265766f6b656400000000000000000000000000000000000000006044820152606401610bee565b61168b6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b5f5f61169687611173565b905086516116a3826113b9565b146116c157604051632aaefa3360e21b815260040160405180910390fd5b5f6116cc888361121d565b90505f5f5f5f5f6116de8d878e611d72565b94509450945094509450828b606001511461173b5760405162461bcd60e51b815260206004820152601960248201527f697373756572202f207375626a656374206d69736d61746368000000000000006044820152606401610bee565b6117458d876112bb565b97505f8b6040015160070b13801561177357505f8460070b128061177357508a6040015160070b8460070b12155b1561178c5760018b604001516117899190615748565b93505b61179c8d878d608001518d611f8d565b6040518060a001604052808d151581526020018667ffffffffffffffff1681526020018560070b81526020018381526020018281525098505050505050505094509492505050565b5f7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858314801590611813575081515b8015611842575060608201517f3c3e2e5f1dd14dee5db88341ba71521e939afdb7881aa24c9f1e1c007a2fa8b6145b801561186b5750604051806080016040528060608152602001615d146060913951826080015151145b801561051e5750604051806080016040528060608152602001615d14606091398051906020012082608001518051906020012014905092915050565b80516020808301516040808501516060860151608087015192516118d0969592939192016157a5565b604080517fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08184030181529181525f848152602081905220906108349082615856565b60055473ffffffffffffffffffffffffffffffffffffffff163314610f31576040517f2ad3d44f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82516060906119738385615735565b11156119c15760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b8167ffffffffffffffff8111156119da576119da615337565b6040519080825280601f01601f191660200182016040528015611a04576020820181803683370190505b50905060208082019085850101611a1c8282866121ac565b50509392505050565b81515f90611a34836001615735565b10611a5257604051632aaefa3360e21b815260040160405180910390fd5b828281518110611a6457611a64615677565b01602001517f1f000000000000000000000000000000000000000000000000000000000000009081169003611ac5576040517f720059ab00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8084611ad3856001615735565b81518110611ae357611ae3615677565b01602001517f8000000000000000000000000000000000000000000000000000000000000000165f03611b485784611b1c856001615735565b81518110611b2c57611b2c615677565b016020015160f81c9150611b41846002615735565b9050611d0f565b5f85611b55866001615735565b81518110611b6557611b65615677565b60209101015160f81c607f169050801580611b83575060208160ff16115b80611ba65750855160ff8216611b9a876002615735565b611ba49190615735565b115b15611bc457604051632aaefa3360e21b815260040160405180910390fd5b85611bd0866002615735565b81518110611be057611be0615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000165f03611c2657604051632aaefa3360e21b815260040160405180910390fd5b8060ff16600103611c5c5785611c3d866002615735565b81518110611c4d57611c4d615677565b016020015160f81c9250611cd0565b8060ff16600203611c8757611c7c611c75866002615735565b8790612220565b61ffff169250611cd0565b611c92816020615933565b611c9d90600861594c565b60ff16611cb887611caf886002615735565b8460ff16612288565b901c925067ffffffffffffffff831115611cd0575f5ffd5b6080831015611cf257604051632aaefa3360e21b815260040160405180910390fd5b60ff8116611d01866002615735565b611d0b9190615735565b9150505b8451611d1b8383615735565b1115611d3a57604051632aaefa3360e21b815260040160405180910390fd5b605081901b841760a083901b17610ae9565b5f61051e836112b669ffffffffffffffffffff60a086901c811690605087901c16615735565b5f8080806060611d878888600360fc1b61117e565b5f80611d938a8a61121d565b9050611dc08a827fa00000000000000000000000000000000000000000000000000000000000000061117e565b5f611dcb8b83611d4c565b9050611df88b827f020000000000000000000000000000000000000000000000000000000000000061117e565b611e028b82611d4c565b92505f611e0f8c8461121d565b9050611e3269ffffffffffffffffffff60a085901c811690605086901c16615735565b611e5369ffffffffffffffffffff60a084901c811690605085901c16615735565b14611e7157604051632aaefa3360e21b815260040160405180910390fd5b611e7b8c826122c5565b600214611eb4576040517f85f6c88f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050611ec68982603060f81b61117e565b7f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e611f15605083901c69ffffffffffffffffffff1660a084901c69ffffffffffffffffffff165b8c91906113fd565b14611f4c576040517fa54c832500000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b611f78898289611f7369ffffffffffffffffffff60a08e901c81169060508f901c16615735565b612305565b939d929c50909a509850909650945050505050565b5f611f988585611d4c565b9050611fa98582600360fc1b61117e565b7f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e611fec8669ffffffffffffffffffff605085901c81169060a086901c166113fd565b14612023576040517fa54c832500000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f61202e8683611d4c565b9050855161203b826113b9565b6120519069ffffffffffffffffffff8416615735565b1461206f57604051632aaefa3360e21b815260040160405180910390fd5b5f61208f8769ffffffffffffffffffff881661208a896113b9565b61253d565b90505f61209c8884612664565b6040517fee974d1500000000000000000000000000000000000000000000000000000000815290915073ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000169063ee974d159061211790859085908b908b9060040161596f565b602060405180830381865afa158015612132573d5f5f3e3d5ffd5b505050506040513d601f19601f8201168201806040525081019061215691906159bb565b6121a25760405162461bcd60e51b815260206004820152600b60248201527f696e76616c6964207369670000000000000000000000000000000000000000006044820152606401610bee565b5050505050505050565b602081106121e457815183526121c3602084615735565b92506121d0602083615735565b91506121dd602082615722565b90506121ac565b8015610834575f60016121f8836020615722565b61220490610100615ab5565b61220e9190615722565b83518551821691191617845250505050565b5f61222c826002615735565b8351101561227c5760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b50016020015160f01c90565b5f6020821115612296575f5ffd5b83516122a28385615735565b11156122ac575f5ffd5b506020919092018101519190036101000a5f1901191690565b5f5f5f6122d4858560206127f2565b90925090506122e4816020615722565b6122ef906008615ac0565b6122fa868484612288565b901c95945050505050565b5f8080806060816123168a8a611d4c565b90506123278a82600360fc1b61117e565b612351605082901c69ffffffffffffffffffff1660a083901c69ffffffffffffffffffff16611f0d565b93505f61235e8b83611d4c565b905061236f8b82600360fc1b61117e565b5f61237a8c83611d4c565b905061238b8c82600360fc1b61117e565b6123ad8c69ffffffffffffffffffff605084901c81169060a085901c166113fd565b94505f6123ba8d83611d4c565b90506123cb8d82600360fc1b61117e565b5f6123d68e83611d4c565b90508d69ffffffffffffffffffff8216815181106123f6576123f6615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f8100000000000000000000000000000000000000000000000000000000000000036124505761244d8e82611d4c565b90505b8d69ffffffffffffffffffff82168151811061246e5761246e615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f8200000000000000000000000000000000000000000000000000000000000000036124c8576124c58e82611d4c565b90505b8a6124ea69ffffffffffffffffffff60a084901c811690605085901c16615735565b1461250857604051632aaefa3360e21b815260040160405180910390fd5b6125128e85612a56565b995061251f8e828e612b3d565b985061252b8e836130e4565b95505050505050945094509450945094565b604080516101008101825267cbbb9d5dc1059ed8815267629a292a367cd5076020820152679159015a3070dd179181019190915267152fecd8f70e59396060828101919091526767332667ffc00b316080830152678eb44a876858151160a083015267db0c2e0d64f98fa760c08301526747b5481dbefa4fa460e0830152906125c885858584613440565b80516020808301516040808501516060860151608087015160a088015184517fffffffffffffffff00000000000000000000000000000000000000000000000060c0998a1b81169882019890985295881b8716602887015292871b8616603086015290861b85166038850152851b84169183019190915290921b1660488201526050016040516020818303038152906040529150509392505050565b60605f6126718484613ce5565b90505f61267e8583613e8c565b905061268f8582600360fc1b61117e565b5f61269a868361121d565b90505f6126a78783611d4c565b90506126ca69ffffffffffffffffffff60a086901c811690605087901c16615735565b6126d3846113b9565b6126e99069ffffffffffffffffffff8616615735565b141580612734575061271269ffffffffffffffffffff60a085901c811690605086901c16615735565b61271b826113b9565b6127319069ffffffffffffffffffff8416615735565b14155b1561276b576040517f90cb89b300000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f806127778985613ea7565b90925090505f806127888b86613ea7565b604080517fffffffffffffffffffffffffffffffff00000000000000000000000000000000608098891b81166020830152603082019790975292871b9095166050830152606080830191909152845180830390910181529401909252509098975050505050505050565b5f808469ffffffffffffffffffff85168151811061281257612812615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f020000000000000000000000000000000000000000000000000000000000000014612892576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a084901c69ffffffffffffffffffff169050805f036128c557604051632aaefa3360e21b815260040160405180910390fd5b605084901c69ffffffffffffffffffff1691508482815181106128ea576128ea615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000165f036129bd5760018111156129b8578461292c836001615735565b8151811061293c5761293c615677565b01602001517f80000000000000000000000000000000000000000000000000000000000000009081161461299c576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b816129a681615ad7565b92505080806129b490615aef565b9150505b612a2d565b8482815181106129cf576129cf615677565b01602001517f80000000000000000000000000000000000000000000000000000000000000001615612a2d576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82811115612a4e57604051632aaefa3360e21b815260040160405180910390fd5b935093915050565b5f80612a62848461121d565b90505f612a6f8583611d4c565b90505f612a7c8684613f4a565b9050612a888683613f4a565b935042811115612ada5760405162461bcd60e51b815260206004820152601960248201527f6365727469666963617465206e6f742076616c696420796574000000000000006044820152606401610bee565b67ffffffffffffffff8416421115612b345760405162461bcd60e51b815260206004820152601d60248201527f6365727469666963617465206e6f742076616c696420616e796d6f72650000006044820152606401610bee565b50505092915050565b5f8369ffffffffffffffffffff841681518110612b5c57612b5c615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167fa30000000000000000000000000000000000000000000000000000000000000014612bdc576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f612bfe69ffffffffffffffffffff60a086901c811690605087901c16615735565b9050612c0a858561121d565b9350612c1b8585600360fc1b61117e565b80612c3d69ffffffffffffffffffff60a087901c811690605088901c16615735565b14612c74576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f612c7f868661121d565b5f19935090505f805b5f612caa69ffffffffffffffffffff60a086901c811690605087901c16615735565b905084811115612ce6576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b612cf58985600360fc1b61117e565b5f612d008a8661121d565b9050612d2d8a827f060000000000000000000000000000000000000000000000000000000000000061117e565b5f612d508b69ffffffffffffffffffff605085901c81169060a086901c166113fd565b90505f7f6351d72a43cb42fb9a2531a28608c278c89629f8f025b5f5dc705f3fe45e950a821480612da057507f45529d8772b07ebd6d507a1680da791f4a2192882bf89d518801579f7a5167d282145b90505f612dad8d85611d4c565b90508c69ffffffffffffffffffff821681518110612dcd57612dcd615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f010000000000000000000000000000000000000000000000000000000000000003612f315760a081901c69ffffffffffffffffffff16600114612e64576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8d605083901c69ffffffffffffffffffff1681518110612e8757612e87615677565b016020015160f81c90508015801590612ea457508060ff1660ff14155b15612edb576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82158015612eec57508060ff1660ff145b15612f23576040517f8e20644900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b612f2d8e83611d4c565b9150505b84612f5369ffffffffffffffffffff60a084901c811690605085901c16615735565b14612f8a576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b811561305857612f9a8d82614506565b90507f9cae28d5bc34bd0465dace5d79f73d873769d6070fda4a0a238fa0c01ba16af68301613011578615612ffb576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b6001965061300a8d828d6145a5565b9950613058565b8515613049576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b600195506130588d828d614a21565b88850361306957505050505061307f565b6130738d89611d4c565b97505050505050612c88565b81158061308a575080155b806130a25750851580156130a257508460070b5f1914155b156130d9576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050509392505050565b60605f6130f1848461121d565b90506131028482600360fc1b61117e565b5f61310d858361121d565b90505f61311a8683611d4c565b90505f6131278785611d4c565b90505f6131348883613ce5565b905061316188857f060000000000000000000000000000000000000000000000000000000000000061117e565b61318c88847f060000000000000000000000000000000000000000000000000000000000000061117e565b613195856113b9565b6131ab9069ffffffffffffffffffff8716615735565b6131b4846113b9565b6131ca9069ffffffffffffffffffff8616615735565b14158061321357506131db876113b9565b6131f19069ffffffffffffffffffff8916615735565b6131fa836113b9565b6132109069ffffffffffffffffffff8516615735565b14155b1561324a576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b7fb60fee1fd85f867dd7c8d16884a49a20287ebe4c0fb49294e9825988aa8e42b4613295605086901c69ffffffffffffffffffff1660a087901c69ffffffffffffffffffff16611376565b146132cc576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b7fbd74344bb507daeb9ed315bc535f24a236ccab72c5cd6945fb0efe5c037e2097613317605085901c69ffffffffffffffffffff1660a086901c69ffffffffffffffffffff16611376565b1461334e576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b69ffffffffffffffffffff605082901c81169060a083901c166061811415806133805750895161337e8284615735565b115b806133e4575089828151811061339857613398615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f040000000000000000000000000000000000000000000000000000000000000014155b1561341b576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b613432613429836001615735565b8b906060611964565b9a9950505050505050505050565b60408051610a008101825267428a2f98d728ae228152677137449123ef65cd602082015267b5c0fbcfec4d3b2f9181019190915267e9b5dba58189dbbc6060820152673956c25bf348b53860808201526759f111f1b605d01960a082015267923f82a4af194f9b60c082015267ab1c5ed5da6d811860e082015267d807aa98a30302426101008201526712835b0145706fbe61012082015267243185be4ee4b28c61014082015267550c7dc3d5ffb4e26101608201526772be5d74f27b896f6101808201526780deb1fe3b1696b16101a0820152679bdc06a725c712356101c082015267c19bf174cf6926946101e082015267e49b69c19ef14ad261020082015267efbe4786384f25e3610220820152670fc19dc68b8cd5b561024082015267240ca1cc77ac9c65610260820152672de92c6f592b0275610280820152674a7484aa6ea6e4836102a0820152675cb0a9dcbd41fbd46102c08201526776f988da831153b56102e082015267983e5152ee66dfab61030082015267a831c66d2db4321061032082015267b00327c898fb213f61034082015267bf597fc7beef0ee461036082015267c6e00bf33da88fc261038082015267d5a79147930aa7256103a08201526706ca6351e003826f6103c082015267142929670a0e6e706103e08201526727b70a8546d22ffc610400820152672e1b21385c26c926610420820152674d2c6dfc5ac42aed6104408201526753380d139d95b3df61046082015267650a73548baf63de61048082015267766a0abb3c77b2a86104a08201526781c2c92e47edaee66104c08201526792722c851482353b6104e082015267a2bfe8a14cf1036461050082015267a81a664bbc42300161052082015267c24b8b70d0f8979161054082015267c76c51a30654be3061056082015267d192e819d6ef521861058082015267d69906245565a9106105a082015267f40e35855771202a6105c082015267106aa07032bbd1b86105e08201526719a4c116b8d2d0c8610600820152671e376c085141ab53610620820152672748774cdf8eeb996106408201526734b0bcb5e19b48a861066082015267391c0cb3c5c95a63610680820152674ed8aa4ae3418acb6106a0820152675b9cca4f7763e3736106c082015267682e6ff3d6b2b8a36106e082015267748f82ee5defb2fc6107008201526778a5636f43172f606107208201526784c87814a1f0ab72610740820152678cc702081a6439ec6107608201526790befffa23631e2861078082015267a4506cebde82bde96107a082015267bef9a3f7b2c679156107c082015267c67178f2e372532b6107e082015267ca273eceea26619c61080082015267d186b8c721c0c20761082082015267eada7dd6cde0eb1e61084082015267f57d4f7fee6ed1786108608201526706f067aa72176fba610880820152670a637dc5a2c898a66108a082015267113f9804bef90dae6108c0820152671b710b35131c471b6108e08201526728db77f523047d846109008201526732caab7b40c72493610920820152673c9ebe0a15c9bebc61094082015267431d67c49c100d4c610960820152674cc5d4becb3e42b661098082015267597f299cfc657e2a6109a0820152675fcb6fab3ad6faec6109c0820152676c44198c4a4758176109e082015284516138fe8486615735565b111561394c5760405162461bcd60e51b815260206004820152600d60248201527f4f55545f4f465f424f554e4453000000000000000000000000000000000000006044820152606401610bee565b5f613958868686614ab9565b9050608081516139689190615b31565b156139b55760405162461bcd60e51b815260206004820152600d60248201527f50414444494e475f4552524f52000000000000000000000000000000000000006044820152606401610bee565b6139bd6152da565b6139c56152f9565b6139cd615318565b5f6139d9608089615b44565b6139e4906080615ac0565b90505f5b85518201811015613cd85781811015613a0d57613a088b84838d01614bc3565b613a1a565b613a1a8684848403614bc3565b5f5b6010811015613a6a57838160108110613a3757613a37615677565b6020020151868260508110613a4e57613a4e615677565b67ffffffffffffffff9092166020929092020152600101613a1c565b5060105b6050811015613b2057856010820360508110613a8c57613a8c615677565b6020020151613ab387600f840360508110613aa957613aa9615677565b6020020151614c1b565b876007840360508110613ac857613ac8615677565b6020020151613aef896002860360508110613ae557613ae5615677565b6020020151614c49565b010101868260508110613b0457613b04615677565b67ffffffffffffffff9092166020929092020152600101613a6e565b505f5b6008811015613b7157888160088110613b3e57613b3e615677565b6020020151858260088110613b5557613b55615677565b67ffffffffffffffff9092166020929092020152600101613b23565b505f5b6050811015613c7c575f868260508110613b9057613b90615677565b6020020151898360508110613ba757613ba7615677565b6020020151608088015160a089015160c08a01518219169116186080890151613bcf90614c6f565b89600760200201510101010190505f613c07878260200201518860016020020151896002602002015180821690831691909216181890565b8751613c1290614c91565b60c08901805167ffffffffffffffff90811660e08c015260a08b018051821690925260808b018051821690925260608b0180518701821690925260408b018051821690925260208b01805182169092528a5181169091529101909201909116865250600101613b74565b505f5b6008811015613ccf57848160088110613c9a57613c9a615677565b6020020151898260088110613cb157613cb1615677565b6020020180519190910167ffffffffffffffff169052600101613c7f565b506080016139e8565b5050505050505050505050565b5f8269ffffffffffffffffffff831681518110613d0457613d04615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f030000000000000000000000000000000000000000000000000000000000000014613d84576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a082901c69ffffffffffffffffffff165f03613db457604051632aaefa3360e21b815260040160405180910390fd5b82605083901c69ffffffffffffffffffff1681518110613dd657613dd6615677565b01602001517fff000000000000000000000000000000000000000000000000000000000000001615613e34576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b61051e69ffffffffffffffffffff8316605084901c69ffffffffffffffffffff16613e60906001615735565b613e7b600169ffffffffffffffffffff60a088901c16615722565b60a01b60509190911b919091171790565b5f61051e83605084901c69ffffffffffffffffffff16611a25565b5f5f5f5f613eb7868660306127f2565b915091506020811115613f18575f613ed0602083615722565b9050613edd816020615722565b613ee8906008615ac0565b613ef3888584612288565b901c613f0a88613f038487615735565b6020612288565b5f1c94509450505050613f43565b5f613f24826020615722565b613f2f906008615ac0565b613f3a888585612288565b9195501c925050505b9250929050565b5f808369ffffffffffffffffffff841681518110613f6a57613f6a615677565b016020015160f81c905069ffffffffffffffffffff605084901c81169060a085901c16601783141580613f9e575080600d14155b8015613fb957508260ff166018141580613fb9575080600f14155b15613ff0576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b856001613ffd8385615735565b6140079190615722565b8151811061401757614017615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f5a0000000000000000000000000000000000000000000000000000000000000014614097576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f5b6140a4600183615722565b811015614123575f876140b78386615735565b815181106140c7576140c7615677565b016020015160f81c905060308110806140e3575060398160ff16115b1561411a576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b50600101614099565b505f81600d03614170576005603088858151811061414357614143615677565b0160200151614155919060f81c615933565b60ff16106141655761076c614169565b6107d05b90506141fd565b60308761417e856001615735565b8151811061418e5761418e615677565b01602001516141a0919060f81c615933565b6141ab90606461594c565b60ff1660308885815181106141c2576141c2615677565b01602001516141d4919060f81c615933565b6141e39060ff166103e8615b57565b6141ed9190615b74565b90506141fa600284615735565b92505b60308761420b856001615735565b8151811061421b5761421b615677565b602001015160f81c60f81b60f81c603089868151811061423d5761423d615677565b016020015161424f919060f81c615933565b61425a90600a61594c565b6142649190615b8e565b61426e9190615933565b61427b9060ff1682615b74565b90505f60308861428c866003615735565b8151811061429c5761429c615677565b016020015160f81c60308a6142b2886002615735565b815181106142c2576142c2615677565b01602001516142d4919060f81c615933565b6142df90600a61594c565b6142e99190615b8e565b6142f39190615933565b90505f603089614304876005615735565b8151811061431457614314615677565b016020015160f81c60308b61432a896004615735565b8151811061433a5761433a615677565b016020015161434c919060f81c615933565b61435790600a61594c565b6143619190615b8e565b61436b9190615933565b90505f60308a61437c886007615735565b8151811061438c5761438c615677565b016020015160f81c60308c6143a28a6006615735565b815181106143b2576143b2615677565b01602001516143c4919060f81c615933565b6143cf90600a61594c565b6143d99190615b8e565b6143e39190615933565b90505f60308b6143f4896009615735565b8151811061440457614404615677565b016020015160f81c60308d61441a8b6008615735565b8151811061442a5761442a615677565b016020015161443c919060f81c615933565b61444790600a61594c565b6144519190615b8e565b61445b9190615933565b90505f60308c61446c8a600b615735565b8151811061447c5761447c615677565b016020015160f81c60308e6144928c600a615735565b815181106144a2576144a2615677565b01602001516144b4919060f81c615933565b6144bf90600a61594c565b6144c99190615b8e565b6144d39190615933565b90506144f68661ffff168660ff168660ff168660ff168660ff168660ff16614cb3565b9c9b505050505050505050505050565b5f8269ffffffffffffffffffff83168151811061452557614525615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f04000000000000000000000000000000000000000000000000000000000000001461129c576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8369ffffffffffffffffffff8416815181106145c4576145c4615677565b6020910101517fff0000000000000000000000000000000000000000000000000000000000000016600360fc1b14614628576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505f195f8061464e69ffffffffffffffffffff60a087901c811690605088901c16615735565b905069ffffffffffffffffffff605086901c16818110156149da575f614674888861121d565b90506146808184614f25565b91508769ffffffffffffffffffff8216815181106146a0576146a0615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f01000000000000000000000000000000000000000000000000000000000000000361481f5760a081901c69ffffffffffffffffffff16600114614737576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f88605083901c69ffffffffffffffffffff168151811061475a5761475a615677565b016020015160f81c9050801580159061477757508060ff1660ff14155b156147ae576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8060ff1660ff14945083830361480557841515871515146147fb576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050505061051e565b61480f8983611d4c565b915061481b8285614f25565b9250505b8315158615151461485c576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8769ffffffffffffffffffff82168151811061487a5761487a615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f0200000000000000000000000000000000000000000000000000000000000000036149665760a081901c69ffffffffffffffffffff165f03614910576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f61491b89836122c5565b9050677fffffffffffffff81111561495f576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b9450614998565b6040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8282146149d1576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5050505061051e565b82151585151514614a17576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5050509392505050565b5f614a2c8484614f81565b90508115614a765780600416600414614a71576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b614ab3565b80608016608014614ab3576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b50505050565b60605f614ac7836008615ac0565b60c01b90505f614ad8608085615b31565b90505f6070821015614af657614aef826077615722565b9050614b04565b614b018260f7615722565b90505b5f8167ffffffffffffffff811115614b1e57614b1e615337565b6040519080825280601f01601f191660200182016040528015614b48576020820181803683370190505b5090505f614b6c84614b5a898b615735565b614b649190615722565b8a9086611964565b604051909150614ba69082907f80000000000000000000000000000000000000000000000000000000000000009085908990602001615ba7565b604051602081830303815290604052955050505050509392505050565b5f5b6010811015614ab357614bed614bdc826008615ac0565b614be69084615735565b8590615236565b838260108110614bff57614bff615677565b67ffffffffffffffff9092166020929092020152600101614bc5565b5f60078267ffffffffffffffff16901c614c3683600861529e565b614c4184600161529e565b181892915050565b5f60068267ffffffffffffffff16901c614c6483603d61529e565b614c4184601361529e565b5f614c7b82602961529e565b614c8683601261529e565b614c4184600e61529e565b5f614c9d82602761529e565b614ca883602261529e565b614c4184601c61529e565b5f6107b2871015614cc2575f5ffd5b85600111158015614cd45750600c8611155b614cdc575f5ffd5b84600111158015614cee5750601f8511155b614cf6575f5ffd5b85600203614d5557601c85111580614d48575084601d148015614d485750614d1f600488615b31565b158015614d485750614d32606488615b31565b151580614d485750614d4661019088615b31565b155b614d50575f5ffd5b614d8c565b8560041480614d645750856006145b80614d6f5750856009145b80614d7a575085600b145b15614d8c57601e851115614d8c575f5ffd5b6017841115614d99575f5ffd5b603b831115614da6575f5ffd5b603b821115614db3575f5ffd5b8686865f62253d8c60046064600c614dcc600e88615c1a565b614dd69190615c39565b614de288611324615c81565b614dec9190615c81565b614df69190615c39565b614e01906003615ca8565b614e0b9190615c39565b600c80614e19600e88615c1a565b614e239190615c39565b614e2e90600c615ca8565b614e39600288615c1a565b614e439190615c1a565b614e4f9061016f615ca8565b614e599190615c39565b6004600c614e68600e89615c1a565b614e729190615c39565b614e7e896112c0615c81565b614e889190615c81565b614e94906105b5615ca8565b614e9e9190615c39565b614eaa617d4b87615c1a565b614eb49190615c81565b614ebe9190615c81565b614ec89190615c1a565b614ed29190615c1a565b9050858789614ee2846018615ac0565b614eec9190615735565b614ef790603c615ac0565b614f019190615735565b614f0c90603c615ac0565b614f169190615735565b9b9a5050505050505050505050565b5f614f2f836113b9565b614f459069ffffffffffffffffffff8516615735565b9050818111156107da576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8269ffffffffffffffffffff831681518110614fa057614fa0615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f030000000000000000000000000000000000000000000000000000000000000014615020576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a082901c69ffffffffffffffffffff165f0361505057604051632aaefa3360e21b815260040160405180910390fd5b5f83605084901c69ffffffffffffffffffff168151811061507357615073615677565b016020015160f81c905060078111156150b8576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f6150d4600169ffffffffffffffffffff60a087901c16615722565b905060208111156150f857604051632aaefa3360e21b815260040160405180910390fd5b805f03615141578115615137576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f925050506107da565b81156151c8575f615155600180851b615722565b905080866151738469ffffffffffffffffffff60508a901c16615735565b8151811061518357615183615677565b016020015160f81c1660ff16156151c6576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505b5f805b8281101561522c576151de816008615ac0565b87826151fb69ffffffffffffffffffff60508b901c166001615735565b6152059190615735565b8151811061521557615215615677565b016020015160f81c901b91909117906001016151cb565b5095945050505050565b5f615242826008615735565b835110156152925760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b50016020015160c01c90565b5f67ffffffffffffffff8381169083161c6152ba836040615cf3565b67ffffffffffffffff168467ffffffffffffffff16901b17905092915050565b60405180610a0001604052806050906020820280368337509192915050565b6040518061010001604052806008906020820280368337509192915050565b6040518061020001604052806010906020820280368337509192915050565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52604160045260245ffd5b5f82601f830112615373575f5ffd5b813567ffffffffffffffff81111561538d5761538d615337565b6040517fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0603f7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f8501160116810181811067ffffffffffffffff821117156153f9576153f9615337565b604052818152838201602001851015615410575f5ffd5b816020850160208301375f918101602001919091529392505050565b5f5f5f6060848603121561543e575f5ffd5b833567ffffffffffffffff811115615454575f5ffd5b61546086828701615364565b93505060208401359150604084013567ffffffffffffffff811115615483575f5ffd5b61548f86828701615364565b9150509250925092565b5f5f604083850312156154aa575f5ffd5b823567ffffffffffffffff8111156154c0575f5ffd5b6154cc85828601615364565b95602094909401359450505050565b5f602082840312156154eb575f5ffd5b5035919050565b5f81518084528060208401602086015e5f6020828601015260207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f83011685010191505092915050565b6020815281511515602082015267ffffffffffffffff6020830151166040820152604082015160070b6060820152606082015160808201525f608083015160a08084015261069860c08401826154f2565b5f6020828403121561559f575f5ffd5b813573ffffffffffffffffffffffffffffffffffffffff8116811461051e575f5ffd5b5f5f602083850312156155d3575f5ffd5b823567ffffffffffffffff8111156155e9575f5ffd5b8301601f810185136155f9575f5ffd5b803567ffffffffffffffff81111561560f575f5ffd5b8560208260051b8401011115615623575f5ffd5b6020919091019590945092505050565b602081525f61051e60208301846154f2565b5f60208284031215615655575f5ffd5b813567ffffffffffffffff81111561566b575f5ffd5b61069884828501615364565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52603260045260245ffd5b600181811c908216806156b857607f821691505b6020821081036156ef577f4e487b71000000000000000000000000000000000000000000000000000000005f52602260045260245ffd5b50919050565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601160045260245ffd5b818103818111156107da576107da6156f5565b808201808211156107da576107da6156f5565b600782810b9082900b037fffffffffffffffffffffffffffffffffffffffffffffffff80000000000000008112677fffffffffffffff821317156107da576107da6156f5565b5f81518060208401855e5f93019283525090919050565b85151560f81b81527fffffffffffffffff0000000000000000000000000000000000000000000000008560c01b1660018201528360c01b60098201528260118201525f6157f5603183018461578e565b979650505050505050565b601f821115610834578282111561083457805f5260205f20601f840160051c602085101561582b57505f5b90810190601f840160051c035f5b8181101561584e575f83820155600101615839565b505050505050565b815167ffffffffffffffff81111561587057615870615337565b6158848161587e84546156a4565b84615800565b6020601f8211600181146158b6575f831561589f5750848201515b5f19600385901b1c1916600184901b17845561592c565b5f848152602081207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08516915b8281101561590357878501518255602094850194600190920191016158e3565b508482101561592057868401515f19600387901b60f8161c191681555b505060018360011b0184555b5050505050565b60ff82811682821603908111156107da576107da6156f5565b60ff8181168382160290811690818114615968576159686156f5565b5092915050565b608081525f61598160808301876154f2565b828103602084015261599381876154f2565b905082810360408401526159a781866154f2565b905082810360608401526157f581856154f2565b5f602082840312156159cb575f5ffd5b8151801515811461051e575f5ffd5b6001815b6001841115612a4e578085048111156159f9576159f96156f5565b6001841615615a0757908102905b60019390931c9280026159de565b5f82615a23575060016107da565b81615a2f57505f6107da565b8160018114615a455760028114615a4f57615a6b565b60019150506107da565b60ff841115615a6057615a606156f5565b50506001821b6107da565b5060208310610133831016604e8410600b8410161715615a8e575081810a6107da565b615a9a5f1984846159da565b805f1904821115615aad57615aad6156f5565b029392505050565b5f61051e8383615a15565b80820281158282048414176107da576107da6156f5565b5f5f198203615ae857615ae86156f5565b5060010190565b5f81615afd57615afd6156f5565b505f190190565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601260045260245ffd5b5f82615b3f57615b3f615b04565b500690565b5f82615b5257615b52615b04565b500490565b61ffff8181168382160290811690818114615968576159686156f5565b61ffff81811683821601908111156107da576107da6156f5565b60ff81811683821601908111156107da576107da6156f5565b5f615bb2828761578e565b7fff0000000000000000000000000000000000000000000000000000000000000086168152615be4600182018661578e565b7fffffffffffffffff00000000000000000000000000000000000000000000000094909416845250506008909101949350505050565b8181035f831280158383131683831282161715615968576159686156f5565b5f82615c4757615c47615b04565b5f1983147f800000000000000000000000000000000000000000000000000000000000000083141615615c7c57615c7c6156f5565b500590565b8082018281125f831280158216821582161715615ca057615ca06156f5565b505092915050565b8082025f82127f800000000000000000000000000000000000000000000000000000000000000084141615615cdf57615cdf6156f5565b81810583148215176107da576107da6156f5565b67ffffffffffffffff82811682821603908111156107da576107da6156f556fefc0254eba608c1f36870e29ada90be46383292736e894bfff672d989444b5051e534a4b1f6dbe3c0bc581a32b7b176070ede12d69a3fea211b66e752cf7dd1dd095f6f1370f4170843d9dc100121e4cf63012809664487c9796284304dc53ff4fc0254eba608c1f36870e29ada90be46383292736e894bfff672d989444b5051e534a4b1f6dbe3c0bc581a32b7b176070ede12d69a3fea211b66e752cf7dd1dd095f6f1370f4170843d9dc100121e4cf63012809664487c9796284304dc53ff4
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\xA0`@R4\x80\x15a\0\x0FW__\xFD[P`@Qabe8\x03\x80abe\x839\x81\x01`@\x81\x90Ra\0.\x91a\x02|V[`\x01`\x01`\xA0\x1B\x03\x83\x16a\0\x88W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x15`$\x82\x01R\x7Fmissing P384 verifier\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01`@Q\x80\x91\x03\x90\xFD[`\x01`\x01`\xA0\x1B\x03\x82\x16a\0\xAFW`@QcI\xE2|\xFF`\xE0\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01`\x01`\xA0\x1B\x03\x81\x16a\0\xD6W`@Qc,\x8C\x06\xE3`\xE1\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01`\x01`\xA0\x1B\x03\x83\x81\x16`\x80\x90\x81R`\x04\x80T`\x01`\x01`\xA0\x1B\x03\x19\x90\x81\x16\x86\x85\x16\x17\x90\x91U`\x05\x80T\x90\x91\x16\x92\x84\x16\x92\x90\x92\x17\x90\x91U`@\x80Q`\xA0\x81\x01\x82R`\x01\x81Rc\x96%\x8F\xF5` \x80\x83\x01\x91\x90\x91R_\x19\x82\x84\x01R\x7F<>._\x1D\xD1M\xEE]\xB8\x83A\xBAqR\x1E\x93\x9A\xFD\xB7\x88\x1A\xA2L\x9F\x1E\x1C\0z/\xA8\xB6``\x80\x84\x01\x91\x90\x91R\x83Q\x80\x86\x01\x90\x94R\x80\x84Ra\x01\xA0\x94\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x94\x90\x84\x01\x92\x90\x91\x90ab\x05\x90\x83\x019\x90Ra\x02\x12V[`@Q`\x01`\x01`\xA0\x1B\x03\x83\x16\x90_\x90\x7F\x8B\xE0\x07\x9CS\x16Y\x14\x13D\xCD\x1F\xD0\xA4\xF2\x84\x19I\x7F\x97\"\xA3\xDA\xAF\xE3\xB4\x18okdW\xE0\x90\x82\x90\xA3`@Q`\x01`\x01`\xA0\x1B\x03\x82\x16\x90_\x90\x7F\x99\xF8\xE0\xB3\x04_\x0B/\x05\x19-\xA7\x9E%\xA5VGYsZ\xDF\xEE\x8D\xD3\xA6B\xBA\x10\x93\xA7\xC96\x90\x82\x90\xA3PPPa\x04rV[\x80Q` \x80\x83\x01Q`@\x80\x85\x01Q``\x86\x01Q`\x80\x87\x01Q\x92Qa\x02;\x96\x95\x92\x93\x91\x92\x01a\x02\xC6V[`@\x80Q`\x1F\x19\x81\x84\x03\x01\x81R\x91\x81R_\x84\x81R` \x81\x90R \x90a\x02`\x90\x82a\x03\xB4V[PPPV[`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x14a\x02yW__\xFD[PV[___``\x84\x86\x03\x12\x15a\x02\x8EW__\xFD[\x83Qa\x02\x99\x81a\x02eV[` \x85\x01Q\x90\x93Pa\x02\xAA\x81a\x02eV[`@\x85\x01Q\x90\x92Pa\x02\xBB\x81a\x02eV[\x80\x91PP\x92P\x92P\x92V[\x85\x15\x15`\xF8\x1B\x81R`\xC0\x85\x81\x1B`\x01`\x01`\xC0\x1B\x03\x19\x16`\x01\x83\x01R\x84\x90\x1B`\t\x82\x01R`\x11\x81\x01\x83\x90R\x81Q_\x90\x80` \x85\x01`1\x85\x01^_\x92\x01`1\x01\x91\x82RP\x95\x94PPPPPV[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[`\x01\x81\x81\x1C\x90\x82\x16\x80a\x03:W`\x7F\x82\x16\x91P[` \x82\x10\x81\x03a\x03XWcNH{q`\xE0\x1B_R`\"`\x04R`$_\xFD[P\x91\x90PV[`\x1F\x82\x11\x15a\x02`W\x82\x82\x11\x15a\x02`W\x80_R` _ `\x1F\x84\x01`\x05\x1C` \x85\x10\x15a\x03\x89WP_[\x90\x81\x01\x90`\x1F\x84\x01`\x05\x1C\x03_[\x81\x81\x10\x15a\x03\xACW_\x83\x82\x01U`\x01\x01a\x03\x97V[PPPPPPV[\x81Q`\x01`\x01`@\x1B\x03\x81\x11\x15a\x03\xCDWa\x03\xCDa\x03\x12V[a\x03\xE1\x81a\x03\xDB\x84Ta\x03&V[\x84a\x03^V[` `\x1F\x82\x11`\x01\x81\x14a\x04\x13W_\x83\x15a\x03\xFCWP\x84\x82\x01Q[_\x19`\x03\x85\x90\x1B\x1C\x19\x16`\x01\x84\x90\x1B\x17\x84Ua\x04kV[_\x84\x81R` \x81 `\x1F\x19\x85\x16\x91[\x82\x81\x10\x15a\x04BW\x87\x85\x01Q\x82U` \x94\x85\x01\x94`\x01\x90\x92\x01\x91\x01a\x04\"V[P\x84\x82\x10\x15a\x04_W\x86\x84\x01Q_\x19`\x03\x87\x90\x1B`\xF8\x16\x1C\x19\x16\x81U[PP`\x01\x83`\x01\x1B\x01\x84U[PPPPPV[`\x80Qa]ta\x04\x91_9_\x81\x81a\x03\x0E\x01Ra \xDC\x01Ra]t_\xF3\xFE`\x80`@R4\x80\x15a\0\x0FW__\xFD[P`\x046\x10a\x01\xB0W_5`\xE0\x1C\x80c\x8C\xB5\x0CD\x11a\0\xF3W\x80c\xABh\x98\x8D\x11a\0\x93W\x80c\xAF\x9B\xDB\xC2\x11a\0nW\x80c\xAF\x9B\xDB\xC2\x14a\x04\x8BW\x80c\xC5\x9EC\xE5\x14a\x04\xB2W\x80c\xF2\xFD\xE3\x8B\x14a\x04\xC5W\x80c\xF6\x9A\x82\xFE\x14a\x04\xD8W__\xFD[\x80c\xABh\x98\x8D\x14a\x04<W\x80c\xAD\x1F\xD8\xBD\x14a\x04QW\x80c\xAE\xB2U\xEA\x14a\x04dW__\xFD[\x80c\x90\x83\xDD\x9D\x11a\0\xCEW\x80c\x90\x83\xDD\x9D\x14a\x03\xE8W\x80c\x9C2V\xED\x14a\x03\xFBW\x80c\x9C\xE4\xDBb\x14a\x04\x0EW\x80c\x9E\xCC\0P\x14a\x04!W__\xFD[\x80c\x8C\xB5\x0CD\x14a\x03\x8EW\x80c\x8D\xA5\xCB[\x14a\x03\xA1W\x80c\x8F\xB5{b\x14a\x03\xC1W__\xFD[\x80cB\x94\x85\x7F\x11a\x01^W\x80cN3\xF7\xCA\x11a\x019W\x80cN3\xF7\xCA\x14a\x03\tW\x80cX\xE3\x13\x9E\x14a\x030W\x80cZ\xB7\t\x04\x14a\x03TW\x80cw\xF2\xDDt\x14a\x03{W__\xFD[\x80cB\x94\x85\x7F\x14a\x02\x99W\x80cD\x1B1\xDF\x14a\x02\xBBW\x80cE\x19\xA3R\x14a\x02\xE2W__\xFD[\x80c(\xC5F7\x11a\x01\x8EW\x80c(\xC5F7\x14a\x02\x02W\x80c2\x8A\x93\xE8\x14a\x02\"W\x80c5\xDE\xC5\xD1\x14a\x02TW__\xFD[\x80c\x03\x1C\xF0g\x14a\x01\xB4W\x80c\x08\x90p,\x14a\x01\xDAW\x80c u\xAE\x04\x14a\x01\xEDW[__\xFD[a\x01\xC7a\x01\xC26`\x04aT,V[a\x04\xFFV[`@Q\x90\x81R` \x01[`@Q\x80\x91\x03\x90\xF3[a\x01\xC7a\x01\xE86`\x04aT\x99V[a\x05%V[a\x02\0a\x01\xFB6`\x04aT\xDBV[a\x05XV[\0[a\x02\x15a\x02\x106`\x04aT\x99V[a\x05\xD7V[`@Qa\x01\xD1\x91\x90aU>V[a\x02Da\x0206`\x04aT\xDBV[`\x03` R_\x90\x81R`@\x90 T`\xFF\x16\x81V[`@Q\x90\x15\x15\x81R` \x01a\x01\xD1V[`\x05Ta\x02t\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81V[`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x91\x16\x81R` \x01a\x01\xD1V[a\x02Da\x02\xA76`\x04aT\xDBV[_\x90\x81R`\x03` R`@\x90 T`\xFF\x16\x90V[a\x01\xC7\x7F<>._\x1D\xD1M\xEE]\xB8\x83A\xBAqR\x1E\x93\x9A\xFD\xB7\x88\x1A\xA2L\x9F\x1E\x1C\0z/\xA8\xB6\x81V[a\x01\xC7\x7FcQ\xD7*C\xCBB\xFB\x9A%1\xA2\x86\x08\xC2x\xC8\x96)\xF8\xF0%\xB5\xF5\xDCp_?\xE4^\x95\n\x81V[a\x02t\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81V[a\x03;c\x96%\x8F\xF5\x81V[`@Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x91\x16\x81R` \x01a\x01\xD1V[a\x01\xC7\x7F\xBDt4K\xB5\x07\xDA\xEB\x9E\xD3\x15\xBCS_$\xA26\xCC\xABr\xC5\xCDiE\xFB\x0E\xFE\\\x03~ \x97\x81V[a\x02\x15a\x03\x896`\x04aT,V[a\x06FV[a\x02\0a\x03\x9C6`\x04aT\xDBV[a\x06\xA0V[`\x04Ta\x02t\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81V[a\x01\xC7\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x81V[a\x02\0a\x03\xF66`\x04aU\x8FV[a\x06\xB2V[a\x02\x15a\x04\t6`\x04aT\xDBV[a\x07\x94V[a\x02\0a\x04\x1C6`\x04aU\xC2V[a\x07\xE0V[a\x04)_\x19\x81V[`@Q`\x07\x91\x90\x91\x0B\x81R` \x01a\x01\xD1V[a\x04Da\x089V[`@Qa\x01\xD1\x91\x90aV3V[a\x01\xC7a\x04_6`\x04aVEV[a\x08UV[a\x01\xC7\x7FER\x9D\x87r\xB0~\xBDmPz\x16\x80\xDAy\x1FJ!\x92\x88+\xF8\x9DQ\x88\x01W\x9FzQg\xD2\x81V[a\x01\xC7\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~\x81V[a\x04Da\x04\xC06`\x04aT\xDBV[a\x08\x97V[a\x02\0a\x04\xD36`\x04aU\x8FV[a\t.V[a\x01\xC7\x7F\xB6\x0F\xEE\x1F\xD8_\x86}\xD7\xC8\xD1h\x84\xA4\x9A (~\xBEL\x0F\xB4\x92\x94\xE9\x82Y\x88\xAA\x8EB\xB4\x81V[__a\x05\n\x85a\n\x10V[\x90Pa\x05\x1A\x85\x82`\x01\x87\x87a\n\xF2V[P\x90P[\x93\x92PPPV[_`@Q\x7F\xD5\x87e \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05`a\x0E\xE0V[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x05\xD4W_\x81\x81R`\x03` R`@\x80\x82 \x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x16\x90UQ3\x91\x83\x91\x7F\x87^\x80\xE0L\x07\x1A\x07\0\x01\x16\xDA\xF2\x91\xAE\x83\xB2\xE0\xB2\xF0\x16\xB56\x94\x82\xC5\xB8U\xDF\xD8F\x97\x91\x90\xA3[PV[a\x06\x14`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[`@Q\x7F\xD5\x87e \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x06\x83`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x06\x98\x84a\x06\x90\x86a\n\x10V[_\x86\x86a\n\xF2V[\x94\x93PPPPV[a\x06\xA9\x81a\x0F3V[a\x05\xD4\x81a\x0FjV[a\x06\xBAa\x0E\xE0V[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16a\x07\x07W`@Q\x7FY\x18\r\xC6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x05T`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x84\x16\x92\x16\x90\x7F\x99\xF8\xE0\xB3\x04_\x0B/\x05\x19-\xA7\x9E%\xA5VGYsZ\xDF\xEE\x8D\xD3\xA6B\xBA\x10\x93\xA7\xC96\x90_\x90\xA3`\x05\x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x92\x90\x92\x16\x91\x90\x91\x17\x90UV[a\x07\xD1`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x07\xDA\x82a\x0F\xE6V[\x92\x91PPV[_[\x81\x81\x10\x15a\x084Wa\x08\x0B\x83\x83\x83\x81\x81\x10a\x07\xFFWa\x07\xFFaVwV[\x90P` \x02\x015a\x0F3V[a\x08,\x83\x83\x83\x81\x81\x10a\x08 Wa\x08 aVwV[\x90P` \x02\x015a\x0FjV[`\x01\x01a\x07\xE2V[PPPV[`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919\x81V[__a\x08`\x83a\x11sV[\x90Pa\x08q\x83\x82`\x03`\xFC\x1Ba\x11~V[_a\x08|\x84\x83a\x12\x1DV[\x90Pa\x08\x8D\x84\x82`\x03`\xFC\x1Ba\x11~V[a\x06\x98\x84\x82a\x12\xBBV[_` \x81\x90R\x90\x81R`@\x90 \x80Ta\x08\xAF\x90aV\xA4V[\x80`\x1F\x01` \x80\x91\x04\x02` \x01`@Q\x90\x81\x01`@R\x80\x92\x91\x90\x81\x81R` \x01\x82\x80Ta\x08\xDB\x90aV\xA4V[\x80\x15a\t&W\x80`\x1F\x10a\x08\xFDWa\x01\0\x80\x83T\x04\x02\x83R\x91` \x01\x91a\t&V[\x82\x01\x91\x90_R` _ \x90[\x81T\x81R\x90`\x01\x01\x90` \x01\x80\x83\x11a\t\tW\x82\x90\x03`\x1F\x16\x82\x01\x91[PPPPP\x81V[a\t6a\x0E\xE0V[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16a\t\x83W`@Q\x7FI\xE2|\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x04T`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x84\x16\x92\x16\x90\x7F\x8B\xE0\x07\x9CS\x16Y\x14\x13D\xCD\x1F\xD0\xA4\xF2\x84\x19I\x7F\x97\"\xA3\xDA\xAF\xE3\xB4\x18okdW\xE0\x90_\x90\xA3`\x04\x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x92\x90\x92\x16\x91\x90\x91\x17\x90UV[\x80Q` \x82\x01 _\x90\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x81\x01a\nhWP\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x92\x91PPV[_a\nr\x84a\x11sV[\x90Pa\n\x83\x84\x82`\x03`\xFC\x1Ba\x11~V[\x83Qa\n\x8E\x82a\x13\xB9V[\x14a\n\xACW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a\n\xB7\x85\x83a\x12\x1DV[\x90Pa\n\xC8\x85\x82`\x03`\xFC\x1Ba\x11~V[a\n\xE9i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16a\n\xE1\x83a\x13\xB9V[\x87\x91\x90a\x13\xFDV[\x95\x94PPPPPV[a\x0B/`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x0Bl`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x86\x14a\x0C\xADWa\x0B\x9C\x84a\x0F\xE6V[\x90P_\x81`\x80\x01QQ\x11a\x0B\xF7W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x16`$\x82\x01R\x7Fparent cert unverified\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01[`@Q\x80\x91\x03\x90\xFD[a\x0C\0\x84a\x14cV[\x80Qa\x0CNW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x17`$\x82\x01R\x7Fparent cert is not a CA\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x84\x15\x80a\x0CaWP`@\x81\x01Q`\x07\x0B\x15\x15[a\x0C\xADW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7FmaxPathLen exceeded\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[_a\x0C\xB7\x87a\x0F\xE6V[\x90P\x80`\x80\x01QQ_\x14a\x0E\x14Wa\x0C\xD6a\x0C\xD1\x88a\x15\x8EV[a\x15\xF0V[` \x81\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16B\x11\x15a\r4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert expired\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x80Q\x15\x15\x86\x15\x15\x14a\r\x88W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x10`$\x82\x01R\x7Fcert is not a CA\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x87\x14a\x0E\x0BW_\x87\x81R`\x01` R`@\x90 T\x85\x14a\x0E\x0BW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x14`$\x82\x01R\x7Fparent cert mismatch\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x91Pa\n\xE9\x90PV[_a\x0E!\x89\x88\x85\x88a\x16NV[\x90\x92P\x90Pa\x0E0\x88\x83a\x17\xE4V[\x15a\x0E}W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0F`$\x82\x01R\x7Froot cert alias\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x0E\x86\x81a\x15\xF0V[a\x0E\x90\x88\x83a\x18\xA7V[_\x88\x81R`\x01` \x90\x81R`@\x80\x83 \x89\x90U`\x02\x90\x91R\x80\x82 \x83\x90UQ\x89\x91\x7FiNc(\x0E\xC3RLu\xDB\x17\x99L\xF14\x1B\x1D\xBC>\xFA\x9Fh\xAD?K\x8D\xA1\xF0\x08\x04\x82\x8E\x91\xA2P\x97\x96PPPPPPPV[`\x04Ts\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x163\x14a\x0F1W`@Q\x7F0\xCDtq\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[V[\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x81\x01a\x0FbWa\x05\xD4a\x0E\xE0V[a\x05\xD4a\x19\x13V[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x0F\x83WPV[_\x81\x81R`\x03` R`@\x80\x82 \x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x16`\x01\x17\x90UQ3\x91\x83\x91\x7F\xD5\x83\x93:\xEC\xA9[\xC1]\xEB\x9E\xC8\xCB\xFBh\xDD\xE3\x82\xB5\xF3\xE2\xD2mz3\x1E}~b\xD3s-\x91\x90\xA3PV[a\x10#`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[_\x82\x81R` \x81\x90R`@\x81 \x80Ta\x10;\x90aV\xA4V[\x80`\x1F\x01` \x80\x91\x04\x02` \x01`@Q\x90\x81\x01`@R\x80\x92\x91\x90\x81\x81R` \x01\x82\x80Ta\x10g\x90aV\xA4V[\x80\x15a\x10\xB2W\x80`\x1F\x10a\x10\x89Wa\x01\0\x80\x83T\x04\x02\x83R\x91` \x01\x91a\x10\xB2V[\x82\x01\x91\x90_R` _ \x90[\x81T\x81R\x90`\x01\x01\x90` \x01\x80\x83\x11a\x10\x95W\x82\x90\x03`\x1F\x16\x82\x01\x91[PPPPP\x90P\x80Q_\x03a\x10\xFDWPP`@\x80Q`\xA0\x81\x01\x82R_\x80\x82R` \x80\x83\x01\x82\x90R\x82\x84\x01\x82\x90R``\x83\x01\x82\x90R\x83Q\x90\x81\x01\x90\x93R\x82R`\x80\x81\x01\x91\x90\x91R\x91\x90PV[`\x01\x81\x01Q`\t\x82\x01Q`\x11\x83\x01Q`1\x80\x85\x01Q\x85Q\x90\x91_\x91a\x110\x91\x90a\x11(\x90\x82\x90aW\"V[\x88\x91\x90a\x19dV[`@\x80Q`\xA0\x81\x01\x82R`\xFF\x90\x97\x16\x15\x15\x87Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x95\x16` \x87\x01R`\x07\x93\x90\x93\x0B\x93\x85\x01\x93\x90\x93R``\x84\x01R`\x80\x83\x01RP\x93\x92PPPV[_a\x07\xDA\x82_a\x1A%V[\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81\x16\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a\x11\xBFWa\x11\xBFaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x14a\x084W`@Q\x7F\x90\xCB\x89\xB3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10a\x12<Wa\x12<aVwV[\x01` \x01Q\x7F \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x14a\x12\x9CW`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05\x1E\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1A%V[a\x1A%V[_\x80a\x12\xC7\x84\x84a\x12\x1DV[\x90P_a\x12\xD4\x85\x83a\x1DLV[\x90Pa\x13\x01\x85\x82\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a\x13\x0C\x86\x83a\x1DLV[\x90P_a\x13\x19\x87\x83a\x1DLV[\x90Pa\x13*\x87\x82`\x03`\xFC\x1Ba\x11~V[_a\x13M\x88i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x87\x90\x1C\x81\x16\x90`\xA0\x88\x90\x1C\x16a\x13\xFDV[\x90P_a\x13~`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x85\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16[\x8B\x91\x90a\x13\xFDV[`@\x80Q` \x81\x01\x83\x90R\x90\x81\x01\x84\x90R\x90\x91P``\x01`@Q` \x81\x83\x03\x03\x81R\x90`@R\x80Q\x90` \x01 \x96PPPPPPP\x92\x91PPV[_i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13\xF3\x91\x90aW5V[a\x07\xDA\x91\x90aW\"V[\x82Q_\x90a\x14\x0B\x83\x85aW5V[\x11\x15a\x14YW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x91\x01` \x01 \x90V[\x80\x15a\x15\\Wa\x14ua\x0C\xD1\x82a\x15\x8EV[_a\x14\x7F\x82a\x0F\xE6V[\x90P\x80`\x80\x01QQ_\x03a\x14\xBFW`@Q\x7F\xF0\x1B\xC39\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[` \x81\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16B\x11\x15a\x15\x1DW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert expired\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x82\x01a\x15HWPPV[P_\x90\x81R`\x01` R`@\x90 Ta\x14cV[`@Q\x7F\xF0\x1B\xC39\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x82\x14a\x15\xC9W_\x82\x81R`\x02` R`@\x90 Ta\x07\xDAV[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x92\x91PPV[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x05\xD4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert revoked\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x16\x8B`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[__a\x16\x96\x87a\x11sV[\x90P\x86Qa\x16\xA3\x82a\x13\xB9V[\x14a\x16\xC1W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a\x16\xCC\x88\x83a\x12\x1DV[\x90P_____a\x16\xDE\x8D\x87\x8Ea\x1DrV[\x94P\x94P\x94P\x94P\x94P\x82\x8B``\x01Q\x14a\x17;W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x19`$\x82\x01R\x7Fissuer / subject mismatch\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x17E\x8D\x87a\x12\xBBV[\x97P_\x8B`@\x01Q`\x07\x0B\x13\x80\x15a\x17sWP_\x84`\x07\x0B\x12\x80a\x17sWP\x8A`@\x01Q`\x07\x0B\x84`\x07\x0B\x12\x15[\x15a\x17\x8CW`\x01\x8B`@\x01Qa\x17\x89\x91\x90aWHV[\x93P[a\x17\x9C\x8D\x87\x8D`\x80\x01Q\x8Da\x1F\x8DV[`@Q\x80`\xA0\x01`@R\x80\x8D\x15\x15\x81R` \x01\x86g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01\x85`\x07\x0B\x81R` \x01\x83\x81R` \x01\x82\x81RP\x98PPPPPPPP\x94P\x94\x92PPPV[_\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x83\x14\x80\x15\x90a\x18\x13WP\x81Q[\x80\x15a\x18BWP``\x82\x01Q\x7F<>._\x1D\xD1M\xEE]\xB8\x83A\xBAqR\x1E\x93\x9A\xFD\xB7\x88\x1A\xA2L\x9F\x1E\x1C\0z/\xA8\xB6\x14[\x80\x15a\x18kWP`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919Q\x82`\x80\x01QQ\x14[\x80\x15a\x05\x1EWP`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919\x80Q\x90` \x01 \x82`\x80\x01Q\x80Q\x90` \x01 \x14\x90P\x92\x91PPV[\x80Q` \x80\x83\x01Q`@\x80\x85\x01Q``\x86\x01Q`\x80\x87\x01Q\x92Qa\x18\xD0\x96\x95\x92\x93\x91\x92\x01aW\xA5V[`@\x80Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x81\x84\x03\x01\x81R\x91\x81R_\x84\x81R` \x81\x90R \x90a\x084\x90\x82aXVV[`\x05Ts\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x163\x14a\x0F1W`@Q\x7F*\xD3\xD4O\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82Q``\x90a\x19s\x83\x85aW5V[\x11\x15a\x19\xC1W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x81g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15a\x19\xDAWa\x19\xDAaS7V[`@Q\x90\x80\x82R\x80`\x1F\x01`\x1F\x19\x16` \x01\x82\x01`@R\x80\x15a\x1A\x04W` \x82\x01\x81\x806\x837\x01\x90P[P\x90P` \x80\x82\x01\x90\x85\x85\x01\x01a\x1A\x1C\x82\x82\x86a!\xACV[PP\x93\x92PPPV[\x81Q_\x90a\x1A4\x83`\x01aW5V[\x10a\x1ARW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x82\x81Q\x81\x10a\x1AdWa\x1AdaVwV[\x01` \x01Q\x7F\x1F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x90\x03a\x1A\xC5W`@Q\x7Fr\0Y\xAB\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x80\x84a\x1A\xD3\x85`\x01aW5V[\x81Q\x81\x10a\x1A\xE3Wa\x1A\xE3aVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a\x1BHW\x84a\x1B\x1C\x85`\x01aW5V[\x81Q\x81\x10a\x1B,Wa\x1B,aVwV[\x01` \x01Q`\xF8\x1C\x91Pa\x1BA\x84`\x02aW5V[\x90Pa\x1D\x0FV[_\x85a\x1BU\x86`\x01aW5V[\x81Q\x81\x10a\x1BeWa\x1BeaVwV[` \x91\x01\x01Q`\xF8\x1C`\x7F\x16\x90P\x80\x15\x80a\x1B\x83WP` \x81`\xFF\x16\x11[\x80a\x1B\xA6WP\x85Q`\xFF\x82\x16a\x1B\x9A\x87`\x02aW5V[a\x1B\xA4\x91\x90aW5V[\x11[\x15a\x1B\xC4W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x85a\x1B\xD0\x86`\x02aW5V[\x81Q\x81\x10a\x1B\xE0Wa\x1B\xE0aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a\x1C&W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80`\xFF\x16`\x01\x03a\x1C\\W\x85a\x1C=\x86`\x02aW5V[\x81Q\x81\x10a\x1CMWa\x1CMaVwV[\x01` \x01Q`\xF8\x1C\x92Pa\x1C\xD0V[\x80`\xFF\x16`\x02\x03a\x1C\x87Wa\x1C|a\x1Cu\x86`\x02aW5V[\x87\x90a\" V[a\xFF\xFF\x16\x92Pa\x1C\xD0V[a\x1C\x92\x81` aY3V[a\x1C\x9D\x90`\x08aYLV[`\xFF\x16a\x1C\xB8\x87a\x1C\xAF\x88`\x02aW5V[\x84`\xFF\x16a\"\x88V[\x90\x1C\x92Pg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11\x15a\x1C\xD0W__\xFD[`\x80\x83\x10\x15a\x1C\xF2W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xFF\x81\x16a\x1D\x01\x86`\x02aW5V[a\x1D\x0B\x91\x90aW5V[\x91PP[\x84Qa\x1D\x1B\x83\x83aW5V[\x11\x15a\x1D:W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`P\x81\x90\x1B\x84\x17`\xA0\x83\x90\x1B\x17a\n\xE9V[_a\x05\x1E\x83a\x12\xB6i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[_\x80\x80\x80``a\x1D\x87\x88\x88`\x03`\xFC\x1Ba\x11~V[_\x80a\x1D\x93\x8A\x8Aa\x12\x1DV[\x90Pa\x1D\xC0\x8A\x82\x7F\xA0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a\x1D\xCB\x8B\x83a\x1DLV[\x90Pa\x1D\xF8\x8B\x82\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a\x1E\x02\x8B\x82a\x1DLV[\x92P_a\x1E\x0F\x8C\x84a\x12\x1DV[\x90Pa\x1E2i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x85\x90\x1C\x81\x16\x90`P\x86\x90\x1C\x16aW5V[a\x1ESi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a\x1EqW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x1E{\x8C\x82a\"\xC5V[`\x02\x14a\x1E\xB4W`@Q\x7F\x85\xF6\xC8\x8F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPa\x1E\xC6\x89\x82`0`\xF8\x1Ba\x11~V[\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~a\x1F\x15`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16[\x8C\x91\x90a\x13\xFDV[\x14a\x1FLW`@Q\x7F\xA5L\x83%\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x1Fx\x89\x82\x89a\x1Fsi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x8E\x90\x1C\x81\x16\x90`P\x8F\x90\x1C\x16aW5V[a#\x05V[\x93\x9D\x92\x9CP\x90\x9AP\x98P\x90\x96P\x94PPPPPV[_a\x1F\x98\x85\x85a\x1DLV[\x90Pa\x1F\xA9\x85\x82`\x03`\xFC\x1Ba\x11~V[\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~a\x1F\xEC\x86i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x85\x90\x1C\x81\x16\x90`\xA0\x86\x90\x1C\x16a\x13\xFDV[\x14a #W`@Q\x7F\xA5L\x83%\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a .\x86\x83a\x1DLV[\x90P\x85Qa ;\x82a\x13\xB9V[a Q\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16aW5V[\x14a oW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a \x8F\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x88\x16a \x8A\x89a\x13\xB9V[a%=V[\x90P_a \x9C\x88\x84a&dV[`@Q\x7F\xEE\x97M\x15\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\x90\x91Ps\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x90c\xEE\x97M\x15\x90a!\x17\x90\x85\x90\x85\x90\x8B\x90\x8B\x90`\x04\x01aYoV[` `@Q\x80\x83\x03\x81\x86Z\xFA\x15\x80\x15a!2W=__>=_\xFD[PPPP`@Q=`\x1F\x19`\x1F\x82\x01\x16\x82\x01\x80`@RP\x81\x01\x90a!V\x91\x90aY\xBBV[a!\xA2W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0B`$\x82\x01R\x7Finvalid sig\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[PPPPPPPPV[` \x81\x10a!\xE4W\x81Q\x83Ra!\xC3` \x84aW5V[\x92Pa!\xD0` \x83aW5V[\x91Pa!\xDD` \x82aW\"V[\x90Pa!\xACV[\x80\x15a\x084W_`\x01a!\xF8\x83` aW\"V[a\"\x04\x90a\x01\0aZ\xB5V[a\"\x0E\x91\x90aW\"V[\x83Q\x85Q\x82\x16\x91\x19\x16\x17\x84RPPPPV[_a\",\x82`\x02aW5V[\x83Q\x10\x15a\"|W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x01` \x01Q`\xF0\x1C\x90V[_` \x82\x11\x15a\"\x96W__\xFD[\x83Qa\"\xA2\x83\x85aW5V[\x11\x15a\"\xACW__\xFD[P` \x91\x90\x92\x01\x81\x01Q\x91\x90\x03a\x01\0\n_\x19\x01\x19\x16\x90V[___a\"\xD4\x85\x85` a'\xF2V[\x90\x92P\x90Pa\"\xE4\x81` aW\"V[a\"\xEF\x90`\x08aZ\xC0V[a\"\xFA\x86\x84\x84a\"\x88V[\x90\x1C\x95\x94PPPPPV[_\x80\x80\x80``\x81a#\x16\x8A\x8Aa\x1DLV[\x90Pa#'\x8A\x82`\x03`\xFC\x1Ba\x11~V[a#Q`P\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1F\rV[\x93P_a#^\x8B\x83a\x1DLV[\x90Pa#o\x8B\x82`\x03`\xFC\x1Ba\x11~V[_a#z\x8C\x83a\x1DLV[\x90Pa#\x8B\x8C\x82`\x03`\xFC\x1Ba\x11~V[a#\xAD\x8Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x84\x90\x1C\x81\x16\x90`\xA0\x85\x90\x1C\x16a\x13\xFDV[\x94P_a#\xBA\x8D\x83a\x1DLV[\x90Pa#\xCB\x8D\x82`\x03`\xFC\x1Ba\x11~V[_a#\xD6\x8E\x83a\x1DLV[\x90P\x8Di\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a#\xF6Wa#\xF6aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x81\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a$PWa$M\x8E\x82a\x1DLV[\x90P[\x8Di\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a$nWa$naVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x82\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a$\xC8Wa$\xC5\x8E\x82a\x1DLV[\x90P[\x8Aa$\xEAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a%\x08W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a%\x12\x8E\x85a*VV[\x99Pa%\x1F\x8E\x82\x8Ea+=V[\x98Pa%+\x8E\x83a0\xE4V[\x95PPPPPP\x94P\x94P\x94P\x94P\x94V[`@\x80Qa\x01\0\x81\x01\x82Rg\xCB\xBB\x9D]\xC1\x05\x9E\xD8\x81Rgb\x9A)*6|\xD5\x07` \x82\x01Rg\x91Y\x01Z0p\xDD\x17\x91\x81\x01\x91\x90\x91Rg\x15/\xEC\xD8\xF7\x0EY9``\x82\x81\x01\x91\x90\x91Rgg3&g\xFF\xC0\x0B1`\x80\x83\x01Rg\x8E\xB4J\x87hX\x15\x11`\xA0\x83\x01Rg\xDB\x0C.\rd\xF9\x8F\xA7`\xC0\x83\x01RgG\xB5H\x1D\xBE\xFAO\xA4`\xE0\x83\x01R\x90a%\xC8\x85\x85\x85\x84a4@V[\x80Q` \x80\x83\x01Q`@\x80\x85\x01Q``\x86\x01Q`\x80\x87\x01Q`\xA0\x88\x01Q\x84Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\xC0\x99\x8A\x1B\x81\x16\x98\x82\x01\x98\x90\x98R\x95\x88\x1B\x87\x16`(\x87\x01R\x92\x87\x1B\x86\x16`0\x86\x01R\x90\x86\x1B\x85\x16`8\x85\x01R\x85\x1B\x84\x16\x91\x83\x01\x91\x90\x91R\x90\x92\x1B\x16`H\x82\x01R`P\x01`@Q` \x81\x83\x03\x03\x81R\x90`@R\x91PP\x93\x92PPPV[``_a&q\x84\x84a<\xE5V[\x90P_a&~\x85\x83a>\x8CV[\x90Pa&\x8F\x85\x82`\x03`\xFC\x1Ba\x11~V[_a&\x9A\x86\x83a\x12\x1DV[\x90P_a&\xA7\x87\x83a\x1DLV[\x90Pa&\xCAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[a&\xD3\x84a\x13\xB9V[a&\xE9\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x86\x16aW5V[\x14\x15\x80a'4WPa'\x12i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x85\x90\x1C\x81\x16\x90`P\x86\x90\x1C\x16aW5V[a'\x1B\x82a\x13\xB9V[a'1\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16aW5V[\x14\x15[\x15a'kW`@Q\x7F\x90\xCB\x89\xB3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x80a'w\x89\x85a>\xA7V[\x90\x92P\x90P_\x80a'\x88\x8B\x86a>\xA7V[`@\x80Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x80\x98\x89\x1B\x81\x16` \x83\x01R`0\x82\x01\x97\x90\x97R\x92\x87\x1B\x90\x95\x16`P\x83\x01R``\x80\x83\x01\x91\x90\x91R\x84Q\x80\x83\x03\x90\x91\x01\x81R\x94\x01\x90\x92RP\x90\x98\x97PPPPPPPPV[_\x80\x84i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16\x81Q\x81\x10a(\x12Wa(\x12aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a(\x92W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90P\x80_\x03a(\xC5W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91P\x84\x82\x81Q\x81\x10a(\xEAWa(\xEAaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a)\xBDW`\x01\x81\x11\x15a)\xB8W\x84a),\x83`\x01aW5V[\x81Q\x81\x10a)<Wa)<aVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x14a)\x9CW`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x81a)\xA6\x81aZ\xD7V[\x92PP\x80\x80a)\xB4\x90aZ\xEFV[\x91PP[a*-V[\x84\x82\x81Q\x81\x10a)\xCFWa)\xCFaVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x15a*-W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x81\x11\x15a*NW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x93P\x93\x91PPV[_\x80a*b\x84\x84a\x12\x1DV[\x90P_a*o\x85\x83a\x1DLV[\x90P_a*|\x86\x84a?JV[\x90Pa*\x88\x86\x83a?JV[\x93PB\x81\x11\x15a*\xDAW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x19`$\x82\x01R\x7Fcertificate not valid yet\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16B\x11\x15a+4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x1D`$\x82\x01R\x7Fcertificate not valid anymore\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[PPP\x92\x91PPV[_\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a+\\Wa+\\aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\xA3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a+\xDCW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a+\xFEi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[\x90Pa,\n\x85\x85a\x12\x1DV[\x93Pa,\x1B\x85\x85`\x03`\xFC\x1Ba\x11~V[\x80a,=i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x81\x16\x90`P\x88\x90\x1C\x16aW5V[\x14a,tW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a,\x7F\x86\x86a\x12\x1DV[_\x19\x93P\x90P_\x80[_a,\xAAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[\x90P\x84\x81\x11\x15a,\xE6W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a,\xF5\x89\x85`\x03`\xFC\x1Ba\x11~V[_a-\0\x8A\x86a\x12\x1DV[\x90Pa--\x8A\x82\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a-P\x8Bi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x85\x90\x1C\x81\x16\x90`\xA0\x86\x90\x1C\x16a\x13\xFDV[\x90P_\x7FcQ\xD7*C\xCBB\xFB\x9A%1\xA2\x86\x08\xC2x\xC8\x96)\xF8\xF0%\xB5\xF5\xDCp_?\xE4^\x95\n\x82\x14\x80a-\xA0WP\x7FER\x9D\x87r\xB0~\xBDmPz\x16\x80\xDAy\x1FJ!\x92\x88+\xF8\x9DQ\x88\x01W\x9FzQg\xD2\x82\x14[\x90P_a-\xAD\x8D\x85a\x1DLV[\x90P\x8Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a-\xCDWa-\xCDaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a/1W`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x01\x14a.dW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x8D`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10a.\x87Wa.\x87aVwV[\x01` \x01Q`\xF8\x1C\x90P\x80\x15\x80\x15\x90a.\xA4WP\x80`\xFF\x16`\xFF\x14\x15[\x15a.\xDBW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x15\x80\x15a.\xECWP\x80`\xFF\x16`\xFF\x14[\x15a/#W`@Q\x7F\x8E dI\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a/-\x8E\x83a\x1DLV[\x91PP[\x84a/Si\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a/\x8AW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x81\x15a0XWa/\x9A\x8D\x82aE\x06V[\x90P\x7F\x9C\xAE(\xD5\xBC4\xBD\x04e\xDA\xCE]y\xF7=\x877i\xD6\x07\x0F\xDAJ\n#\x8F\xA0\xC0\x1B\xA1j\xF6\x83\x01a0\x11W\x86\x15a/\xFBW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01\x96Pa0\n\x8D\x82\x8DaE\xA5V[\x99Pa0XV[\x85\x15a0IW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01\x95Pa0X\x8D\x82\x8DaJ!V[\x88\x85\x03a0iWPPPPPa0\x7FV[a0s\x8D\x89a\x1DLV[\x97PPPPPPa,\x88V[\x81\x15\x80a0\x8AWP\x80\x15[\x80a0\xA2WP\x85\x15\x80\x15a0\xA2WP\x84`\x07\x0B_\x19\x14\x15[\x15a0\xD9W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPP\x93\x92PPPV[``_a0\xF1\x84\x84a\x12\x1DV[\x90Pa1\x02\x84\x82`\x03`\xFC\x1Ba\x11~V[_a1\r\x85\x83a\x12\x1DV[\x90P_a1\x1A\x86\x83a\x1DLV[\x90P_a1'\x87\x85a\x1DLV[\x90P_a14\x88\x83a<\xE5V[\x90Pa1a\x88\x85\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a1\x8C\x88\x84\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a1\x95\x85a\x13\xB9V[a1\xAB\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x16aW5V[a1\xB4\x84a\x13\xB9V[a1\xCA\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x86\x16aW5V[\x14\x15\x80a2\x13WPa1\xDB\x87a\x13\xB9V[a1\xF1\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x89\x16aW5V[a1\xFA\x83a\x13\xB9V[a2\x10\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16aW5V[\x14\x15[\x15a2JW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x7F\xB6\x0F\xEE\x1F\xD8_\x86}\xD7\xC8\xD1h\x84\xA4\x9A (~\xBEL\x0F\xB4\x92\x94\xE9\x82Y\x88\xAA\x8EB\xB4a2\x95`P\x86\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x87\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13vV[\x14a2\xCCW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x7F\xBDt4K\xB5\x07\xDA\xEB\x9E\xD3\x15\xBCS_$\xA26\xCC\xABr\xC5\xCDiE\xFB\x0E\xFE\\\x03~ \x97a3\x17`P\x85\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x86\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13vV[\x14a3NW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x82\x90\x1C\x81\x16\x90`\xA0\x83\x90\x1C\x16`a\x81\x14\x15\x80a3\x80WP\x89Qa3~\x82\x84aW5V[\x11[\x80a3\xE4WP\x89\x82\x81Q\x81\x10a3\x98Wa3\x98aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14\x15[\x15a4\x1BW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a42a4)\x83`\x01aW5V[\x8B\x90``a\x19dV[\x9A\x99PPPPPPPPPPV[`@\x80Qa\n\0\x81\x01\x82RgB\x8A/\x98\xD7(\xAE\"\x81Rgq7D\x91#\xEFe\xCD` \x82\x01Rg\xB5\xC0\xFB\xCF\xECM;/\x91\x81\x01\x91\x90\x91Rg\xE9\xB5\xDB\xA5\x81\x89\xDB\xBC``\x82\x01Rg9V\xC2[\xF3H\xB58`\x80\x82\x01RgY\xF1\x11\xF1\xB6\x05\xD0\x19`\xA0\x82\x01Rg\x92?\x82\xA4\xAF\x19O\x9B`\xC0\x82\x01Rg\xAB\x1C^\xD5\xDAm\x81\x18`\xE0\x82\x01Rg\xD8\x07\xAA\x98\xA3\x03\x02Ba\x01\0\x82\x01Rg\x12\x83[\x01Epo\xBEa\x01 \x82\x01Rg$1\x85\xBEN\xE4\xB2\x8Ca\x01@\x82\x01RgU\x0C}\xC3\xD5\xFF\xB4\xE2a\x01`\x82\x01Rgr\xBE]t\xF2{\x89oa\x01\x80\x82\x01Rg\x80\xDE\xB1\xFE;\x16\x96\xB1a\x01\xA0\x82\x01Rg\x9B\xDC\x06\xA7%\xC7\x125a\x01\xC0\x82\x01Rg\xC1\x9B\xF1t\xCFi&\x94a\x01\xE0\x82\x01Rg\xE4\x9Bi\xC1\x9E\xF1J\xD2a\x02\0\x82\x01Rg\xEF\xBEG\x868O%\xE3a\x02 \x82\x01Rg\x0F\xC1\x9D\xC6\x8B\x8C\xD5\xB5a\x02@\x82\x01Rg$\x0C\xA1\xCCw\xAC\x9Cea\x02`\x82\x01Rg-\xE9,oY+\x02ua\x02\x80\x82\x01RgJt\x84\xAAn\xA6\xE4\x83a\x02\xA0\x82\x01Rg\\\xB0\xA9\xDC\xBDA\xFB\xD4a\x02\xC0\x82\x01Rgv\xF9\x88\xDA\x83\x11S\xB5a\x02\xE0\x82\x01Rg\x98>QR\xEEf\xDF\xABa\x03\0\x82\x01Rg\xA81\xC6m-\xB42\x10a\x03 \x82\x01Rg\xB0\x03'\xC8\x98\xFB!?a\x03@\x82\x01Rg\xBFY\x7F\xC7\xBE\xEF\x0E\xE4a\x03`\x82\x01Rg\xC6\xE0\x0B\xF3=\xA8\x8F\xC2a\x03\x80\x82\x01Rg\xD5\xA7\x91G\x93\n\xA7%a\x03\xA0\x82\x01Rg\x06\xCAcQ\xE0\x03\x82oa\x03\xC0\x82\x01Rg\x14))g\n\x0Enpa\x03\xE0\x82\x01Rg'\xB7\n\x85F\xD2/\xFCa\x04\0\x82\x01Rg.\x1B!8\\&\xC9&a\x04 \x82\x01RgM,m\xFCZ\xC4*\xEDa\x04@\x82\x01RgS8\r\x13\x9D\x95\xB3\xDFa\x04`\x82\x01Rge\nsT\x8B\xAFc\xDEa\x04\x80\x82\x01Rgvj\n\xBB<w\xB2\xA8a\x04\xA0\x82\x01Rg\x81\xC2\xC9.G\xED\xAE\xE6a\x04\xC0\x82\x01Rg\x92r,\x85\x14\x825;a\x04\xE0\x82\x01Rg\xA2\xBF\xE8\xA1L\xF1\x03da\x05\0\x82\x01Rg\xA8\x1AfK\xBCB0\x01a\x05 \x82\x01Rg\xC2K\x8Bp\xD0\xF8\x97\x91a\x05@\x82\x01Rg\xC7lQ\xA3\x06T\xBE0a\x05`\x82\x01Rg\xD1\x92\xE8\x19\xD6\xEFR\x18a\x05\x80\x82\x01Rg\xD6\x99\x06$Ue\xA9\x10a\x05\xA0\x82\x01Rg\xF4\x0E5\x85Wq *a\x05\xC0\x82\x01Rg\x10j\xA0p2\xBB\xD1\xB8a\x05\xE0\x82\x01Rg\x19\xA4\xC1\x16\xB8\xD2\xD0\xC8a\x06\0\x82\x01Rg\x1E7l\x08QA\xABSa\x06 \x82\x01Rg'HwL\xDF\x8E\xEB\x99a\x06@\x82\x01Rg4\xB0\xBC\xB5\xE1\x9BH\xA8a\x06`\x82\x01Rg9\x1C\x0C\xB3\xC5\xC9Zca\x06\x80\x82\x01RgN\xD8\xAAJ\xE3A\x8A\xCBa\x06\xA0\x82\x01Rg[\x9C\xCAOwc\xE3sa\x06\xC0\x82\x01Rgh.o\xF3\xD6\xB2\xB8\xA3a\x06\xE0\x82\x01Rgt\x8F\x82\xEE]\xEF\xB2\xFCa\x07\0\x82\x01Rgx\xA5coC\x17/`a\x07 \x82\x01Rg\x84\xC8x\x14\xA1\xF0\xABra\x07@\x82\x01Rg\x8C\xC7\x02\x08\x1Ad9\xECa\x07`\x82\x01Rg\x90\xBE\xFF\xFA#c\x1E(a\x07\x80\x82\x01Rg\xA4Pl\xEB\xDE\x82\xBD\xE9a\x07\xA0\x82\x01Rg\xBE\xF9\xA3\xF7\xB2\xC6y\x15a\x07\xC0\x82\x01Rg\xC6qx\xF2\xE3rS+a\x07\xE0\x82\x01Rg\xCA'>\xCE\xEA&a\x9Ca\x08\0\x82\x01Rg\xD1\x86\xB8\xC7!\xC0\xC2\x07a\x08 \x82\x01Rg\xEA\xDA}\xD6\xCD\xE0\xEB\x1Ea\x08@\x82\x01Rg\xF5}O\x7F\xEEn\xD1xa\x08`\x82\x01Rg\x06\xF0g\xAAr\x17o\xBAa\x08\x80\x82\x01Rg\nc}\xC5\xA2\xC8\x98\xA6a\x08\xA0\x82\x01Rg\x11?\x98\x04\xBE\xF9\r\xAEa\x08\xC0\x82\x01Rg\x1Bq\x0B5\x13\x1CG\x1Ba\x08\xE0\x82\x01Rg(\xDBw\xF5#\x04}\x84a\t\0\x82\x01Rg2\xCA\xAB{@\xC7$\x93a\t \x82\x01Rg<\x9E\xBE\n\x15\xC9\xBE\xBCa\t@\x82\x01RgC\x1Dg\xC4\x9C\x10\rLa\t`\x82\x01RgL\xC5\xD4\xBE\xCB>B\xB6a\t\x80\x82\x01RgY\x7F)\x9C\xFCe~*a\t\xA0\x82\x01Rg_\xCBo\xAB:\xD6\xFA\xECa\t\xC0\x82\x01RglD\x19\x8CJGX\x17a\t\xE0\x82\x01R\x84Qa8\xFE\x84\x86aW5V[\x11\x15a9LW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\r`$\x82\x01R\x7FOUT_OF_BOUNDS\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[_a9X\x86\x86\x86aJ\xB9V[\x90P`\x80\x81Qa9h\x91\x90a[1V[\x15a9\xB5W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\r`$\x82\x01R\x7FPADDING_ERROR\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a9\xBDaR\xDAV[a9\xC5aR\xF9V[a9\xCDaS\x18V[_a9\xD9`\x80\x89a[DV[a9\xE4\x90`\x80aZ\xC0V[\x90P_[\x85Q\x82\x01\x81\x10\x15a<\xD8W\x81\x81\x10\x15a:\rWa:\x08\x8B\x84\x83\x8D\x01aK\xC3V[a:\x1AV[a:\x1A\x86\x84\x84\x84\x03aK\xC3V[_[`\x10\x81\x10\x15a:jW\x83\x81`\x10\x81\x10a:7Wa:7aVwV[` \x02\x01Q\x86\x82`P\x81\x10a:NWa:NaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a:\x1CV[P`\x10[`P\x81\x10\x15a; W\x85`\x10\x82\x03`P\x81\x10a:\x8CWa:\x8CaVwV[` \x02\x01Qa:\xB3\x87`\x0F\x84\x03`P\x81\x10a:\xA9Wa:\xA9aVwV[` \x02\x01QaL\x1BV[\x87`\x07\x84\x03`P\x81\x10a:\xC8Wa:\xC8aVwV[` \x02\x01Qa:\xEF\x89`\x02\x86\x03`P\x81\x10a:\xE5Wa:\xE5aVwV[` \x02\x01QaLIV[\x01\x01\x01\x86\x82`P\x81\x10a;\x04Wa;\x04aVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a:nV[P_[`\x08\x81\x10\x15a;qW\x88\x81`\x08\x81\x10a;>Wa;>aVwV[` \x02\x01Q\x85\x82`\x08\x81\x10a;UWa;UaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a;#V[P_[`P\x81\x10\x15a<|W_\x86\x82`P\x81\x10a;\x90Wa;\x90aVwV[` \x02\x01Q\x89\x83`P\x81\x10a;\xA7Wa;\xA7aVwV[` \x02\x01Q`\x80\x88\x01Q`\xA0\x89\x01Q`\xC0\x8A\x01Q\x82\x19\x16\x91\x16\x18`\x80\x89\x01Qa;\xCF\x90aLoV[\x89`\x07` \x02\x01Q\x01\x01\x01\x01\x90P_a<\x07\x87\x82` \x02\x01Q\x88`\x01` \x02\x01Q\x89`\x02` \x02\x01Q\x80\x82\x16\x90\x83\x16\x91\x90\x92\x16\x18\x18\x90V[\x87Qa<\x12\x90aL\x91V[`\xC0\x89\x01\x80Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x81\x16`\xE0\x8C\x01R`\xA0\x8B\x01\x80Q\x82\x16\x90\x92R`\x80\x8B\x01\x80Q\x82\x16\x90\x92R``\x8B\x01\x80Q\x87\x01\x82\x16\x90\x92R`@\x8B\x01\x80Q\x82\x16\x90\x92R` \x8B\x01\x80Q\x82\x16\x90\x92R\x8AQ\x81\x16\x90\x91R\x91\x01\x90\x92\x01\x90\x91\x16\x86RP`\x01\x01a;tV[P_[`\x08\x81\x10\x15a<\xCFW\x84\x81`\x08\x81\x10a<\x9AWa<\x9AaVwV[` \x02\x01Q\x89\x82`\x08\x81\x10a<\xB1Wa<\xB1aVwV[` \x02\x01\x80Q\x91\x90\x91\x01g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90R`\x01\x01a<\x7FV[P`\x80\x01a9\xE8V[PPPPPPPPPPPV[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10a=\x04Wa=\x04aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x03\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a=\x84W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03a=\xB4W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10a=\xD6Wa=\xD6aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x15a>4W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05\x1Ei\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a>`\x90`\x01aW5V[a>{`\x01i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x88\x90\x1C\x16aW\"V[`\xA0\x1B`P\x91\x90\x91\x1B\x91\x90\x91\x17\x17\x90V[_a\x05\x1E\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1A%V[____a>\xB7\x86\x86`0a'\xF2V[\x91P\x91P` \x81\x11\x15a?\x18W_a>\xD0` \x83aW\"V[\x90Pa>\xDD\x81` aW\"V[a>\xE8\x90`\x08aZ\xC0V[a>\xF3\x88\x85\x84a\"\x88V[\x90\x1Ca?\n\x88a?\x03\x84\x87aW5V[` a\"\x88V[_\x1C\x94P\x94PPPPa?CV[_a?$\x82` aW\"V[a?/\x90`\x08aZ\xC0V[a?:\x88\x85\x85a\"\x88V[\x91\x95P\x1C\x92PPP[\x92P\x92\x90PV[_\x80\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a?jWa?jaVwV[\x01` \x01Q`\xF8\x1C\x90Pi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x84\x90\x1C\x81\x16\x90`\xA0\x85\x90\x1C\x16`\x17\x83\x14\x15\x80a?\x9EWP\x80`\r\x14\x15[\x80\x15a?\xB9WP\x82`\xFF\x16`\x18\x14\x15\x80a?\xB9WP\x80`\x0F\x14\x15[\x15a?\xF0W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x85`\x01a?\xFD\x83\x85aW5V[a@\x07\x91\x90aW\"V[\x81Q\x81\x10a@\x17Wa@\x17aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7FZ\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a@\x97W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_[a@\xA4`\x01\x83aW\"V[\x81\x10\x15aA#W_\x87a@\xB7\x83\x86aW5V[\x81Q\x81\x10a@\xC7Wa@\xC7aVwV[\x01` \x01Q`\xF8\x1C\x90P`0\x81\x10\x80a@\xE3WP`9\x81`\xFF\x16\x11[\x15aA\x1AW`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P`\x01\x01a@\x99V[P_\x81`\r\x03aApW`\x05`0\x88\x85\x81Q\x81\x10aACWaACaVwV[\x01` \x01QaAU\x91\x90`\xF8\x1CaY3V[`\xFF\x16\x10aAeWa\x07laAiV[a\x07\xD0[\x90PaA\xFDV[`0\x87aA~\x85`\x01aW5V[\x81Q\x81\x10aA\x8EWaA\x8EaVwV[\x01` \x01QaA\xA0\x91\x90`\xF8\x1CaY3V[aA\xAB\x90`daYLV[`\xFF\x16`0\x88\x85\x81Q\x81\x10aA\xC2WaA\xC2aVwV[\x01` \x01QaA\xD4\x91\x90`\xF8\x1CaY3V[aA\xE3\x90`\xFF\x16a\x03\xE8a[WV[aA\xED\x91\x90a[tV[\x90PaA\xFA`\x02\x84aW5V[\x92P[`0\x87aB\x0B\x85`\x01aW5V[\x81Q\x81\x10aB\x1BWaB\x1BaVwV[` \x01\x01Q`\xF8\x1C`\xF8\x1B`\xF8\x1C`0\x89\x86\x81Q\x81\x10aB=WaB=aVwV[\x01` \x01QaBO\x91\x90`\xF8\x1CaY3V[aBZ\x90`\naYLV[aBd\x91\x90a[\x8EV[aBn\x91\x90aY3V[aB{\x90`\xFF\x16\x82a[tV[\x90P_`0\x88aB\x8C\x86`\x03aW5V[\x81Q\x81\x10aB\x9CWaB\x9CaVwV[\x01` \x01Q`\xF8\x1C`0\x8AaB\xB2\x88`\x02aW5V[\x81Q\x81\x10aB\xC2WaB\xC2aVwV[\x01` \x01QaB\xD4\x91\x90`\xF8\x1CaY3V[aB\xDF\x90`\naYLV[aB\xE9\x91\x90a[\x8EV[aB\xF3\x91\x90aY3V[\x90P_`0\x89aC\x04\x87`\x05aW5V[\x81Q\x81\x10aC\x14WaC\x14aVwV[\x01` \x01Q`\xF8\x1C`0\x8BaC*\x89`\x04aW5V[\x81Q\x81\x10aC:WaC:aVwV[\x01` \x01QaCL\x91\x90`\xF8\x1CaY3V[aCW\x90`\naYLV[aCa\x91\x90a[\x8EV[aCk\x91\x90aY3V[\x90P_`0\x8AaC|\x88`\x07aW5V[\x81Q\x81\x10aC\x8CWaC\x8CaVwV[\x01` \x01Q`\xF8\x1C`0\x8CaC\xA2\x8A`\x06aW5V[\x81Q\x81\x10aC\xB2WaC\xB2aVwV[\x01` \x01QaC\xC4\x91\x90`\xF8\x1CaY3V[aC\xCF\x90`\naYLV[aC\xD9\x91\x90a[\x8EV[aC\xE3\x91\x90aY3V[\x90P_`0\x8BaC\xF4\x89`\taW5V[\x81Q\x81\x10aD\x04WaD\x04aVwV[\x01` \x01Q`\xF8\x1C`0\x8DaD\x1A\x8B`\x08aW5V[\x81Q\x81\x10aD*WaD*aVwV[\x01` \x01QaD<\x91\x90`\xF8\x1CaY3V[aDG\x90`\naYLV[aDQ\x91\x90a[\x8EV[aD[\x91\x90aY3V[\x90P_`0\x8CaDl\x8A`\x0BaW5V[\x81Q\x81\x10aD|WaD|aVwV[\x01` \x01Q`\xF8\x1C`0\x8EaD\x92\x8C`\naW5V[\x81Q\x81\x10aD\xA2WaD\xA2aVwV[\x01` \x01QaD\xB4\x91\x90`\xF8\x1CaY3V[aD\xBF\x90`\naYLV[aD\xC9\x91\x90a[\x8EV[aD\xD3\x91\x90aY3V[\x90PaD\xF6\x86a\xFF\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16aL\xB3V[\x9C\x9BPPPPPPPPPPPPV[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10aE%WaE%aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a\x12\x9CW`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10aE\xC4WaE\xC4aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16`\x03`\xFC\x1B\x14aF(W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P_\x19_\x80aFNi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x81\x16\x90`P\x88\x90\x1C\x16aW5V[\x90Pi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x86\x90\x1C\x16\x81\x81\x10\x15aI\xDAW_aFt\x88\x88a\x12\x1DV[\x90PaF\x80\x81\x84aO%V[\x91P\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10aF\xA0WaF\xA0aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03aH\x1FW`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x01\x14aG7W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x88`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10aGZWaGZaVwV[\x01` \x01Q`\xF8\x1C\x90P\x80\x15\x80\x15\x90aGwWP\x80`\xFF\x16`\xFF\x14\x15[\x15aG\xAEW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80`\xFF\x16`\xFF\x14\x94P\x83\x83\x03aH\x05W\x84\x15\x15\x87\x15\x15\x14aG\xFBW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPPa\x05\x1EV[aH\x0F\x89\x83a\x1DLV[\x91PaH\x1B\x82\x85aO%V[\x92PP[\x83\x15\x15\x86\x15\x15\x14aH\\W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10aHzWaHzaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03aIfW`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03aI\x10W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_aI\x1B\x89\x83a\"\xC5V[\x90Pg\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aI_W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x94PaI\x98V[`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x82\x14aI\xD1W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPa\x05\x1EV[\x82\x15\x15\x85\x15\x15\x14aJ\x17W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPP\x93\x92PPPV[_aJ,\x84\x84aO\x81V[\x90P\x81\x15aJvW\x80`\x04\x16`\x04\x14aJqW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[aJ\xB3V[\x80`\x80\x16`\x80\x14aJ\xB3W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPV[``_aJ\xC7\x83`\x08aZ\xC0V[`\xC0\x1B\x90P_aJ\xD8`\x80\x85a[1V[\x90P_`p\x82\x10\x15aJ\xF6WaJ\xEF\x82`waW\"V[\x90PaK\x04V[aK\x01\x82`\xF7aW\"V[\x90P[_\x81g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aK\x1EWaK\x1EaS7V[`@Q\x90\x80\x82R\x80`\x1F\x01`\x1F\x19\x16` \x01\x82\x01`@R\x80\x15aKHW` \x82\x01\x81\x806\x837\x01\x90P[P\x90P_aKl\x84aKZ\x89\x8BaW5V[aKd\x91\x90aW\"V[\x8A\x90\x86a\x19dV[`@Q\x90\x91PaK\xA6\x90\x82\x90\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x85\x90\x89\x90` \x01a[\xA7V[`@Q` \x81\x83\x03\x03\x81R\x90`@R\x95PPPPPP\x93\x92PPPV[_[`\x10\x81\x10\x15aJ\xB3WaK\xEDaK\xDC\x82`\x08aZ\xC0V[aK\xE6\x90\x84aW5V[\x85\x90aR6V[\x83\x82`\x10\x81\x10aK\xFFWaK\xFFaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01aK\xC5V[_`\x07\x82g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1CaL6\x83`\x08aR\x9EV[aLA\x84`\x01aR\x9EV[\x18\x18\x92\x91PPV[_`\x06\x82g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1CaLd\x83`=aR\x9EV[aLA\x84`\x13aR\x9EV[_aL{\x82`)aR\x9EV[aL\x86\x83`\x12aR\x9EV[aLA\x84`\x0EaR\x9EV[_aL\x9D\x82`'aR\x9EV[aL\xA8\x83`\"aR\x9EV[aLA\x84`\x1CaR\x9EV[_a\x07\xB2\x87\x10\x15aL\xC2W__\xFD[\x85`\x01\x11\x15\x80\x15aL\xD4WP`\x0C\x86\x11\x15[aL\xDCW__\xFD[\x84`\x01\x11\x15\x80\x15aL\xEEWP`\x1F\x85\x11\x15[aL\xF6W__\xFD[\x85`\x02\x03aMUW`\x1C\x85\x11\x15\x80aMHWP\x84`\x1D\x14\x80\x15aMHWPaM\x1F`\x04\x88a[1V[\x15\x80\x15aMHWPaM2`d\x88a[1V[\x15\x15\x80aMHWPaMFa\x01\x90\x88a[1V[\x15[aMPW__\xFD[aM\x8CV[\x85`\x04\x14\x80aMdWP\x85`\x06\x14[\x80aMoWP\x85`\t\x14[\x80aMzWP\x85`\x0B\x14[\x15aM\x8CW`\x1E\x85\x11\x15aM\x8CW__\xFD[`\x17\x84\x11\x15aM\x99W__\xFD[`;\x83\x11\x15aM\xA6W__\xFD[`;\x82\x11\x15aM\xB3W__\xFD[\x86\x86\x86_b%=\x8C`\x04`d`\x0CaM\xCC`\x0E\x88a\\\x1AV[aM\xD6\x91\x90a\\9V[aM\xE2\x88a\x13$a\\\x81V[aM\xEC\x91\x90a\\\x81V[aM\xF6\x91\x90a\\9V[aN\x01\x90`\x03a\\\xA8V[aN\x0B\x91\x90a\\9V[`\x0C\x80aN\x19`\x0E\x88a\\\x1AV[aN#\x91\x90a\\9V[aN.\x90`\x0Ca\\\xA8V[aN9`\x02\x88a\\\x1AV[aNC\x91\x90a\\\x1AV[aNO\x90a\x01oa\\\xA8V[aNY\x91\x90a\\9V[`\x04`\x0CaNh`\x0E\x89a\\\x1AV[aNr\x91\x90a\\9V[aN~\x89a\x12\xC0a\\\x81V[aN\x88\x91\x90a\\\x81V[aN\x94\x90a\x05\xB5a\\\xA8V[aN\x9E\x91\x90a\\9V[aN\xAAa}K\x87a\\\x1AV[aN\xB4\x91\x90a\\\x81V[aN\xBE\x91\x90a\\\x81V[aN\xC8\x91\x90a\\\x1AV[aN\xD2\x91\x90a\\\x1AV[\x90P\x85\x87\x89aN\xE2\x84`\x18aZ\xC0V[aN\xEC\x91\x90aW5V[aN\xF7\x90`<aZ\xC0V[aO\x01\x91\x90aW5V[aO\x0C\x90`<aZ\xC0V[aO\x16\x91\x90aW5V[\x9B\x9APPPPPPPPPPPV[_aO/\x83a\x13\xB9V[aOE\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16aW5V[\x90P\x81\x81\x11\x15a\x07\xDAW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10aO\xA0WaO\xA0aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x03\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14aP W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03aPPW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10aPsWaPsaVwV[\x01` \x01Q`\xF8\x1C\x90P`\x07\x81\x11\x15aP\xB8W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_aP\xD4`\x01i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x16aW\"V[\x90P` \x81\x11\x15aP\xF8W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80_\x03aQAW\x81\x15aQ7W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x92PPPa\x07\xDAV[\x81\x15aQ\xC8W_aQU`\x01\x80\x85\x1BaW\"V[\x90P\x80\x86aQs\x84i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x8A\x90\x1C\x16aW5V[\x81Q\x81\x10aQ\x83WaQ\x83aVwV[\x01` \x01Q`\xF8\x1C\x16`\xFF\x16\x15aQ\xC6W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P[_\x80[\x82\x81\x10\x15aR,WaQ\xDE\x81`\x08aZ\xC0V[\x87\x82aQ\xFBi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x8B\x90\x1C\x16`\x01aW5V[aR\x05\x91\x90aW5V[\x81Q\x81\x10aR\x15WaR\x15aVwV[\x01` \x01Q`\xF8\x1C\x90\x1B\x91\x90\x91\x17\x90`\x01\x01aQ\xCBV[P\x95\x94PPPPPV[_aRB\x82`\x08aW5V[\x83Q\x10\x15aR\x92W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x01` \x01Q`\xC0\x1C\x90V[_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x81\x16\x90\x83\x16\x1CaR\xBA\x83`@a\\\xF3V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x84g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1B\x17\x90P\x92\x91PPV[`@Q\x80a\n\0\x01`@R\x80`P\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[`@Q\x80a\x01\0\x01`@R\x80`\x08\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[`@Q\x80a\x02\0\x01`@R\x80`\x10\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`A`\x04R`$_\xFD[_\x82`\x1F\x83\x01\x12aSsW__\xFD[\x815g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aS\x8DWaS\x8DaS7V[`@Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`?\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F\x85\x01\x16\x01\x16\x81\x01\x81\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17\x15aS\xF9WaS\xF9aS7V[`@R\x81\x81R\x83\x82\x01` \x01\x85\x10\x15aT\x10W__\xFD[\x81` \x85\x01` \x83\x017_\x91\x81\x01` \x01\x91\x90\x91R\x93\x92PPPV[___``\x84\x86\x03\x12\x15aT>W__\xFD[\x835g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aTTW__\xFD[aT`\x86\x82\x87\x01aSdV[\x93PP` \x84\x015\x91P`@\x84\x015g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aT\x83W__\xFD[aT\x8F\x86\x82\x87\x01aSdV[\x91PP\x92P\x92P\x92V[__`@\x83\x85\x03\x12\x15aT\xAAW__\xFD[\x825g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aT\xC0W__\xFD[aT\xCC\x85\x82\x86\x01aSdV[\x95` \x94\x90\x94\x015\x94PPPPV[_` \x82\x84\x03\x12\x15aT\xEBW__\xFD[P5\x91\x90PV[_\x81Q\x80\x84R\x80` \x84\x01` \x86\x01^_` \x82\x86\x01\x01R` \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F\x83\x01\x16\x85\x01\x01\x91PP\x92\x91PPV[` \x81R\x81Q\x15\x15` \x82\x01Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF` \x83\x01Q\x16`@\x82\x01R`@\x82\x01Q`\x07\x0B``\x82\x01R``\x82\x01Q`\x80\x82\x01R_`\x80\x83\x01Q`\xA0\x80\x84\x01Ra\x06\x98`\xC0\x84\x01\x82aT\xF2V[_` \x82\x84\x03\x12\x15aU\x9FW__\xFD[\x815s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x14a\x05\x1EW__\xFD[__` \x83\x85\x03\x12\x15aU\xD3W__\xFD[\x825g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aU\xE9W__\xFD[\x83\x01`\x1F\x81\x01\x85\x13aU\xF9W__\xFD[\x805g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aV\x0FW__\xFD[\x85` \x82`\x05\x1B\x84\x01\x01\x11\x15aV#W__\xFD[` \x91\x90\x91\x01\x95\x90\x94P\x92PPPV[` \x81R_a\x05\x1E` \x83\x01\x84aT\xF2V[_` \x82\x84\x03\x12\x15aVUW__\xFD[\x815g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aVkW__\xFD[a\x06\x98\x84\x82\x85\x01aSdV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`2`\x04R`$_\xFD[`\x01\x81\x81\x1C\x90\x82\x16\x80aV\xB8W`\x7F\x82\x16\x91P[` \x82\x10\x81\x03aV\xEFW\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\"`\x04R`$_\xFD[P\x91\x90PV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x11`\x04R`$_\xFD[\x81\x81\x03\x81\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[\x80\x82\x01\x80\x82\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\x07\x82\x81\x0B\x90\x82\x90\x0B\x03\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\0\0\0\0\0\0\0\x81\x12g\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x13\x17\x15a\x07\xDAWa\x07\xDAaV\xF5V[_\x81Q\x80` \x84\x01\x85^_\x93\x01\x92\x83RP\x90\x91\x90PV[\x85\x15\x15`\xF8\x1B\x81R\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x85`\xC0\x1B\x16`\x01\x82\x01R\x83`\xC0\x1B`\t\x82\x01R\x82`\x11\x82\x01R_aW\xF5`1\x83\x01\x84aW\x8EV[\x97\x96PPPPPPPV[`\x1F\x82\x11\x15a\x084W\x82\x82\x11\x15a\x084W\x80_R` _ `\x1F\x84\x01`\x05\x1C` \x85\x10\x15aX+WP_[\x90\x81\x01\x90`\x1F\x84\x01`\x05\x1C\x03_[\x81\x81\x10\x15aXNW_\x83\x82\x01U`\x01\x01aX9V[PPPPPPV[\x81Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aXpWaXpaS7V[aX\x84\x81aX~\x84TaV\xA4V[\x84aX\0V[` `\x1F\x82\x11`\x01\x81\x14aX\xB6W_\x83\x15aX\x9FWP\x84\x82\x01Q[_\x19`\x03\x85\x90\x1B\x1C\x19\x16`\x01\x84\x90\x1B\x17\x84UaY,V[_\x84\x81R` \x81 \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x85\x16\x91[\x82\x81\x10\x15aY\x03W\x87\x85\x01Q\x82U` \x94\x85\x01\x94`\x01\x90\x92\x01\x91\x01aX\xE3V[P\x84\x82\x10\x15aY W\x86\x84\x01Q_\x19`\x03\x87\x90\x1B`\xF8\x16\x1C\x19\x16\x81U[PP`\x01\x83`\x01\x1B\x01\x84U[PPPPPV[`\xFF\x82\x81\x16\x82\x82\x16\x03\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\xFF\x81\x81\x16\x83\x82\x16\x02\x90\x81\x16\x90\x81\x81\x14aYhWaYhaV\xF5V[P\x92\x91PPV[`\x80\x81R_aY\x81`\x80\x83\x01\x87aT\xF2V[\x82\x81\x03` \x84\x01RaY\x93\x81\x87aT\xF2V[\x90P\x82\x81\x03`@\x84\x01RaY\xA7\x81\x86aT\xF2V[\x90P\x82\x81\x03``\x84\x01RaW\xF5\x81\x85aT\xF2V[_` \x82\x84\x03\x12\x15aY\xCBW__\xFD[\x81Q\x80\x15\x15\x81\x14a\x05\x1EW__\xFD[`\x01\x81[`\x01\x84\x11\x15a*NW\x80\x85\x04\x81\x11\x15aY\xF9WaY\xF9aV\xF5V[`\x01\x84\x16\x15aZ\x07W\x90\x81\x02\x90[`\x01\x93\x90\x93\x1C\x92\x80\x02aY\xDEV[_\x82aZ#WP`\x01a\x07\xDAV[\x81aZ/WP_a\x07\xDAV[\x81`\x01\x81\x14aZEW`\x02\x81\x14aZOWaZkV[`\x01\x91PPa\x07\xDAV[`\xFF\x84\x11\x15aZ`WaZ`aV\xF5V[PP`\x01\x82\x1Ba\x07\xDAV[P` \x83\x10a\x013\x83\x10\x16`N\x84\x10`\x0B\x84\x10\x16\x17\x15aZ\x8EWP\x81\x81\na\x07\xDAV[aZ\x9A_\x19\x84\x84aY\xDAV[\x80_\x19\x04\x82\x11\x15aZ\xADWaZ\xADaV\xF5V[\x02\x93\x92PPPV[_a\x05\x1E\x83\x83aZ\x15V[\x80\x82\x02\x81\x15\x82\x82\x04\x84\x14\x17a\x07\xDAWa\x07\xDAaV\xF5V[__\x19\x82\x03aZ\xE8WaZ\xE8aV\xF5V[P`\x01\x01\x90V[_\x81aZ\xFDWaZ\xFDaV\xF5V[P_\x19\x01\x90V[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x12`\x04R`$_\xFD[_\x82a[?Wa[?a[\x04V[P\x06\x90V[_\x82a[RWa[Ra[\x04V[P\x04\x90V[a\xFF\xFF\x81\x81\x16\x83\x82\x16\x02\x90\x81\x16\x90\x81\x81\x14aYhWaYhaV\xF5V[a\xFF\xFF\x81\x81\x16\x83\x82\x16\x01\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\xFF\x81\x81\x16\x83\x82\x16\x01\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[_a[\xB2\x82\x87aW\x8EV[\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x86\x16\x81Ra[\xE4`\x01\x82\x01\x86aW\x8EV[\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x94\x90\x94\x16\x84RPP`\x08\x90\x91\x01\x94\x93PPPPV[\x81\x81\x03_\x83\x12\x80\x15\x83\x83\x13\x16\x83\x83\x12\x82\x16\x17\x15aYhWaYhaV\xF5V[_\x82a\\GWa\\Ga[\x04V[_\x19\x83\x14\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x83\x14\x16\x15a\\|Wa\\|aV\xF5V[P\x05\x90V[\x80\x82\x01\x82\x81\x12_\x83\x12\x80\x15\x82\x16\x82\x15\x82\x16\x17\x15a\\\xA0Wa\\\xA0aV\xF5V[PP\x92\x91PPV[\x80\x82\x02_\x82\x12\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x84\x14\x16\x15a\\\xDFWa\\\xDFaV\xF5V[\x81\x81\x05\x83\x14\x82\x15\x17a\x07\xDAWa\x07\xDAaV\xF5V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x81\x16\x82\x82\x16\x03\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V\xFE\xFC\x02T\xEB\xA6\x08\xC1\xF3hp\xE2\x9A\xDA\x90\xBEF82\x92sn\x89K\xFF\xF6r\xD9\x89DKPQ\xE54\xA4\xB1\xF6\xDB\xE3\xC0\xBCX\x1A2\xB7\xB1v\x07\x0E\xDE\x12\xD6\x9A?\xEA!\x1Bf\xE7R\xCF}\xD1\xDD\t_o\x13p\xF4\x17\x08C\xD9\xDC\x10\x01!\xE4\xCFc\x01(\tfD\x87\xC9yb\x840M\xC5?\xF4\xFC\x02T\xEB\xA6\x08\xC1\xF3hp\xE2\x9A\xDA\x90\xBEF82\x92sn\x89K\xFF\xF6r\xD9\x89DKPQ\xE54\xA4\xB1\xF6\xDB\xE3\xC0\xBCX\x1A2\xB7\xB1v\x07\x0E\xDE\x12\xD6\x9A?\xEA!\x1Bf\xE7R\xCF}\xD1\xDD\t_o\x13p\xF4\x17\x08C\xD9\xDC\x10\x01!\xE4\xCFc\x01(\tfD\x87\xC9yb\x840M\xC5?\xF4",
    );
    /// The runtime bytecode of the contract, as deployed on the network.
    ///
    /// ```text
    ///0x608060405234801561000f575f5ffd5b50600436106101b0575f3560e01c80638cb50c44116100f3578063ab68988d11610093578063af9bdbc21161006e578063af9bdbc21461048b578063c59e43e5146104b2578063f2fde38b146104c5578063f69a82fe146104d8575f5ffd5b8063ab68988d1461043c578063ad1fd8bd14610451578063aeb255ea14610464575f5ffd5b80639083dd9d116100ce5780639083dd9d146103e85780639c3256ed146103fb5780639ce4db621461040e5780639ecc005014610421575f5ffd5b80638cb50c441461038e5780638da5cb5b146103a15780638fb57b62146103c1575f5ffd5b80634294857f1161015e5780634e33f7ca116101395780634e33f7ca1461030957806358e3139e146103305780635ab709041461035457806377f2dd741461037b575f5ffd5b80634294857f14610299578063441b31df146102bb5780634519a352146102e2575f5ffd5b806328c546371161018e57806328c5463714610202578063328a93e81461022257806335dec5d114610254575f5ffd5b8063031cf067146101b45780630890702c146101da5780632075ae04146101ed575b5f5ffd5b6101c76101c236600461542c565b6104ff565b6040519081526020015b60405180910390f35b6101c76101e8366004615499565b610525565b6102006101fb3660046154db565b610558565b005b610215610210366004615499565b6105d7565b6040516101d1919061553e565b6102446102303660046154db565b60036020525f908152604090205460ff1681565b60405190151581526020016101d1565b6005546102749073ffffffffffffffffffffffffffffffffffffffff1681565b60405173ffffffffffffffffffffffffffffffffffffffff90911681526020016101d1565b6102446102a73660046154db565b5f9081526003602052604090205460ff1690565b6101c77f3c3e2e5f1dd14dee5db88341ba71521e939afdb7881aa24c9f1e1c007a2fa8b681565b6101c77f6351d72a43cb42fb9a2531a28608c278c89629f8f025b5f5dc705f3fe45e950a81565b6102747f000000000000000000000000000000000000000000000000000000000000000081565b61033b6396258ff581565b60405167ffffffffffffffff90911681526020016101d1565b6101c77fbd74344bb507daeb9ed315bc535f24a236ccab72c5cd6945fb0efe5c037e209781565b61021561038936600461542c565b610646565b61020061039c3660046154db565b6106a0565b6004546102749073ffffffffffffffffffffffffffffffffffffffff1681565b6101c77f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18581565b6102006103f636600461558f565b6106b2565b6102156104093660046154db565b610794565b61020061041c3660046155c2565b6107e0565b6104295f1981565b60405160079190910b81526020016101d1565b610444610839565b6040516101d19190615633565b6101c761045f366004615645565b610855565b6101c77f45529d8772b07ebd6d507a1680da791f4a2192882bf89d518801579f7a5167d281565b6101c77f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e81565b6104446104c03660046154db565b610897565b6102006104d336600461558f565b61092e565b6101c77fb60fee1fd85f867dd7c8d16884a49a20287ebe4c0fb49294e9825988aa8e42b481565b5f5f61050a85610a10565b905061051a858260018787610af2565b5090505b9392505050565b5f6040517fd587652000000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b610560610ee0565b5f8181526003602052604090205460ff16156105d4575f8181526003602052604080822080547fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0016905551339183917f875e80e04c071a07000116daf291ae83b2e0b2f016b5369482c5b855dfd846979190a35b50565b6106146040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6040517fd587652000000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b6106836040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6106988461069086610a10565b5f8686610af2565b949350505050565b6106a981610f33565b6105d481610f6a565b6106ba610ee0565b73ffffffffffffffffffffffffffffffffffffffff8116610707576040517f59180dc600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60055460405173ffffffffffffffffffffffffffffffffffffffff8084169216907f99f8e0b3045f0b2f05192da79e25a5564759735adfee8dd3a642ba1093a7c936905f90a3600580547fffffffffffffffffffffffff00000000000000000000000000000000000000001673ffffffffffffffffffffffffffffffffffffffff92909216919091179055565b6107d16040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b6107da82610fe6565b92915050565b5f5b818110156108345761080b8383838181106107ff576107ff615677565b90506020020135610f33565b61082c83838381811061082057610820615677565b90506020020135610f6a565b6001016107e2565b505050565b604051806080016040528060608152602001615d146060913981565b5f5f61086083611173565b90506108718382600360fc1b61117e565b5f61087c848361121d565b905061088d8482600360fc1b61117e565b61069884826112bb565b5f60208190529081526040902080546108af906156a4565b80601f01602080910402602001604051908101604052809291908181526020018280546108db906156a4565b80156109265780601f106108fd57610100808354040283529160200191610926565b820191905f5260205f20905b81548152906001019060200180831161090957829003601f168201915b505050505081565b610936610ee0565b73ffffffffffffffffffffffffffffffffffffffff8116610983576040517f49e27cff00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60045460405173ffffffffffffffffffffffffffffffffffffffff8084169216907f8be0079c531659141344cd1fd0a4f28419497f9722a3daafe3b4186f6b6457e0905f90a3600480547fffffffffffffffffffffffff00000000000000000000000000000000000000001673ffffffffffffffffffffffffffffffffffffffff92909216919091179055565b805160208201205f907fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8101610a6857507f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18592915050565b5f610a7284611173565b9050610a838482600360fc1b61117e565b8351610a8e826113b9565b14610aac57604051632aaefa3360e21b815260040160405180910390fd5b5f610ab7858361121d565b9050610ac88582600360fc1b61117e565b610ae969ffffffffffffffffffff8216610ae1836113b9565b8791906113fd565b95945050505050565b610b2f6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b610b6c6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858614610cad57610b9c84610fe6565b90505f81608001515111610bf75760405162461bcd60e51b815260206004820152601660248201527f706172656e74206365727420756e76657269666965640000000000000000000060448201526064015b60405180910390fd5b610c0084611463565b8051610c4e5760405162461bcd60e51b815260206004820152601760248201527f706172656e742063657274206973206e6f7420612043410000000000000000006044820152606401610bee565b841580610c615750604081015160070b15155b610cad5760405162461bcd60e51b815260206004820152601360248201527f6d6178506174684c656e206578636565646564000000000000000000000000006044820152606401610bee565b5f610cb787610fe6565b90508060800151515f14610e1457610cd6610cd18861158e565b6115f0565b602081015167ffffffffffffffff16421115610d345760405162461bcd60e51b815260206004820152600c60248201527f63657274206578706972656400000000000000000000000000000000000000006044820152606401610bee565b8051151586151514610d885760405162461bcd60e51b815260206004820152601060248201527f63657274206973206e6f742061204341000000000000000000000000000000006044820152606401610bee565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858714610e0b575f878152600160205260409020548514610e0b5760405162461bcd60e51b815260206004820152601460248201527f706172656e742063657274206d69736d617463680000000000000000000000006044820152606401610bee565b9150610ae99050565b5f610e218988858861164e565b9092509050610e3088836117e4565b15610e7d5760405162461bcd60e51b815260206004820152600f60248201527f726f6f74206365727420616c69617300000000000000000000000000000000006044820152606401610bee565b610e86816115f0565b610e9088836118a7565b5f88815260016020908152604080832089905560029091528082208390555189917f694e63280ec3524c75db17994cf1341b1dbc3efa9f68ad3f4b8da1f00804828e91a250979650505050505050565b60045473ffffffffffffffffffffffffffffffffffffffff163314610f31576040517f30cd747100000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b565b7fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8101610f62576105d4610ee0565b6105d4611913565b5f8181526003602052604090205460ff1615610f835750565b5f8181526003602052604080822080547fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0016600117905551339183917fd583933aeca95bc15deb9ec8cbfb68dde382b5f3e2d26d7a331e7d7e62d3732d9190a350565b6110236040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b5f828152602081905260408120805461103b906156a4565b80601f0160208091040260200160405190810160405280929190818152602001828054611067906156a4565b80156110b25780601f10611089576101008083540402835291602001916110b2565b820191905f5260205f20905b81548152906001019060200180831161109557829003601f168201915b5050505050905080515f036110fd5750506040805160a0810182525f808252602080830182905282840182905260608301829052835190810190935282526080810191909152919050565b600181015160098201516011830151603180850151855190915f916111309190611128908290615722565b889190611964565b6040805160a08101825260ff9097161515875267ffffffffffffffff909516602087015260079390930b9385019390935260608401526080830152509392505050565b5f6107da825f611a25565b7fff0000000000000000000000000000000000000000000000000000000000000081168369ffffffffffffffffffff8416815181106111bf576111bf615677565b01602001517fff000000000000000000000000000000000000000000000000000000000000001614610834576040517f90cb89b300000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8269ffffffffffffffffffff83168151811061123c5761123c615677565b01602001517f20000000000000000000000000000000000000000000000000000000000000009081161461129c576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b61051e83605084901c69ffffffffffffffffffff16611a25565b611a25565b5f806112c7848461121d565b90505f6112d48583611d4c565b905061130185827f020000000000000000000000000000000000000000000000000000000000000061117e565b5f61130c8683611d4c565b90505f6113198783611d4c565b905061132a8782600360fc1b61117e565b5f61134d8869ffffffffffffffffffff605087901c81169060a088901c166113fd565b90505f61137e605084901c69ffffffffffffffffffff1660a085901c69ffffffffffffffffffff165b8b91906113fd565b604080516020810183905290810184905290915060600160405160208183030381529060405280519060200120965050505050505092915050565b5f69ffffffffffffffffffff8216605083901c69ffffffffffffffffffff1660a084901c69ffffffffffffffffffff166113f39190615735565b6107da9190615722565b82515f9061140b8385615735565b11156114595760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b5091016020012090565b801561155c57611475610cd18261158e565b5f61147f82610fe6565b90508060800151515f036114bf576040517ff01bc33900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b602081015167ffffffffffffffff1642111561151d5760405162461bcd60e51b815260206004820152600c60248201527f63657274206578706972656400000000000000000000000000000000000000006044820152606401610bee565b7fcee269032a3a1f3308d10ab71d1582b3f32ac5283b33b6198b8e512be29e0e7b8201611548575050565b505f90815260016020526040902054611463565b6040517ff01bc33900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18582146115c9575f828152600260205260409020546107da565b7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f18592915050565b5f8181526003602052604090205460ff16156105d45760405162461bcd60e51b815260206004820152600c60248201527f63657274207265766f6b656400000000000000000000000000000000000000006044820152606401610bee565b61168b6040518060a001604052805f151581526020015f67ffffffffffffffff1681526020015f60070b81526020015f8152602001606081525090565b5f5f61169687611173565b905086516116a3826113b9565b146116c157604051632aaefa3360e21b815260040160405180910390fd5b5f6116cc888361121d565b90505f5f5f5f5f6116de8d878e611d72565b94509450945094509450828b606001511461173b5760405162461bcd60e51b815260206004820152601960248201527f697373756572202f207375626a656374206d69736d61746368000000000000006044820152606401610bee565b6117458d876112bb565b97505f8b6040015160070b13801561177357505f8460070b128061177357508a6040015160070b8460070b12155b1561178c5760018b604001516117899190615748565b93505b61179c8d878d608001518d611f8d565b6040518060a001604052808d151581526020018667ffffffffffffffff1681526020018560070b81526020018381526020018281525098505050505050505094509492505050565b5f7f311d96fcd5c5e0ccf72ef548e2ea7d4c0cd53ad7c4cc49e67471aed41d61f1858314801590611813575081515b8015611842575060608201517f3c3e2e5f1dd14dee5db88341ba71521e939afdb7881aa24c9f1e1c007a2fa8b6145b801561186b5750604051806080016040528060608152602001615d146060913951826080015151145b801561051e5750604051806080016040528060608152602001615d14606091398051906020012082608001518051906020012014905092915050565b80516020808301516040808501516060860151608087015192516118d0969592939192016157a5565b604080517fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08184030181529181525f848152602081905220906108349082615856565b60055473ffffffffffffffffffffffffffffffffffffffff163314610f31576040517f2ad3d44f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82516060906119738385615735565b11156119c15760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b8167ffffffffffffffff8111156119da576119da615337565b6040519080825280601f01601f191660200182016040528015611a04576020820181803683370190505b50905060208082019085850101611a1c8282866121ac565b50509392505050565b81515f90611a34836001615735565b10611a5257604051632aaefa3360e21b815260040160405180910390fd5b828281518110611a6457611a64615677565b01602001517f1f000000000000000000000000000000000000000000000000000000000000009081169003611ac5576040517f720059ab00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8084611ad3856001615735565b81518110611ae357611ae3615677565b01602001517f8000000000000000000000000000000000000000000000000000000000000000165f03611b485784611b1c856001615735565b81518110611b2c57611b2c615677565b016020015160f81c9150611b41846002615735565b9050611d0f565b5f85611b55866001615735565b81518110611b6557611b65615677565b60209101015160f81c607f169050801580611b83575060208160ff16115b80611ba65750855160ff8216611b9a876002615735565b611ba49190615735565b115b15611bc457604051632aaefa3360e21b815260040160405180910390fd5b85611bd0866002615735565b81518110611be057611be0615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000165f03611c2657604051632aaefa3360e21b815260040160405180910390fd5b8060ff16600103611c5c5785611c3d866002615735565b81518110611c4d57611c4d615677565b016020015160f81c9250611cd0565b8060ff16600203611c8757611c7c611c75866002615735565b8790612220565b61ffff169250611cd0565b611c92816020615933565b611c9d90600861594c565b60ff16611cb887611caf886002615735565b8460ff16612288565b901c925067ffffffffffffffff831115611cd0575f5ffd5b6080831015611cf257604051632aaefa3360e21b815260040160405180910390fd5b60ff8116611d01866002615735565b611d0b9190615735565b9150505b8451611d1b8383615735565b1115611d3a57604051632aaefa3360e21b815260040160405180910390fd5b605081901b841760a083901b17610ae9565b5f61051e836112b669ffffffffffffffffffff60a086901c811690605087901c16615735565b5f8080806060611d878888600360fc1b61117e565b5f80611d938a8a61121d565b9050611dc08a827fa00000000000000000000000000000000000000000000000000000000000000061117e565b5f611dcb8b83611d4c565b9050611df88b827f020000000000000000000000000000000000000000000000000000000000000061117e565b611e028b82611d4c565b92505f611e0f8c8461121d565b9050611e3269ffffffffffffffffffff60a085901c811690605086901c16615735565b611e5369ffffffffffffffffffff60a084901c811690605085901c16615735565b14611e7157604051632aaefa3360e21b815260040160405180910390fd5b611e7b8c826122c5565b600214611eb4576040517f85f6c88f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050611ec68982603060f81b61117e565b7f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e611f15605083901c69ffffffffffffffffffff1660a084901c69ffffffffffffffffffff165b8c91906113fd565b14611f4c576040517fa54c832500000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b611f78898289611f7369ffffffffffffffffffff60a08e901c81169060508f901c16615735565b612305565b939d929c50909a509850909650945050505050565b5f611f988585611d4c565b9050611fa98582600360fc1b61117e565b7f53ce037f0dfaa43ef13b095f04e68a6b5e3f1519a01a3203a1e6440ba915b87e611fec8669ffffffffffffffffffff605085901c81169060a086901c166113fd565b14612023576040517fa54c832500000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f61202e8683611d4c565b9050855161203b826113b9565b6120519069ffffffffffffffffffff8416615735565b1461206f57604051632aaefa3360e21b815260040160405180910390fd5b5f61208f8769ffffffffffffffffffff881661208a896113b9565b61253d565b90505f61209c8884612664565b6040517fee974d1500000000000000000000000000000000000000000000000000000000815290915073ffffffffffffffffffffffffffffffffffffffff7f0000000000000000000000000000000000000000000000000000000000000000169063ee974d159061211790859085908b908b9060040161596f565b602060405180830381865afa158015612132573d5f5f3e3d5ffd5b505050506040513d601f19601f8201168201806040525081019061215691906159bb565b6121a25760405162461bcd60e51b815260206004820152600b60248201527f696e76616c6964207369670000000000000000000000000000000000000000006044820152606401610bee565b5050505050505050565b602081106121e457815183526121c3602084615735565b92506121d0602083615735565b91506121dd602082615722565b90506121ac565b8015610834575f60016121f8836020615722565b61220490610100615ab5565b61220e9190615722565b83518551821691191617845250505050565b5f61222c826002615735565b8351101561227c5760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b50016020015160f01c90565b5f6020821115612296575f5ffd5b83516122a28385615735565b11156122ac575f5ffd5b506020919092018101519190036101000a5f1901191690565b5f5f5f6122d4858560206127f2565b90925090506122e4816020615722565b6122ef906008615ac0565b6122fa868484612288565b901c95945050505050565b5f8080806060816123168a8a611d4c565b90506123278a82600360fc1b61117e565b612351605082901c69ffffffffffffffffffff1660a083901c69ffffffffffffffffffff16611f0d565b93505f61235e8b83611d4c565b905061236f8b82600360fc1b61117e565b5f61237a8c83611d4c565b905061238b8c82600360fc1b61117e565b6123ad8c69ffffffffffffffffffff605084901c81169060a085901c166113fd565b94505f6123ba8d83611d4c565b90506123cb8d82600360fc1b61117e565b5f6123d68e83611d4c565b90508d69ffffffffffffffffffff8216815181106123f6576123f6615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f8100000000000000000000000000000000000000000000000000000000000000036124505761244d8e82611d4c565b90505b8d69ffffffffffffffffffff82168151811061246e5761246e615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f8200000000000000000000000000000000000000000000000000000000000000036124c8576124c58e82611d4c565b90505b8a6124ea69ffffffffffffffffffff60a084901c811690605085901c16615735565b1461250857604051632aaefa3360e21b815260040160405180910390fd5b6125128e85612a56565b995061251f8e828e612b3d565b985061252b8e836130e4565b95505050505050945094509450945094565b604080516101008101825267cbbb9d5dc1059ed8815267629a292a367cd5076020820152679159015a3070dd179181019190915267152fecd8f70e59396060828101919091526767332667ffc00b316080830152678eb44a876858151160a083015267db0c2e0d64f98fa760c08301526747b5481dbefa4fa460e0830152906125c885858584613440565b80516020808301516040808501516060860151608087015160a088015184517fffffffffffffffff00000000000000000000000000000000000000000000000060c0998a1b81169882019890985295881b8716602887015292871b8616603086015290861b85166038850152851b84169183019190915290921b1660488201526050016040516020818303038152906040529150509392505050565b60605f6126718484613ce5565b90505f61267e8583613e8c565b905061268f8582600360fc1b61117e565b5f61269a868361121d565b90505f6126a78783611d4c565b90506126ca69ffffffffffffffffffff60a086901c811690605087901c16615735565b6126d3846113b9565b6126e99069ffffffffffffffffffff8616615735565b141580612734575061271269ffffffffffffffffffff60a085901c811690605086901c16615735565b61271b826113b9565b6127319069ffffffffffffffffffff8416615735565b14155b1561276b576040517f90cb89b300000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f806127778985613ea7565b90925090505f806127888b86613ea7565b604080517fffffffffffffffffffffffffffffffff00000000000000000000000000000000608098891b81166020830152603082019790975292871b9095166050830152606080830191909152845180830390910181529401909252509098975050505050505050565b5f808469ffffffffffffffffffff85168151811061281257612812615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f020000000000000000000000000000000000000000000000000000000000000014612892576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a084901c69ffffffffffffffffffff169050805f036128c557604051632aaefa3360e21b815260040160405180910390fd5b605084901c69ffffffffffffffffffff1691508482815181106128ea576128ea615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000165f036129bd5760018111156129b8578461292c836001615735565b8151811061293c5761293c615677565b01602001517f80000000000000000000000000000000000000000000000000000000000000009081161461299c576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b816129a681615ad7565b92505080806129b490615aef565b9150505b612a2d565b8482815181106129cf576129cf615677565b01602001517f80000000000000000000000000000000000000000000000000000000000000001615612a2d576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82811115612a4e57604051632aaefa3360e21b815260040160405180910390fd5b935093915050565b5f80612a62848461121d565b90505f612a6f8583611d4c565b90505f612a7c8684613f4a565b9050612a888683613f4a565b935042811115612ada5760405162461bcd60e51b815260206004820152601960248201527f6365727469666963617465206e6f742076616c696420796574000000000000006044820152606401610bee565b67ffffffffffffffff8416421115612b345760405162461bcd60e51b815260206004820152601d60248201527f6365727469666963617465206e6f742076616c696420616e796d6f72650000006044820152606401610bee565b50505092915050565b5f8369ffffffffffffffffffff841681518110612b5c57612b5c615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167fa30000000000000000000000000000000000000000000000000000000000000014612bdc576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f612bfe69ffffffffffffffffffff60a086901c811690605087901c16615735565b9050612c0a858561121d565b9350612c1b8585600360fc1b61117e565b80612c3d69ffffffffffffffffffff60a087901c811690605088901c16615735565b14612c74576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f612c7f868661121d565b5f19935090505f805b5f612caa69ffffffffffffffffffff60a086901c811690605087901c16615735565b905084811115612ce6576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b612cf58985600360fc1b61117e565b5f612d008a8661121d565b9050612d2d8a827f060000000000000000000000000000000000000000000000000000000000000061117e565b5f612d508b69ffffffffffffffffffff605085901c81169060a086901c166113fd565b90505f7f6351d72a43cb42fb9a2531a28608c278c89629f8f025b5f5dc705f3fe45e950a821480612da057507f45529d8772b07ebd6d507a1680da791f4a2192882bf89d518801579f7a5167d282145b90505f612dad8d85611d4c565b90508c69ffffffffffffffffffff821681518110612dcd57612dcd615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f010000000000000000000000000000000000000000000000000000000000000003612f315760a081901c69ffffffffffffffffffff16600114612e64576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8d605083901c69ffffffffffffffffffff1681518110612e8757612e87615677565b016020015160f81c90508015801590612ea457508060ff1660ff14155b15612edb576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b82158015612eec57508060ff1660ff145b15612f23576040517f8e20644900000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b612f2d8e83611d4c565b9150505b84612f5369ffffffffffffffffffff60a084901c811690605085901c16615735565b14612f8a576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b811561305857612f9a8d82614506565b90507f9cae28d5bc34bd0465dace5d79f73d873769d6070fda4a0a238fa0c01ba16af68301613011578615612ffb576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b6001965061300a8d828d6145a5565b9950613058565b8515613049576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b600195506130588d828d614a21565b88850361306957505050505061307f565b6130738d89611d4c565b97505050505050612c88565b81158061308a575080155b806130a25750851580156130a257508460070b5f1914155b156130d9576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050509392505050565b60605f6130f1848461121d565b90506131028482600360fc1b61117e565b5f61310d858361121d565b90505f61311a8683611d4c565b90505f6131278785611d4c565b90505f6131348883613ce5565b905061316188857f060000000000000000000000000000000000000000000000000000000000000061117e565b61318c88847f060000000000000000000000000000000000000000000000000000000000000061117e565b613195856113b9565b6131ab9069ffffffffffffffffffff8716615735565b6131b4846113b9565b6131ca9069ffffffffffffffffffff8616615735565b14158061321357506131db876113b9565b6131f19069ffffffffffffffffffff8916615735565b6131fa836113b9565b6132109069ffffffffffffffffffff8516615735565b14155b1561324a576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b7fb60fee1fd85f867dd7c8d16884a49a20287ebe4c0fb49294e9825988aa8e42b4613295605086901c69ffffffffffffffffffff1660a087901c69ffffffffffffffffffff16611376565b146132cc576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b7fbd74344bb507daeb9ed315bc535f24a236ccab72c5cd6945fb0efe5c037e2097613317605085901c69ffffffffffffffffffff1660a086901c69ffffffffffffffffffff16611376565b1461334e576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b69ffffffffffffffffffff605082901c81169060a083901c166061811415806133805750895161337e8284615735565b115b806133e4575089828151811061339857613398615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f040000000000000000000000000000000000000000000000000000000000000014155b1561341b576040517fa88fd43f00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b613432613429836001615735565b8b906060611964565b9a9950505050505050505050565b60408051610a008101825267428a2f98d728ae228152677137449123ef65cd602082015267b5c0fbcfec4d3b2f9181019190915267e9b5dba58189dbbc6060820152673956c25bf348b53860808201526759f111f1b605d01960a082015267923f82a4af194f9b60c082015267ab1c5ed5da6d811860e082015267d807aa98a30302426101008201526712835b0145706fbe61012082015267243185be4ee4b28c61014082015267550c7dc3d5ffb4e26101608201526772be5d74f27b896f6101808201526780deb1fe3b1696b16101a0820152679bdc06a725c712356101c082015267c19bf174cf6926946101e082015267e49b69c19ef14ad261020082015267efbe4786384f25e3610220820152670fc19dc68b8cd5b561024082015267240ca1cc77ac9c65610260820152672de92c6f592b0275610280820152674a7484aa6ea6e4836102a0820152675cb0a9dcbd41fbd46102c08201526776f988da831153b56102e082015267983e5152ee66dfab61030082015267a831c66d2db4321061032082015267b00327c898fb213f61034082015267bf597fc7beef0ee461036082015267c6e00bf33da88fc261038082015267d5a79147930aa7256103a08201526706ca6351e003826f6103c082015267142929670a0e6e706103e08201526727b70a8546d22ffc610400820152672e1b21385c26c926610420820152674d2c6dfc5ac42aed6104408201526753380d139d95b3df61046082015267650a73548baf63de61048082015267766a0abb3c77b2a86104a08201526781c2c92e47edaee66104c08201526792722c851482353b6104e082015267a2bfe8a14cf1036461050082015267a81a664bbc42300161052082015267c24b8b70d0f8979161054082015267c76c51a30654be3061056082015267d192e819d6ef521861058082015267d69906245565a9106105a082015267f40e35855771202a6105c082015267106aa07032bbd1b86105e08201526719a4c116b8d2d0c8610600820152671e376c085141ab53610620820152672748774cdf8eeb996106408201526734b0bcb5e19b48a861066082015267391c0cb3c5c95a63610680820152674ed8aa4ae3418acb6106a0820152675b9cca4f7763e3736106c082015267682e6ff3d6b2b8a36106e082015267748f82ee5defb2fc6107008201526778a5636f43172f606107208201526784c87814a1f0ab72610740820152678cc702081a6439ec6107608201526790befffa23631e2861078082015267a4506cebde82bde96107a082015267bef9a3f7b2c679156107c082015267c67178f2e372532b6107e082015267ca273eceea26619c61080082015267d186b8c721c0c20761082082015267eada7dd6cde0eb1e61084082015267f57d4f7fee6ed1786108608201526706f067aa72176fba610880820152670a637dc5a2c898a66108a082015267113f9804bef90dae6108c0820152671b710b35131c471b6108e08201526728db77f523047d846109008201526732caab7b40c72493610920820152673c9ebe0a15c9bebc61094082015267431d67c49c100d4c610960820152674cc5d4becb3e42b661098082015267597f299cfc657e2a6109a0820152675fcb6fab3ad6faec6109c0820152676c44198c4a4758176109e082015284516138fe8486615735565b111561394c5760405162461bcd60e51b815260206004820152600d60248201527f4f55545f4f465f424f554e4453000000000000000000000000000000000000006044820152606401610bee565b5f613958868686614ab9565b9050608081516139689190615b31565b156139b55760405162461bcd60e51b815260206004820152600d60248201527f50414444494e475f4552524f52000000000000000000000000000000000000006044820152606401610bee565b6139bd6152da565b6139c56152f9565b6139cd615318565b5f6139d9608089615b44565b6139e4906080615ac0565b90505f5b85518201811015613cd85781811015613a0d57613a088b84838d01614bc3565b613a1a565b613a1a8684848403614bc3565b5f5b6010811015613a6a57838160108110613a3757613a37615677565b6020020151868260508110613a4e57613a4e615677565b67ffffffffffffffff9092166020929092020152600101613a1c565b5060105b6050811015613b2057856010820360508110613a8c57613a8c615677565b6020020151613ab387600f840360508110613aa957613aa9615677565b6020020151614c1b565b876007840360508110613ac857613ac8615677565b6020020151613aef896002860360508110613ae557613ae5615677565b6020020151614c49565b010101868260508110613b0457613b04615677565b67ffffffffffffffff9092166020929092020152600101613a6e565b505f5b6008811015613b7157888160088110613b3e57613b3e615677565b6020020151858260088110613b5557613b55615677565b67ffffffffffffffff9092166020929092020152600101613b23565b505f5b6050811015613c7c575f868260508110613b9057613b90615677565b6020020151898360508110613ba757613ba7615677565b6020020151608088015160a089015160c08a01518219169116186080890151613bcf90614c6f565b89600760200201510101010190505f613c07878260200201518860016020020151896002602002015180821690831691909216181890565b8751613c1290614c91565b60c08901805167ffffffffffffffff90811660e08c015260a08b018051821690925260808b018051821690925260608b0180518701821690925260408b018051821690925260208b01805182169092528a5181169091529101909201909116865250600101613b74565b505f5b6008811015613ccf57848160088110613c9a57613c9a615677565b6020020151898260088110613cb157613cb1615677565b6020020180519190910167ffffffffffffffff169052600101613c7f565b506080016139e8565b5050505050505050505050565b5f8269ffffffffffffffffffff831681518110613d0457613d04615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f030000000000000000000000000000000000000000000000000000000000000014613d84576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a082901c69ffffffffffffffffffff165f03613db457604051632aaefa3360e21b815260040160405180910390fd5b82605083901c69ffffffffffffffffffff1681518110613dd657613dd6615677565b01602001517fff000000000000000000000000000000000000000000000000000000000000001615613e34576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b61051e69ffffffffffffffffffff8316605084901c69ffffffffffffffffffff16613e60906001615735565b613e7b600169ffffffffffffffffffff60a088901c16615722565b60a01b60509190911b919091171790565b5f61051e83605084901c69ffffffffffffffffffff16611a25565b5f5f5f5f613eb7868660306127f2565b915091506020811115613f18575f613ed0602083615722565b9050613edd816020615722565b613ee8906008615ac0565b613ef3888584612288565b901c613f0a88613f038487615735565b6020612288565b5f1c94509450505050613f43565b5f613f24826020615722565b613f2f906008615ac0565b613f3a888585612288565b9195501c925050505b9250929050565b5f808369ffffffffffffffffffff841681518110613f6a57613f6a615677565b016020015160f81c905069ffffffffffffffffffff605084901c81169060a085901c16601783141580613f9e575080600d14155b8015613fb957508260ff166018141580613fb9575080600f14155b15613ff0576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b856001613ffd8385615735565b6140079190615722565b8151811061401757614017615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f5a0000000000000000000000000000000000000000000000000000000000000014614097576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f5b6140a4600183615722565b811015614123575f876140b78386615735565b815181106140c7576140c7615677565b016020015160f81c905060308110806140e3575060398160ff16115b1561411a576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b50600101614099565b505f81600d03614170576005603088858151811061414357614143615677565b0160200151614155919060f81c615933565b60ff16106141655761076c614169565b6107d05b90506141fd565b60308761417e856001615735565b8151811061418e5761418e615677565b01602001516141a0919060f81c615933565b6141ab90606461594c565b60ff1660308885815181106141c2576141c2615677565b01602001516141d4919060f81c615933565b6141e39060ff166103e8615b57565b6141ed9190615b74565b90506141fa600284615735565b92505b60308761420b856001615735565b8151811061421b5761421b615677565b602001015160f81c60f81b60f81c603089868151811061423d5761423d615677565b016020015161424f919060f81c615933565b61425a90600a61594c565b6142649190615b8e565b61426e9190615933565b61427b9060ff1682615b74565b90505f60308861428c866003615735565b8151811061429c5761429c615677565b016020015160f81c60308a6142b2886002615735565b815181106142c2576142c2615677565b01602001516142d4919060f81c615933565b6142df90600a61594c565b6142e99190615b8e565b6142f39190615933565b90505f603089614304876005615735565b8151811061431457614314615677565b016020015160f81c60308b61432a896004615735565b8151811061433a5761433a615677565b016020015161434c919060f81c615933565b61435790600a61594c565b6143619190615b8e565b61436b9190615933565b90505f60308a61437c886007615735565b8151811061438c5761438c615677565b016020015160f81c60308c6143a28a6006615735565b815181106143b2576143b2615677565b01602001516143c4919060f81c615933565b6143cf90600a61594c565b6143d99190615b8e565b6143e39190615933565b90505f60308b6143f4896009615735565b8151811061440457614404615677565b016020015160f81c60308d61441a8b6008615735565b8151811061442a5761442a615677565b016020015161443c919060f81c615933565b61444790600a61594c565b6144519190615b8e565b61445b9190615933565b90505f60308c61446c8a600b615735565b8151811061447c5761447c615677565b016020015160f81c60308e6144928c600a615735565b815181106144a2576144a2615677565b01602001516144b4919060f81c615933565b6144bf90600a61594c565b6144c99190615b8e565b6144d39190615933565b90506144f68661ffff168660ff168660ff168660ff168660ff168660ff16614cb3565b9c9b505050505050505050505050565b5f8269ffffffffffffffffffff83168151811061452557614525615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f04000000000000000000000000000000000000000000000000000000000000001461129c576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8369ffffffffffffffffffff8416815181106145c4576145c4615677565b6020910101517fff0000000000000000000000000000000000000000000000000000000000000016600360fc1b14614628576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505f195f8061464e69ffffffffffffffffffff60a087901c811690605088901c16615735565b905069ffffffffffffffffffff605086901c16818110156149da575f614674888861121d565b90506146808184614f25565b91508769ffffffffffffffffffff8216815181106146a0576146a0615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f01000000000000000000000000000000000000000000000000000000000000000361481f5760a081901c69ffffffffffffffffffff16600114614737576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f88605083901c69ffffffffffffffffffff168151811061475a5761475a615677565b016020015160f81c9050801580159061477757508060ff1660ff14155b156147ae576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8060ff1660ff14945083830361480557841515871515146147fb576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505050505061051e565b61480f8983611d4c565b915061481b8285614f25565b9250505b8315158615151461485c576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8769ffffffffffffffffffff82168151811061487a5761487a615677565b01602001517fff00000000000000000000000000000000000000000000000000000000000000167f0200000000000000000000000000000000000000000000000000000000000000036149665760a081901c69ffffffffffffffffffff165f03614910576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f61491b89836122c5565b9050677fffffffffffffff81111561495f576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b9450614998565b6040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b8282146149d1576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5050505061051e565b82151585151514614a17576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5050509392505050565b5f614a2c8484614f81565b90508115614a765780600416600414614a71576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b614ab3565b80608016608014614ab3576040517f05d3b44e00000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b50505050565b60605f614ac7836008615ac0565b60c01b90505f614ad8608085615b31565b90505f6070821015614af657614aef826077615722565b9050614b04565b614b018260f7615722565b90505b5f8167ffffffffffffffff811115614b1e57614b1e615337565b6040519080825280601f01601f191660200182016040528015614b48576020820181803683370190505b5090505f614b6c84614b5a898b615735565b614b649190615722565b8a9086611964565b604051909150614ba69082907f80000000000000000000000000000000000000000000000000000000000000009085908990602001615ba7565b604051602081830303815290604052955050505050509392505050565b5f5b6010811015614ab357614bed614bdc826008615ac0565b614be69084615735565b8590615236565b838260108110614bff57614bff615677565b67ffffffffffffffff9092166020929092020152600101614bc5565b5f60078267ffffffffffffffff16901c614c3683600861529e565b614c4184600161529e565b181892915050565b5f60068267ffffffffffffffff16901c614c6483603d61529e565b614c4184601361529e565b5f614c7b82602961529e565b614c8683601261529e565b614c4184600e61529e565b5f614c9d82602761529e565b614ca883602261529e565b614c4184601c61529e565b5f6107b2871015614cc2575f5ffd5b85600111158015614cd45750600c8611155b614cdc575f5ffd5b84600111158015614cee5750601f8511155b614cf6575f5ffd5b85600203614d5557601c85111580614d48575084601d148015614d485750614d1f600488615b31565b158015614d485750614d32606488615b31565b151580614d485750614d4661019088615b31565b155b614d50575f5ffd5b614d8c565b8560041480614d645750856006145b80614d6f5750856009145b80614d7a575085600b145b15614d8c57601e851115614d8c575f5ffd5b6017841115614d99575f5ffd5b603b831115614da6575f5ffd5b603b821115614db3575f5ffd5b8686865f62253d8c60046064600c614dcc600e88615c1a565b614dd69190615c39565b614de288611324615c81565b614dec9190615c81565b614df69190615c39565b614e01906003615ca8565b614e0b9190615c39565b600c80614e19600e88615c1a565b614e239190615c39565b614e2e90600c615ca8565b614e39600288615c1a565b614e439190615c1a565b614e4f9061016f615ca8565b614e599190615c39565b6004600c614e68600e89615c1a565b614e729190615c39565b614e7e896112c0615c81565b614e889190615c81565b614e94906105b5615ca8565b614e9e9190615c39565b614eaa617d4b87615c1a565b614eb49190615c81565b614ebe9190615c81565b614ec89190615c1a565b614ed29190615c1a565b9050858789614ee2846018615ac0565b614eec9190615735565b614ef790603c615ac0565b614f019190615735565b614f0c90603c615ac0565b614f169190615735565b9b9a5050505050505050505050565b5f614f2f836113b9565b614f459069ffffffffffffffffffff8516615735565b9050818111156107da576040517f794a0ac700000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f8269ffffffffffffffffffff831681518110614fa057614fa0615677565b6020910101517fff00000000000000000000000000000000000000000000000000000000000000167f030000000000000000000000000000000000000000000000000000000000000014615020576040517f0a4ae2b400000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b60a082901c69ffffffffffffffffffff165f0361505057604051632aaefa3360e21b815260040160405180910390fd5b5f83605084901c69ffffffffffffffffffff168151811061507357615073615677565b016020015160f81c905060078111156150b8576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f6150d4600169ffffffffffffffffffff60a087901c16615722565b905060208111156150f857604051632aaefa3360e21b815260040160405180910390fd5b805f03615141578115615137576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b5f925050506107da565b81156151c8575f615155600180851b615722565b905080866151738469ffffffffffffffffffff60508a901c16615735565b8151811061518357615183615677565b016020015160f81c1660ff16156151c6576040517f142618f600000000000000000000000000000000000000000000000000000000815260040160405180910390fd5b505b5f805b8281101561522c576151de816008615ac0565b87826151fb69ffffffffffffffffffff60508b901c166001615735565b6152059190615735565b8151811061521557615215615677565b016020015160f81c901b91909117906001016151cb565b5095945050505050565b5f615242826008615735565b835110156152925760405162461bcd60e51b815260206004820152601360248201527f696e646578206f7574206f6620626f756e6473000000000000000000000000006044820152606401610bee565b50016020015160c01c90565b5f67ffffffffffffffff8381169083161c6152ba836040615cf3565b67ffffffffffffffff168467ffffffffffffffff16901b17905092915050565b60405180610a0001604052806050906020820280368337509192915050565b6040518061010001604052806008906020820280368337509192915050565b6040518061020001604052806010906020820280368337509192915050565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52604160045260245ffd5b5f82601f830112615373575f5ffd5b813567ffffffffffffffff81111561538d5761538d615337565b6040517fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0603f7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f8501160116810181811067ffffffffffffffff821117156153f9576153f9615337565b604052818152838201602001851015615410575f5ffd5b816020850160208301375f918101602001919091529392505050565b5f5f5f6060848603121561543e575f5ffd5b833567ffffffffffffffff811115615454575f5ffd5b61546086828701615364565b93505060208401359150604084013567ffffffffffffffff811115615483575f5ffd5b61548f86828701615364565b9150509250925092565b5f5f604083850312156154aa575f5ffd5b823567ffffffffffffffff8111156154c0575f5ffd5b6154cc85828601615364565b95602094909401359450505050565b5f602082840312156154eb575f5ffd5b5035919050565b5f81518084528060208401602086015e5f6020828601015260207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe0601f83011685010191505092915050565b6020815281511515602082015267ffffffffffffffff6020830151166040820152604082015160070b6060820152606082015160808201525f608083015160a08084015261069860c08401826154f2565b5f6020828403121561559f575f5ffd5b813573ffffffffffffffffffffffffffffffffffffffff8116811461051e575f5ffd5b5f5f602083850312156155d3575f5ffd5b823567ffffffffffffffff8111156155e9575f5ffd5b8301601f810185136155f9575f5ffd5b803567ffffffffffffffff81111561560f575f5ffd5b8560208260051b8401011115615623575f5ffd5b6020919091019590945092505050565b602081525f61051e60208301846154f2565b5f60208284031215615655575f5ffd5b813567ffffffffffffffff81111561566b575f5ffd5b61069884828501615364565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52603260045260245ffd5b600181811c908216806156b857607f821691505b6020821081036156ef577f4e487b71000000000000000000000000000000000000000000000000000000005f52602260045260245ffd5b50919050565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601160045260245ffd5b818103818111156107da576107da6156f5565b808201808211156107da576107da6156f5565b600782810b9082900b037fffffffffffffffffffffffffffffffffffffffffffffffff80000000000000008112677fffffffffffffff821317156107da576107da6156f5565b5f81518060208401855e5f93019283525090919050565b85151560f81b81527fffffffffffffffff0000000000000000000000000000000000000000000000008560c01b1660018201528360c01b60098201528260118201525f6157f5603183018461578e565b979650505050505050565b601f821115610834578282111561083457805f5260205f20601f840160051c602085101561582b57505f5b90810190601f840160051c035f5b8181101561584e575f83820155600101615839565b505050505050565b815167ffffffffffffffff81111561587057615870615337565b6158848161587e84546156a4565b84615800565b6020601f8211600181146158b6575f831561589f5750848201515b5f19600385901b1c1916600184901b17845561592c565b5f848152602081207fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffe08516915b8281101561590357878501518255602094850194600190920191016158e3565b508482101561592057868401515f19600387901b60f8161c191681555b505060018360011b0184555b5050505050565b60ff82811682821603908111156107da576107da6156f5565b60ff8181168382160290811690818114615968576159686156f5565b5092915050565b608081525f61598160808301876154f2565b828103602084015261599381876154f2565b905082810360408401526159a781866154f2565b905082810360608401526157f581856154f2565b5f602082840312156159cb575f5ffd5b8151801515811461051e575f5ffd5b6001815b6001841115612a4e578085048111156159f9576159f96156f5565b6001841615615a0757908102905b60019390931c9280026159de565b5f82615a23575060016107da565b81615a2f57505f6107da565b8160018114615a455760028114615a4f57615a6b565b60019150506107da565b60ff841115615a6057615a606156f5565b50506001821b6107da565b5060208310610133831016604e8410600b8410161715615a8e575081810a6107da565b615a9a5f1984846159da565b805f1904821115615aad57615aad6156f5565b029392505050565b5f61051e8383615a15565b80820281158282048414176107da576107da6156f5565b5f5f198203615ae857615ae86156f5565b5060010190565b5f81615afd57615afd6156f5565b505f190190565b7f4e487b71000000000000000000000000000000000000000000000000000000005f52601260045260245ffd5b5f82615b3f57615b3f615b04565b500690565b5f82615b5257615b52615b04565b500490565b61ffff8181168382160290811690818114615968576159686156f5565b61ffff81811683821601908111156107da576107da6156f5565b60ff81811683821601908111156107da576107da6156f5565b5f615bb2828761578e565b7fff0000000000000000000000000000000000000000000000000000000000000086168152615be4600182018661578e565b7fffffffffffffffff00000000000000000000000000000000000000000000000094909416845250506008909101949350505050565b8181035f831280158383131683831282161715615968576159686156f5565b5f82615c4757615c47615b04565b5f1983147f800000000000000000000000000000000000000000000000000000000000000083141615615c7c57615c7c6156f5565b500590565b8082018281125f831280158216821582161715615ca057615ca06156f5565b505092915050565b8082025f82127f800000000000000000000000000000000000000000000000000000000000000084141615615cdf57615cdf6156f5565b81810583148215176107da576107da6156f5565b67ffffffffffffffff82811682821603908111156107da576107da6156f556fefc0254eba608c1f36870e29ada90be46383292736e894bfff672d989444b5051e534a4b1f6dbe3c0bc581a32b7b176070ede12d69a3fea211b66e752cf7dd1dd095f6f1370f4170843d9dc100121e4cf63012809664487c9796284304dc53ff4
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static DEPLOYED_BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\x80`@R4\x80\x15a\0\x0FW__\xFD[P`\x046\x10a\x01\xB0W_5`\xE0\x1C\x80c\x8C\xB5\x0CD\x11a\0\xF3W\x80c\xABh\x98\x8D\x11a\0\x93W\x80c\xAF\x9B\xDB\xC2\x11a\0nW\x80c\xAF\x9B\xDB\xC2\x14a\x04\x8BW\x80c\xC5\x9EC\xE5\x14a\x04\xB2W\x80c\xF2\xFD\xE3\x8B\x14a\x04\xC5W\x80c\xF6\x9A\x82\xFE\x14a\x04\xD8W__\xFD[\x80c\xABh\x98\x8D\x14a\x04<W\x80c\xAD\x1F\xD8\xBD\x14a\x04QW\x80c\xAE\xB2U\xEA\x14a\x04dW__\xFD[\x80c\x90\x83\xDD\x9D\x11a\0\xCEW\x80c\x90\x83\xDD\x9D\x14a\x03\xE8W\x80c\x9C2V\xED\x14a\x03\xFBW\x80c\x9C\xE4\xDBb\x14a\x04\x0EW\x80c\x9E\xCC\0P\x14a\x04!W__\xFD[\x80c\x8C\xB5\x0CD\x14a\x03\x8EW\x80c\x8D\xA5\xCB[\x14a\x03\xA1W\x80c\x8F\xB5{b\x14a\x03\xC1W__\xFD[\x80cB\x94\x85\x7F\x11a\x01^W\x80cN3\xF7\xCA\x11a\x019W\x80cN3\xF7\xCA\x14a\x03\tW\x80cX\xE3\x13\x9E\x14a\x030W\x80cZ\xB7\t\x04\x14a\x03TW\x80cw\xF2\xDDt\x14a\x03{W__\xFD[\x80cB\x94\x85\x7F\x14a\x02\x99W\x80cD\x1B1\xDF\x14a\x02\xBBW\x80cE\x19\xA3R\x14a\x02\xE2W__\xFD[\x80c(\xC5F7\x11a\x01\x8EW\x80c(\xC5F7\x14a\x02\x02W\x80c2\x8A\x93\xE8\x14a\x02\"W\x80c5\xDE\xC5\xD1\x14a\x02TW__\xFD[\x80c\x03\x1C\xF0g\x14a\x01\xB4W\x80c\x08\x90p,\x14a\x01\xDAW\x80c u\xAE\x04\x14a\x01\xEDW[__\xFD[a\x01\xC7a\x01\xC26`\x04aT,V[a\x04\xFFV[`@Q\x90\x81R` \x01[`@Q\x80\x91\x03\x90\xF3[a\x01\xC7a\x01\xE86`\x04aT\x99V[a\x05%V[a\x02\0a\x01\xFB6`\x04aT\xDBV[a\x05XV[\0[a\x02\x15a\x02\x106`\x04aT\x99V[a\x05\xD7V[`@Qa\x01\xD1\x91\x90aU>V[a\x02Da\x0206`\x04aT\xDBV[`\x03` R_\x90\x81R`@\x90 T`\xFF\x16\x81V[`@Q\x90\x15\x15\x81R` \x01a\x01\xD1V[`\x05Ta\x02t\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81V[`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x91\x16\x81R` \x01a\x01\xD1V[a\x02Da\x02\xA76`\x04aT\xDBV[_\x90\x81R`\x03` R`@\x90 T`\xFF\x16\x90V[a\x01\xC7\x7F<>._\x1D\xD1M\xEE]\xB8\x83A\xBAqR\x1E\x93\x9A\xFD\xB7\x88\x1A\xA2L\x9F\x1E\x1C\0z/\xA8\xB6\x81V[a\x01\xC7\x7FcQ\xD7*C\xCBB\xFB\x9A%1\xA2\x86\x08\xC2x\xC8\x96)\xF8\xF0%\xB5\xF5\xDCp_?\xE4^\x95\n\x81V[a\x02t\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81V[a\x03;c\x96%\x8F\xF5\x81V[`@Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x91\x16\x81R` \x01a\x01\xD1V[a\x01\xC7\x7F\xBDt4K\xB5\x07\xDA\xEB\x9E\xD3\x15\xBCS_$\xA26\xCC\xABr\xC5\xCDiE\xFB\x0E\xFE\\\x03~ \x97\x81V[a\x02\x15a\x03\x896`\x04aT,V[a\x06FV[a\x02\0a\x03\x9C6`\x04aT\xDBV[a\x06\xA0V[`\x04Ta\x02t\x90s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81V[a\x01\xC7\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x81V[a\x02\0a\x03\xF66`\x04aU\x8FV[a\x06\xB2V[a\x02\x15a\x04\t6`\x04aT\xDBV[a\x07\x94V[a\x02\0a\x04\x1C6`\x04aU\xC2V[a\x07\xE0V[a\x04)_\x19\x81V[`@Q`\x07\x91\x90\x91\x0B\x81R` \x01a\x01\xD1V[a\x04Da\x089V[`@Qa\x01\xD1\x91\x90aV3V[a\x01\xC7a\x04_6`\x04aVEV[a\x08UV[a\x01\xC7\x7FER\x9D\x87r\xB0~\xBDmPz\x16\x80\xDAy\x1FJ!\x92\x88+\xF8\x9DQ\x88\x01W\x9FzQg\xD2\x81V[a\x01\xC7\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~\x81V[a\x04Da\x04\xC06`\x04aT\xDBV[a\x08\x97V[a\x02\0a\x04\xD36`\x04aU\x8FV[a\t.V[a\x01\xC7\x7F\xB6\x0F\xEE\x1F\xD8_\x86}\xD7\xC8\xD1h\x84\xA4\x9A (~\xBEL\x0F\xB4\x92\x94\xE9\x82Y\x88\xAA\x8EB\xB4\x81V[__a\x05\n\x85a\n\x10V[\x90Pa\x05\x1A\x85\x82`\x01\x87\x87a\n\xF2V[P\x90P[\x93\x92PPPV[_`@Q\x7F\xD5\x87e \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05`a\x0E\xE0V[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x05\xD4W_\x81\x81R`\x03` R`@\x80\x82 \x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x16\x90UQ3\x91\x83\x91\x7F\x87^\x80\xE0L\x07\x1A\x07\0\x01\x16\xDA\xF2\x91\xAE\x83\xB2\xE0\xB2\xF0\x16\xB56\x94\x82\xC5\xB8U\xDF\xD8F\x97\x91\x90\xA3[PV[a\x06\x14`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[`@Q\x7F\xD5\x87e \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x06\x83`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x06\x98\x84a\x06\x90\x86a\n\x10V[_\x86\x86a\n\xF2V[\x94\x93PPPPV[a\x06\xA9\x81a\x0F3V[a\x05\xD4\x81a\x0FjV[a\x06\xBAa\x0E\xE0V[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16a\x07\x07W`@Q\x7FY\x18\r\xC6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x05T`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x84\x16\x92\x16\x90\x7F\x99\xF8\xE0\xB3\x04_\x0B/\x05\x19-\xA7\x9E%\xA5VGYsZ\xDF\xEE\x8D\xD3\xA6B\xBA\x10\x93\xA7\xC96\x90_\x90\xA3`\x05\x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x92\x90\x92\x16\x91\x90\x91\x17\x90UV[a\x07\xD1`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x07\xDA\x82a\x0F\xE6V[\x92\x91PPV[_[\x81\x81\x10\x15a\x084Wa\x08\x0B\x83\x83\x83\x81\x81\x10a\x07\xFFWa\x07\xFFaVwV[\x90P` \x02\x015a\x0F3V[a\x08,\x83\x83\x83\x81\x81\x10a\x08 Wa\x08 aVwV[\x90P` \x02\x015a\x0FjV[`\x01\x01a\x07\xE2V[PPPV[`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919\x81V[__a\x08`\x83a\x11sV[\x90Pa\x08q\x83\x82`\x03`\xFC\x1Ba\x11~V[_a\x08|\x84\x83a\x12\x1DV[\x90Pa\x08\x8D\x84\x82`\x03`\xFC\x1Ba\x11~V[a\x06\x98\x84\x82a\x12\xBBV[_` \x81\x90R\x90\x81R`@\x90 \x80Ta\x08\xAF\x90aV\xA4V[\x80`\x1F\x01` \x80\x91\x04\x02` \x01`@Q\x90\x81\x01`@R\x80\x92\x91\x90\x81\x81R` \x01\x82\x80Ta\x08\xDB\x90aV\xA4V[\x80\x15a\t&W\x80`\x1F\x10a\x08\xFDWa\x01\0\x80\x83T\x04\x02\x83R\x91` \x01\x91a\t&V[\x82\x01\x91\x90_R` _ \x90[\x81T\x81R\x90`\x01\x01\x90` \x01\x80\x83\x11a\t\tW\x82\x90\x03`\x1F\x16\x82\x01\x91[PPPPP\x81V[a\t6a\x0E\xE0V[s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16a\t\x83W`@Q\x7FI\xE2|\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x04T`@Qs\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\x84\x16\x92\x16\x90\x7F\x8B\xE0\x07\x9CS\x16Y\x14\x13D\xCD\x1F\xD0\xA4\xF2\x84\x19I\x7F\x97\"\xA3\xDA\xAF\xE3\xB4\x18okdW\xE0\x90_\x90\xA3`\x04\x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x92\x90\x92\x16\x91\x90\x91\x17\x90UV[\x80Q` \x82\x01 _\x90\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x81\x01a\nhWP\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x92\x91PPV[_a\nr\x84a\x11sV[\x90Pa\n\x83\x84\x82`\x03`\xFC\x1Ba\x11~V[\x83Qa\n\x8E\x82a\x13\xB9V[\x14a\n\xACW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a\n\xB7\x85\x83a\x12\x1DV[\x90Pa\n\xC8\x85\x82`\x03`\xFC\x1Ba\x11~V[a\n\xE9i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16a\n\xE1\x83a\x13\xB9V[\x87\x91\x90a\x13\xFDV[\x95\x94PPPPPV[a\x0B/`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[a\x0Bl`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x86\x14a\x0C\xADWa\x0B\x9C\x84a\x0F\xE6V[\x90P_\x81`\x80\x01QQ\x11a\x0B\xF7W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x16`$\x82\x01R\x7Fparent cert unverified\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01[`@Q\x80\x91\x03\x90\xFD[a\x0C\0\x84a\x14cV[\x80Qa\x0CNW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x17`$\x82\x01R\x7Fparent cert is not a CA\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x84\x15\x80a\x0CaWP`@\x81\x01Q`\x07\x0B\x15\x15[a\x0C\xADW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7FmaxPathLen exceeded\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[_a\x0C\xB7\x87a\x0F\xE6V[\x90P\x80`\x80\x01QQ_\x14a\x0E\x14Wa\x0C\xD6a\x0C\xD1\x88a\x15\x8EV[a\x15\xF0V[` \x81\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16B\x11\x15a\r4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert expired\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x80Q\x15\x15\x86\x15\x15\x14a\r\x88W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x10`$\x82\x01R\x7Fcert is not a CA\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x87\x14a\x0E\x0BW_\x87\x81R`\x01` R`@\x90 T\x85\x14a\x0E\x0BW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x14`$\x82\x01R\x7Fparent cert mismatch\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x91Pa\n\xE9\x90PV[_a\x0E!\x89\x88\x85\x88a\x16NV[\x90\x92P\x90Pa\x0E0\x88\x83a\x17\xE4V[\x15a\x0E}W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0F`$\x82\x01R\x7Froot cert alias\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x0E\x86\x81a\x15\xF0V[a\x0E\x90\x88\x83a\x18\xA7V[_\x88\x81R`\x01` \x90\x81R`@\x80\x83 \x89\x90U`\x02\x90\x91R\x80\x82 \x83\x90UQ\x89\x91\x7FiNc(\x0E\xC3RLu\xDB\x17\x99L\xF14\x1B\x1D\xBC>\xFA\x9Fh\xAD?K\x8D\xA1\xF0\x08\x04\x82\x8E\x91\xA2P\x97\x96PPPPPPPV[`\x04Ts\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x163\x14a\x0F1W`@Q\x7F0\xCDtq\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[V[\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x81\x01a\x0FbWa\x05\xD4a\x0E\xE0V[a\x05\xD4a\x19\x13V[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x0F\x83WPV[_\x81\x81R`\x03` R`@\x80\x82 \x80T\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\x16`\x01\x17\x90UQ3\x91\x83\x91\x7F\xD5\x83\x93:\xEC\xA9[\xC1]\xEB\x9E\xC8\xCB\xFBh\xDD\xE3\x82\xB5\xF3\xE2\xD2mz3\x1E}~b\xD3s-\x91\x90\xA3PV[a\x10#`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[_\x82\x81R` \x81\x90R`@\x81 \x80Ta\x10;\x90aV\xA4V[\x80`\x1F\x01` \x80\x91\x04\x02` \x01`@Q\x90\x81\x01`@R\x80\x92\x91\x90\x81\x81R` \x01\x82\x80Ta\x10g\x90aV\xA4V[\x80\x15a\x10\xB2W\x80`\x1F\x10a\x10\x89Wa\x01\0\x80\x83T\x04\x02\x83R\x91` \x01\x91a\x10\xB2V[\x82\x01\x91\x90_R` _ \x90[\x81T\x81R\x90`\x01\x01\x90` \x01\x80\x83\x11a\x10\x95W\x82\x90\x03`\x1F\x16\x82\x01\x91[PPPPP\x90P\x80Q_\x03a\x10\xFDWPP`@\x80Q`\xA0\x81\x01\x82R_\x80\x82R` \x80\x83\x01\x82\x90R\x82\x84\x01\x82\x90R``\x83\x01\x82\x90R\x83Q\x90\x81\x01\x90\x93R\x82R`\x80\x81\x01\x91\x90\x91R\x91\x90PV[`\x01\x81\x01Q`\t\x82\x01Q`\x11\x83\x01Q`1\x80\x85\x01Q\x85Q\x90\x91_\x91a\x110\x91\x90a\x11(\x90\x82\x90aW\"V[\x88\x91\x90a\x19dV[`@\x80Q`\xA0\x81\x01\x82R`\xFF\x90\x97\x16\x15\x15\x87Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x95\x16` \x87\x01R`\x07\x93\x90\x93\x0B\x93\x85\x01\x93\x90\x93R``\x84\x01R`\x80\x83\x01RP\x93\x92PPPV[_a\x07\xDA\x82_a\x1A%V[\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81\x16\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a\x11\xBFWa\x11\xBFaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x14a\x084W`@Q\x7F\x90\xCB\x89\xB3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10a\x12<Wa\x12<aVwV[\x01` \x01Q\x7F \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x14a\x12\x9CW`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05\x1E\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1A%V[a\x1A%V[_\x80a\x12\xC7\x84\x84a\x12\x1DV[\x90P_a\x12\xD4\x85\x83a\x1DLV[\x90Pa\x13\x01\x85\x82\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a\x13\x0C\x86\x83a\x1DLV[\x90P_a\x13\x19\x87\x83a\x1DLV[\x90Pa\x13*\x87\x82`\x03`\xFC\x1Ba\x11~V[_a\x13M\x88i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x87\x90\x1C\x81\x16\x90`\xA0\x88\x90\x1C\x16a\x13\xFDV[\x90P_a\x13~`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x85\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16[\x8B\x91\x90a\x13\xFDV[`@\x80Q` \x81\x01\x83\x90R\x90\x81\x01\x84\x90R\x90\x91P``\x01`@Q` \x81\x83\x03\x03\x81R\x90`@R\x80Q\x90` \x01 \x96PPPPPPP\x92\x91PPV[_i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13\xF3\x91\x90aW5V[a\x07\xDA\x91\x90aW\"V[\x82Q_\x90a\x14\x0B\x83\x85aW5V[\x11\x15a\x14YW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x91\x01` \x01 \x90V[\x80\x15a\x15\\Wa\x14ua\x0C\xD1\x82a\x15\x8EV[_a\x14\x7F\x82a\x0F\xE6V[\x90P\x80`\x80\x01QQ_\x03a\x14\xBFW`@Q\x7F\xF0\x1B\xC39\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[` \x81\x01Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16B\x11\x15a\x15\x1DW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert expired\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x7F\xCE\xE2i\x03*:\x1F3\x08\xD1\n\xB7\x1D\x15\x82\xB3\xF3*\xC5(;3\xB6\x19\x8B\x8EQ+\xE2\x9E\x0E{\x82\x01a\x15HWPPV[P_\x90\x81R`\x01` R`@\x90 Ta\x14cV[`@Q\x7F\xF0\x1B\xC39\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x82\x14a\x15\xC9W_\x82\x81R`\x02` R`@\x90 Ta\x07\xDAV[\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x92\x91PPV[_\x81\x81R`\x03` R`@\x90 T`\xFF\x16\x15a\x05\xD4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0C`$\x82\x01R\x7Fcert revoked\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x16\x8B`@Q\x80`\xA0\x01`@R\x80_\x15\x15\x81R` \x01_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01_`\x07\x0B\x81R` \x01_\x81R` \x01``\x81RP\x90V[__a\x16\x96\x87a\x11sV[\x90P\x86Qa\x16\xA3\x82a\x13\xB9V[\x14a\x16\xC1W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a\x16\xCC\x88\x83a\x12\x1DV[\x90P_____a\x16\xDE\x8D\x87\x8Ea\x1DrV[\x94P\x94P\x94P\x94P\x94P\x82\x8B``\x01Q\x14a\x17;W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x19`$\x82\x01R\x7Fissuer / subject mismatch\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a\x17E\x8D\x87a\x12\xBBV[\x97P_\x8B`@\x01Q`\x07\x0B\x13\x80\x15a\x17sWP_\x84`\x07\x0B\x12\x80a\x17sWP\x8A`@\x01Q`\x07\x0B\x84`\x07\x0B\x12\x15[\x15a\x17\x8CW`\x01\x8B`@\x01Qa\x17\x89\x91\x90aWHV[\x93P[a\x17\x9C\x8D\x87\x8D`\x80\x01Q\x8Da\x1F\x8DV[`@Q\x80`\xA0\x01`@R\x80\x8D\x15\x15\x81R` \x01\x86g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81R` \x01\x85`\x07\x0B\x81R` \x01\x83\x81R` \x01\x82\x81RP\x98PPPPPPPP\x94P\x94\x92PPPV[_\x7F1\x1D\x96\xFC\xD5\xC5\xE0\xCC\xF7.\xF5H\xE2\xEA}L\x0C\xD5:\xD7\xC4\xCCI\xE6tq\xAE\xD4\x1Da\xF1\x85\x83\x14\x80\x15\x90a\x18\x13WP\x81Q[\x80\x15a\x18BWP``\x82\x01Q\x7F<>._\x1D\xD1M\xEE]\xB8\x83A\xBAqR\x1E\x93\x9A\xFD\xB7\x88\x1A\xA2L\x9F\x1E\x1C\0z/\xA8\xB6\x14[\x80\x15a\x18kWP`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919Q\x82`\x80\x01QQ\x14[\x80\x15a\x05\x1EWP`@Q\x80`\x80\x01`@R\x80``\x81R` \x01a]\x14``\x919\x80Q\x90` \x01 \x82`\x80\x01Q\x80Q\x90` \x01 \x14\x90P\x92\x91PPV[\x80Q` \x80\x83\x01Q`@\x80\x85\x01Q``\x86\x01Q`\x80\x87\x01Q\x92Qa\x18\xD0\x96\x95\x92\x93\x91\x92\x01aW\xA5V[`@\x80Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x81\x84\x03\x01\x81R\x91\x81R_\x84\x81R` \x81\x90R \x90a\x084\x90\x82aXVV[`\x05Ts\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x163\x14a\x0F1W`@Q\x7F*\xD3\xD4O\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82Q``\x90a\x19s\x83\x85aW5V[\x11\x15a\x19\xC1W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[\x81g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15a\x19\xDAWa\x19\xDAaS7V[`@Q\x90\x80\x82R\x80`\x1F\x01`\x1F\x19\x16` \x01\x82\x01`@R\x80\x15a\x1A\x04W` \x82\x01\x81\x806\x837\x01\x90P[P\x90P` \x80\x82\x01\x90\x85\x85\x01\x01a\x1A\x1C\x82\x82\x86a!\xACV[PP\x93\x92PPPV[\x81Q_\x90a\x1A4\x83`\x01aW5V[\x10a\x1ARW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x82\x81Q\x81\x10a\x1AdWa\x1AdaVwV[\x01` \x01Q\x7F\x1F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x90\x03a\x1A\xC5W`@Q\x7Fr\0Y\xAB\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x80\x84a\x1A\xD3\x85`\x01aW5V[\x81Q\x81\x10a\x1A\xE3Wa\x1A\xE3aVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a\x1BHW\x84a\x1B\x1C\x85`\x01aW5V[\x81Q\x81\x10a\x1B,Wa\x1B,aVwV[\x01` \x01Q`\xF8\x1C\x91Pa\x1BA\x84`\x02aW5V[\x90Pa\x1D\x0FV[_\x85a\x1BU\x86`\x01aW5V[\x81Q\x81\x10a\x1BeWa\x1BeaVwV[` \x91\x01\x01Q`\xF8\x1C`\x7F\x16\x90P\x80\x15\x80a\x1B\x83WP` \x81`\xFF\x16\x11[\x80a\x1B\xA6WP\x85Q`\xFF\x82\x16a\x1B\x9A\x87`\x02aW5V[a\x1B\xA4\x91\x90aW5V[\x11[\x15a\x1B\xC4W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x85a\x1B\xD0\x86`\x02aW5V[\x81Q\x81\x10a\x1B\xE0Wa\x1B\xE0aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a\x1C&W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80`\xFF\x16`\x01\x03a\x1C\\W\x85a\x1C=\x86`\x02aW5V[\x81Q\x81\x10a\x1CMWa\x1CMaVwV[\x01` \x01Q`\xF8\x1C\x92Pa\x1C\xD0V[\x80`\xFF\x16`\x02\x03a\x1C\x87Wa\x1C|a\x1Cu\x86`\x02aW5V[\x87\x90a\" V[a\xFF\xFF\x16\x92Pa\x1C\xD0V[a\x1C\x92\x81` aY3V[a\x1C\x9D\x90`\x08aYLV[`\xFF\x16a\x1C\xB8\x87a\x1C\xAF\x88`\x02aW5V[\x84`\xFF\x16a\"\x88V[\x90\x1C\x92Pg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x11\x15a\x1C\xD0W__\xFD[`\x80\x83\x10\x15a\x1C\xF2W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xFF\x81\x16a\x1D\x01\x86`\x02aW5V[a\x1D\x0B\x91\x90aW5V[\x91PP[\x84Qa\x1D\x1B\x83\x83aW5V[\x11\x15a\x1D:W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`P\x81\x90\x1B\x84\x17`\xA0\x83\x90\x1B\x17a\n\xE9V[_a\x05\x1E\x83a\x12\xB6i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[_\x80\x80\x80``a\x1D\x87\x88\x88`\x03`\xFC\x1Ba\x11~V[_\x80a\x1D\x93\x8A\x8Aa\x12\x1DV[\x90Pa\x1D\xC0\x8A\x82\x7F\xA0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a\x1D\xCB\x8B\x83a\x1DLV[\x90Pa\x1D\xF8\x8B\x82\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a\x1E\x02\x8B\x82a\x1DLV[\x92P_a\x1E\x0F\x8C\x84a\x12\x1DV[\x90Pa\x1E2i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x85\x90\x1C\x81\x16\x90`P\x86\x90\x1C\x16aW5V[a\x1ESi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a\x1EqW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x1E{\x8C\x82a\"\xC5V[`\x02\x14a\x1E\xB4W`@Q\x7F\x85\xF6\xC8\x8F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPa\x1E\xC6\x89\x82`0`\xF8\x1Ba\x11~V[\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~a\x1F\x15`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16[\x8C\x91\x90a\x13\xFDV[\x14a\x1FLW`@Q\x7F\xA5L\x83%\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x1Fx\x89\x82\x89a\x1Fsi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x8E\x90\x1C\x81\x16\x90`P\x8F\x90\x1C\x16aW5V[a#\x05V[\x93\x9D\x92\x9CP\x90\x9AP\x98P\x90\x96P\x94PPPPPV[_a\x1F\x98\x85\x85a\x1DLV[\x90Pa\x1F\xA9\x85\x82`\x03`\xFC\x1Ba\x11~V[\x7FS\xCE\x03\x7F\r\xFA\xA4>\xF1;\t_\x04\xE6\x8Ak^?\x15\x19\xA0\x1A2\x03\xA1\xE6D\x0B\xA9\x15\xB8~a\x1F\xEC\x86i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x85\x90\x1C\x81\x16\x90`\xA0\x86\x90\x1C\x16a\x13\xFDV[\x14a #W`@Q\x7F\xA5L\x83%\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a .\x86\x83a\x1DLV[\x90P\x85Qa ;\x82a\x13\xB9V[a Q\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16aW5V[\x14a oW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a \x8F\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x88\x16a \x8A\x89a\x13\xB9V[a%=V[\x90P_a \x9C\x88\x84a&dV[`@Q\x7F\xEE\x97M\x15\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\x90\x91Ps\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x90c\xEE\x97M\x15\x90a!\x17\x90\x85\x90\x85\x90\x8B\x90\x8B\x90`\x04\x01aYoV[` `@Q\x80\x83\x03\x81\x86Z\xFA\x15\x80\x15a!2W=__>=_\xFD[PPPP`@Q=`\x1F\x19`\x1F\x82\x01\x16\x82\x01\x80`@RP\x81\x01\x90a!V\x91\x90aY\xBBV[a!\xA2W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x0B`$\x82\x01R\x7Finvalid sig\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[PPPPPPPPV[` \x81\x10a!\xE4W\x81Q\x83Ra!\xC3` \x84aW5V[\x92Pa!\xD0` \x83aW5V[\x91Pa!\xDD` \x82aW\"V[\x90Pa!\xACV[\x80\x15a\x084W_`\x01a!\xF8\x83` aW\"V[a\"\x04\x90a\x01\0aZ\xB5V[a\"\x0E\x91\x90aW\"V[\x83Q\x85Q\x82\x16\x91\x19\x16\x17\x84RPPPPV[_a\",\x82`\x02aW5V[\x83Q\x10\x15a\"|W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x01` \x01Q`\xF0\x1C\x90V[_` \x82\x11\x15a\"\x96W__\xFD[\x83Qa\"\xA2\x83\x85aW5V[\x11\x15a\"\xACW__\xFD[P` \x91\x90\x92\x01\x81\x01Q\x91\x90\x03a\x01\0\n_\x19\x01\x19\x16\x90V[___a\"\xD4\x85\x85` a'\xF2V[\x90\x92P\x90Pa\"\xE4\x81` aW\"V[a\"\xEF\x90`\x08aZ\xC0V[a\"\xFA\x86\x84\x84a\"\x88V[\x90\x1C\x95\x94PPPPPV[_\x80\x80\x80``\x81a#\x16\x8A\x8Aa\x1DLV[\x90Pa#'\x8A\x82`\x03`\xFC\x1Ba\x11~V[a#Q`P\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1F\rV[\x93P_a#^\x8B\x83a\x1DLV[\x90Pa#o\x8B\x82`\x03`\xFC\x1Ba\x11~V[_a#z\x8C\x83a\x1DLV[\x90Pa#\x8B\x8C\x82`\x03`\xFC\x1Ba\x11~V[a#\xAD\x8Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x84\x90\x1C\x81\x16\x90`\xA0\x85\x90\x1C\x16a\x13\xFDV[\x94P_a#\xBA\x8D\x83a\x1DLV[\x90Pa#\xCB\x8D\x82`\x03`\xFC\x1Ba\x11~V[_a#\xD6\x8E\x83a\x1DLV[\x90P\x8Di\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a#\xF6Wa#\xF6aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x81\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a$PWa$M\x8E\x82a\x1DLV[\x90P[\x8Di\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a$nWa$naVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x82\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a$\xC8Wa$\xC5\x8E\x82a\x1DLV[\x90P[\x8Aa$\xEAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a%\x08W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a%\x12\x8E\x85a*VV[\x99Pa%\x1F\x8E\x82\x8Ea+=V[\x98Pa%+\x8E\x83a0\xE4V[\x95PPPPPP\x94P\x94P\x94P\x94P\x94V[`@\x80Qa\x01\0\x81\x01\x82Rg\xCB\xBB\x9D]\xC1\x05\x9E\xD8\x81Rgb\x9A)*6|\xD5\x07` \x82\x01Rg\x91Y\x01Z0p\xDD\x17\x91\x81\x01\x91\x90\x91Rg\x15/\xEC\xD8\xF7\x0EY9``\x82\x81\x01\x91\x90\x91Rgg3&g\xFF\xC0\x0B1`\x80\x83\x01Rg\x8E\xB4J\x87hX\x15\x11`\xA0\x83\x01Rg\xDB\x0C.\rd\xF9\x8F\xA7`\xC0\x83\x01RgG\xB5H\x1D\xBE\xFAO\xA4`\xE0\x83\x01R\x90a%\xC8\x85\x85\x85\x84a4@V[\x80Q` \x80\x83\x01Q`@\x80\x85\x01Q``\x86\x01Q`\x80\x87\x01Q`\xA0\x88\x01Q\x84Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\xC0\x99\x8A\x1B\x81\x16\x98\x82\x01\x98\x90\x98R\x95\x88\x1B\x87\x16`(\x87\x01R\x92\x87\x1B\x86\x16`0\x86\x01R\x90\x86\x1B\x85\x16`8\x85\x01R\x85\x1B\x84\x16\x91\x83\x01\x91\x90\x91R\x90\x92\x1B\x16`H\x82\x01R`P\x01`@Q` \x81\x83\x03\x03\x81R\x90`@R\x91PP\x93\x92PPPV[``_a&q\x84\x84a<\xE5V[\x90P_a&~\x85\x83a>\x8CV[\x90Pa&\x8F\x85\x82`\x03`\xFC\x1Ba\x11~V[_a&\x9A\x86\x83a\x12\x1DV[\x90P_a&\xA7\x87\x83a\x1DLV[\x90Pa&\xCAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[a&\xD3\x84a\x13\xB9V[a&\xE9\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x86\x16aW5V[\x14\x15\x80a'4WPa'\x12i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x85\x90\x1C\x81\x16\x90`P\x86\x90\x1C\x16aW5V[a'\x1B\x82a\x13\xB9V[a'1\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16aW5V[\x14\x15[\x15a'kW`@Q\x7F\x90\xCB\x89\xB3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x80a'w\x89\x85a>\xA7V[\x90\x92P\x90P_\x80a'\x88\x8B\x86a>\xA7V[`@\x80Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x80\x98\x89\x1B\x81\x16` \x83\x01R`0\x82\x01\x97\x90\x97R\x92\x87\x1B\x90\x95\x16`P\x83\x01R``\x80\x83\x01\x91\x90\x91R\x84Q\x80\x83\x03\x90\x91\x01\x81R\x94\x01\x90\x92RP\x90\x98\x97PPPPPPPPV[_\x80\x84i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16\x81Q\x81\x10a(\x12Wa(\x12aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a(\x92W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90P\x80_\x03a(\xC5W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x91P\x84\x82\x81Q\x81\x10a(\xEAWa(\xEAaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16_\x03a)\xBDW`\x01\x81\x11\x15a)\xB8W\x84a),\x83`\x01aW5V[\x81Q\x81\x10a)<Wa)<aVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x16\x14a)\x9CW`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x81a)\xA6\x81aZ\xD7V[\x92PP\x80\x80a)\xB4\x90aZ\xEFV[\x91PP[a*-V[\x84\x82\x81Q\x81\x10a)\xCFWa)\xCFaVwV[\x01` \x01Q\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x15a*-W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x81\x11\x15a*NW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x93P\x93\x91PPV[_\x80a*b\x84\x84a\x12\x1DV[\x90P_a*o\x85\x83a\x1DLV[\x90P_a*|\x86\x84a?JV[\x90Pa*\x88\x86\x83a?JV[\x93PB\x81\x11\x15a*\xDAW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x19`$\x82\x01R\x7Fcertificate not valid yet\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16B\x11\x15a+4W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x1D`$\x82\x01R\x7Fcertificate not valid anymore\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[PPP\x92\x91PPV[_\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a+\\Wa+\\aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\xA3\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a+\xDCW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a+\xFEi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[\x90Pa,\n\x85\x85a\x12\x1DV[\x93Pa,\x1B\x85\x85`\x03`\xFC\x1Ba\x11~V[\x80a,=i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x81\x16\x90`P\x88\x90\x1C\x16aW5V[\x14a,tW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_a,\x7F\x86\x86a\x12\x1DV[_\x19\x93P\x90P_\x80[_a,\xAAi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x86\x90\x1C\x81\x16\x90`P\x87\x90\x1C\x16aW5V[\x90P\x84\x81\x11\x15a,\xE6W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a,\xF5\x89\x85`\x03`\xFC\x1Ba\x11~V[_a-\0\x8A\x86a\x12\x1DV[\x90Pa--\x8A\x82\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[_a-P\x8Bi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x85\x90\x1C\x81\x16\x90`\xA0\x86\x90\x1C\x16a\x13\xFDV[\x90P_\x7FcQ\xD7*C\xCBB\xFB\x9A%1\xA2\x86\x08\xC2x\xC8\x96)\xF8\xF0%\xB5\xF5\xDCp_?\xE4^\x95\n\x82\x14\x80a-\xA0WP\x7FER\x9D\x87r\xB0~\xBDmPz\x16\x80\xDAy\x1FJ!\x92\x88+\xF8\x9DQ\x88\x01W\x9FzQg\xD2\x82\x14[\x90P_a-\xAD\x8D\x85a\x1DLV[\x90P\x8Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10a-\xCDWa-\xCDaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03a/1W`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x01\x14a.dW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x8D`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10a.\x87Wa.\x87aVwV[\x01` \x01Q`\xF8\x1C\x90P\x80\x15\x80\x15\x90a.\xA4WP\x80`\xFF\x16`\xFF\x14\x15[\x15a.\xDBW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x15\x80\x15a.\xECWP\x80`\xFF\x16`\xFF\x14[\x15a/#W`@Q\x7F\x8E dI\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a/-\x8E\x83a\x1DLV[\x91PP[\x84a/Si\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x84\x90\x1C\x81\x16\x90`P\x85\x90\x1C\x16aW5V[\x14a/\x8AW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x81\x15a0XWa/\x9A\x8D\x82aE\x06V[\x90P\x7F\x9C\xAE(\xD5\xBC4\xBD\x04e\xDA\xCE]y\xF7=\x877i\xD6\x07\x0F\xDAJ\n#\x8F\xA0\xC0\x1B\xA1j\xF6\x83\x01a0\x11W\x86\x15a/\xFBW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01\x96Pa0\n\x8D\x82\x8DaE\xA5V[\x99Pa0XV[\x85\x15a0IW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\x01\x95Pa0X\x8D\x82\x8DaJ!V[\x88\x85\x03a0iWPPPPPa0\x7FV[a0s\x8D\x89a\x1DLV[\x97PPPPPPa,\x88V[\x81\x15\x80a0\x8AWP\x80\x15[\x80a0\xA2WP\x85\x15\x80\x15a0\xA2WP\x84`\x07\x0B_\x19\x14\x15[\x15a0\xD9W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPP\x93\x92PPPV[``_a0\xF1\x84\x84a\x12\x1DV[\x90Pa1\x02\x84\x82`\x03`\xFC\x1Ba\x11~V[_a1\r\x85\x83a\x12\x1DV[\x90P_a1\x1A\x86\x83a\x1DLV[\x90P_a1'\x87\x85a\x1DLV[\x90P_a14\x88\x83a<\xE5V[\x90Pa1a\x88\x85\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a1\x8C\x88\x84\x7F\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x11~V[a1\x95\x85a\x13\xB9V[a1\xAB\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x87\x16aW5V[a1\xB4\x84a\x13\xB9V[a1\xCA\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x86\x16aW5V[\x14\x15\x80a2\x13WPa1\xDB\x87a\x13\xB9V[a1\xF1\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x89\x16aW5V[a1\xFA\x83a\x13\xB9V[a2\x10\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16aW5V[\x14\x15[\x15a2JW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x7F\xB6\x0F\xEE\x1F\xD8_\x86}\xD7\xC8\xD1h\x84\xA4\x9A (~\xBEL\x0F\xB4\x92\x94\xE9\x82Y\x88\xAA\x8EB\xB4a2\x95`P\x86\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x87\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13vV[\x14a2\xCCW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x7F\xBDt4K\xB5\x07\xDA\xEB\x9E\xD3\x15\xBCS_$\xA26\xCC\xABr\xC5\xCDiE\xFB\x0E\xFE\\\x03~ \x97a3\x17`P\x85\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\xA0\x86\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x13vV[\x14a3NW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x82\x90\x1C\x81\x16\x90`\xA0\x83\x90\x1C\x16`a\x81\x14\x15\x80a3\x80WP\x89Qa3~\x82\x84aW5V[\x11[\x80a3\xE4WP\x89\x82\x81Q\x81\x10a3\x98Wa3\x98aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14\x15[\x15a4\x1BW`@Q\x7F\xA8\x8F\xD4?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a42a4)\x83`\x01aW5V[\x8B\x90``a\x19dV[\x9A\x99PPPPPPPPPPV[`@\x80Qa\n\0\x81\x01\x82RgB\x8A/\x98\xD7(\xAE\"\x81Rgq7D\x91#\xEFe\xCD` \x82\x01Rg\xB5\xC0\xFB\xCF\xECM;/\x91\x81\x01\x91\x90\x91Rg\xE9\xB5\xDB\xA5\x81\x89\xDB\xBC``\x82\x01Rg9V\xC2[\xF3H\xB58`\x80\x82\x01RgY\xF1\x11\xF1\xB6\x05\xD0\x19`\xA0\x82\x01Rg\x92?\x82\xA4\xAF\x19O\x9B`\xC0\x82\x01Rg\xAB\x1C^\xD5\xDAm\x81\x18`\xE0\x82\x01Rg\xD8\x07\xAA\x98\xA3\x03\x02Ba\x01\0\x82\x01Rg\x12\x83[\x01Epo\xBEa\x01 \x82\x01Rg$1\x85\xBEN\xE4\xB2\x8Ca\x01@\x82\x01RgU\x0C}\xC3\xD5\xFF\xB4\xE2a\x01`\x82\x01Rgr\xBE]t\xF2{\x89oa\x01\x80\x82\x01Rg\x80\xDE\xB1\xFE;\x16\x96\xB1a\x01\xA0\x82\x01Rg\x9B\xDC\x06\xA7%\xC7\x125a\x01\xC0\x82\x01Rg\xC1\x9B\xF1t\xCFi&\x94a\x01\xE0\x82\x01Rg\xE4\x9Bi\xC1\x9E\xF1J\xD2a\x02\0\x82\x01Rg\xEF\xBEG\x868O%\xE3a\x02 \x82\x01Rg\x0F\xC1\x9D\xC6\x8B\x8C\xD5\xB5a\x02@\x82\x01Rg$\x0C\xA1\xCCw\xAC\x9Cea\x02`\x82\x01Rg-\xE9,oY+\x02ua\x02\x80\x82\x01RgJt\x84\xAAn\xA6\xE4\x83a\x02\xA0\x82\x01Rg\\\xB0\xA9\xDC\xBDA\xFB\xD4a\x02\xC0\x82\x01Rgv\xF9\x88\xDA\x83\x11S\xB5a\x02\xE0\x82\x01Rg\x98>QR\xEEf\xDF\xABa\x03\0\x82\x01Rg\xA81\xC6m-\xB42\x10a\x03 \x82\x01Rg\xB0\x03'\xC8\x98\xFB!?a\x03@\x82\x01Rg\xBFY\x7F\xC7\xBE\xEF\x0E\xE4a\x03`\x82\x01Rg\xC6\xE0\x0B\xF3=\xA8\x8F\xC2a\x03\x80\x82\x01Rg\xD5\xA7\x91G\x93\n\xA7%a\x03\xA0\x82\x01Rg\x06\xCAcQ\xE0\x03\x82oa\x03\xC0\x82\x01Rg\x14))g\n\x0Enpa\x03\xE0\x82\x01Rg'\xB7\n\x85F\xD2/\xFCa\x04\0\x82\x01Rg.\x1B!8\\&\xC9&a\x04 \x82\x01RgM,m\xFCZ\xC4*\xEDa\x04@\x82\x01RgS8\r\x13\x9D\x95\xB3\xDFa\x04`\x82\x01Rge\nsT\x8B\xAFc\xDEa\x04\x80\x82\x01Rgvj\n\xBB<w\xB2\xA8a\x04\xA0\x82\x01Rg\x81\xC2\xC9.G\xED\xAE\xE6a\x04\xC0\x82\x01Rg\x92r,\x85\x14\x825;a\x04\xE0\x82\x01Rg\xA2\xBF\xE8\xA1L\xF1\x03da\x05\0\x82\x01Rg\xA8\x1AfK\xBCB0\x01a\x05 \x82\x01Rg\xC2K\x8Bp\xD0\xF8\x97\x91a\x05@\x82\x01Rg\xC7lQ\xA3\x06T\xBE0a\x05`\x82\x01Rg\xD1\x92\xE8\x19\xD6\xEFR\x18a\x05\x80\x82\x01Rg\xD6\x99\x06$Ue\xA9\x10a\x05\xA0\x82\x01Rg\xF4\x0E5\x85Wq *a\x05\xC0\x82\x01Rg\x10j\xA0p2\xBB\xD1\xB8a\x05\xE0\x82\x01Rg\x19\xA4\xC1\x16\xB8\xD2\xD0\xC8a\x06\0\x82\x01Rg\x1E7l\x08QA\xABSa\x06 \x82\x01Rg'HwL\xDF\x8E\xEB\x99a\x06@\x82\x01Rg4\xB0\xBC\xB5\xE1\x9BH\xA8a\x06`\x82\x01Rg9\x1C\x0C\xB3\xC5\xC9Zca\x06\x80\x82\x01RgN\xD8\xAAJ\xE3A\x8A\xCBa\x06\xA0\x82\x01Rg[\x9C\xCAOwc\xE3sa\x06\xC0\x82\x01Rgh.o\xF3\xD6\xB2\xB8\xA3a\x06\xE0\x82\x01Rgt\x8F\x82\xEE]\xEF\xB2\xFCa\x07\0\x82\x01Rgx\xA5coC\x17/`a\x07 \x82\x01Rg\x84\xC8x\x14\xA1\xF0\xABra\x07@\x82\x01Rg\x8C\xC7\x02\x08\x1Ad9\xECa\x07`\x82\x01Rg\x90\xBE\xFF\xFA#c\x1E(a\x07\x80\x82\x01Rg\xA4Pl\xEB\xDE\x82\xBD\xE9a\x07\xA0\x82\x01Rg\xBE\xF9\xA3\xF7\xB2\xC6y\x15a\x07\xC0\x82\x01Rg\xC6qx\xF2\xE3rS+a\x07\xE0\x82\x01Rg\xCA'>\xCE\xEA&a\x9Ca\x08\0\x82\x01Rg\xD1\x86\xB8\xC7!\xC0\xC2\x07a\x08 \x82\x01Rg\xEA\xDA}\xD6\xCD\xE0\xEB\x1Ea\x08@\x82\x01Rg\xF5}O\x7F\xEEn\xD1xa\x08`\x82\x01Rg\x06\xF0g\xAAr\x17o\xBAa\x08\x80\x82\x01Rg\nc}\xC5\xA2\xC8\x98\xA6a\x08\xA0\x82\x01Rg\x11?\x98\x04\xBE\xF9\r\xAEa\x08\xC0\x82\x01Rg\x1Bq\x0B5\x13\x1CG\x1Ba\x08\xE0\x82\x01Rg(\xDBw\xF5#\x04}\x84a\t\0\x82\x01Rg2\xCA\xAB{@\xC7$\x93a\t \x82\x01Rg<\x9E\xBE\n\x15\xC9\xBE\xBCa\t@\x82\x01RgC\x1Dg\xC4\x9C\x10\rLa\t`\x82\x01RgL\xC5\xD4\xBE\xCB>B\xB6a\t\x80\x82\x01RgY\x7F)\x9C\xFCe~*a\t\xA0\x82\x01Rg_\xCBo\xAB:\xD6\xFA\xECa\t\xC0\x82\x01RglD\x19\x8CJGX\x17a\t\xE0\x82\x01R\x84Qa8\xFE\x84\x86aW5V[\x11\x15a9LW`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\r`$\x82\x01R\x7FOUT_OF_BOUNDS\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[_a9X\x86\x86\x86aJ\xB9V[\x90P`\x80\x81Qa9h\x91\x90a[1V[\x15a9\xB5W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\r`$\x82\x01R\x7FPADDING_ERROR\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[a9\xBDaR\xDAV[a9\xC5aR\xF9V[a9\xCDaS\x18V[_a9\xD9`\x80\x89a[DV[a9\xE4\x90`\x80aZ\xC0V[\x90P_[\x85Q\x82\x01\x81\x10\x15a<\xD8W\x81\x81\x10\x15a:\rWa:\x08\x8B\x84\x83\x8D\x01aK\xC3V[a:\x1AV[a:\x1A\x86\x84\x84\x84\x03aK\xC3V[_[`\x10\x81\x10\x15a:jW\x83\x81`\x10\x81\x10a:7Wa:7aVwV[` \x02\x01Q\x86\x82`P\x81\x10a:NWa:NaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a:\x1CV[P`\x10[`P\x81\x10\x15a; W\x85`\x10\x82\x03`P\x81\x10a:\x8CWa:\x8CaVwV[` \x02\x01Qa:\xB3\x87`\x0F\x84\x03`P\x81\x10a:\xA9Wa:\xA9aVwV[` \x02\x01QaL\x1BV[\x87`\x07\x84\x03`P\x81\x10a:\xC8Wa:\xC8aVwV[` \x02\x01Qa:\xEF\x89`\x02\x86\x03`P\x81\x10a:\xE5Wa:\xE5aVwV[` \x02\x01QaLIV[\x01\x01\x01\x86\x82`P\x81\x10a;\x04Wa;\x04aVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a:nV[P_[`\x08\x81\x10\x15a;qW\x88\x81`\x08\x81\x10a;>Wa;>aVwV[` \x02\x01Q\x85\x82`\x08\x81\x10a;UWa;UaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01a;#V[P_[`P\x81\x10\x15a<|W_\x86\x82`P\x81\x10a;\x90Wa;\x90aVwV[` \x02\x01Q\x89\x83`P\x81\x10a;\xA7Wa;\xA7aVwV[` \x02\x01Q`\x80\x88\x01Q`\xA0\x89\x01Q`\xC0\x8A\x01Q\x82\x19\x16\x91\x16\x18`\x80\x89\x01Qa;\xCF\x90aLoV[\x89`\x07` \x02\x01Q\x01\x01\x01\x01\x90P_a<\x07\x87\x82` \x02\x01Q\x88`\x01` \x02\x01Q\x89`\x02` \x02\x01Q\x80\x82\x16\x90\x83\x16\x91\x90\x92\x16\x18\x18\x90V[\x87Qa<\x12\x90aL\x91V[`\xC0\x89\x01\x80Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x81\x16`\xE0\x8C\x01R`\xA0\x8B\x01\x80Q\x82\x16\x90\x92R`\x80\x8B\x01\x80Q\x82\x16\x90\x92R``\x8B\x01\x80Q\x87\x01\x82\x16\x90\x92R`@\x8B\x01\x80Q\x82\x16\x90\x92R` \x8B\x01\x80Q\x82\x16\x90\x92R\x8AQ\x81\x16\x90\x91R\x91\x01\x90\x92\x01\x90\x91\x16\x86RP`\x01\x01a;tV[P_[`\x08\x81\x10\x15a<\xCFW\x84\x81`\x08\x81\x10a<\x9AWa<\x9AaVwV[` \x02\x01Q\x89\x82`\x08\x81\x10a<\xB1Wa<\xB1aVwV[` \x02\x01\x80Q\x91\x90\x91\x01g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90R`\x01\x01a<\x7FV[P`\x80\x01a9\xE8V[PPPPPPPPPPPV[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10a=\x04Wa=\x04aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x03\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a=\x84W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03a=\xB4W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10a=\xD6Wa=\xD6aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x15a>4W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[a\x05\x1Ei\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a>`\x90`\x01aW5V[a>{`\x01i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x88\x90\x1C\x16aW\"V[`\xA0\x1B`P\x91\x90\x91\x1B\x91\x90\x91\x17\x17\x90V[_a\x05\x1E\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16a\x1A%V[____a>\xB7\x86\x86`0a'\xF2V[\x91P\x91P` \x81\x11\x15a?\x18W_a>\xD0` \x83aW\"V[\x90Pa>\xDD\x81` aW\"V[a>\xE8\x90`\x08aZ\xC0V[a>\xF3\x88\x85\x84a\"\x88V[\x90\x1Ca?\n\x88a?\x03\x84\x87aW5V[` a\"\x88V[_\x1C\x94P\x94PPPPa?CV[_a?$\x82` aW\"V[a?/\x90`\x08aZ\xC0V[a?:\x88\x85\x85a\"\x88V[\x91\x95P\x1C\x92PPP[\x92P\x92\x90PV[_\x80\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10a?jWa?jaVwV[\x01` \x01Q`\xF8\x1C\x90Pi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x84\x90\x1C\x81\x16\x90`\xA0\x85\x90\x1C\x16`\x17\x83\x14\x15\x80a?\x9EWP\x80`\r\x14\x15[\x80\x15a?\xB9WP\x82`\xFF\x16`\x18\x14\x15\x80a?\xB9WP\x80`\x0F\x14\x15[\x15a?\xF0W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x85`\x01a?\xFD\x83\x85aW5V[a@\x07\x91\x90aW\"V[\x81Q\x81\x10a@\x17Wa@\x17aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7FZ\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a@\x97W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_[a@\xA4`\x01\x83aW\"V[\x81\x10\x15aA#W_\x87a@\xB7\x83\x86aW5V[\x81Q\x81\x10a@\xC7Wa@\xC7aVwV[\x01` \x01Q`\xF8\x1C\x90P`0\x81\x10\x80a@\xE3WP`9\x81`\xFF\x16\x11[\x15aA\x1AW`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P`\x01\x01a@\x99V[P_\x81`\r\x03aApW`\x05`0\x88\x85\x81Q\x81\x10aACWaACaVwV[\x01` \x01QaAU\x91\x90`\xF8\x1CaY3V[`\xFF\x16\x10aAeWa\x07laAiV[a\x07\xD0[\x90PaA\xFDV[`0\x87aA~\x85`\x01aW5V[\x81Q\x81\x10aA\x8EWaA\x8EaVwV[\x01` \x01QaA\xA0\x91\x90`\xF8\x1CaY3V[aA\xAB\x90`daYLV[`\xFF\x16`0\x88\x85\x81Q\x81\x10aA\xC2WaA\xC2aVwV[\x01` \x01QaA\xD4\x91\x90`\xF8\x1CaY3V[aA\xE3\x90`\xFF\x16a\x03\xE8a[WV[aA\xED\x91\x90a[tV[\x90PaA\xFA`\x02\x84aW5V[\x92P[`0\x87aB\x0B\x85`\x01aW5V[\x81Q\x81\x10aB\x1BWaB\x1BaVwV[` \x01\x01Q`\xF8\x1C`\xF8\x1B`\xF8\x1C`0\x89\x86\x81Q\x81\x10aB=WaB=aVwV[\x01` \x01QaBO\x91\x90`\xF8\x1CaY3V[aBZ\x90`\naYLV[aBd\x91\x90a[\x8EV[aBn\x91\x90aY3V[aB{\x90`\xFF\x16\x82a[tV[\x90P_`0\x88aB\x8C\x86`\x03aW5V[\x81Q\x81\x10aB\x9CWaB\x9CaVwV[\x01` \x01Q`\xF8\x1C`0\x8AaB\xB2\x88`\x02aW5V[\x81Q\x81\x10aB\xC2WaB\xC2aVwV[\x01` \x01QaB\xD4\x91\x90`\xF8\x1CaY3V[aB\xDF\x90`\naYLV[aB\xE9\x91\x90a[\x8EV[aB\xF3\x91\x90aY3V[\x90P_`0\x89aC\x04\x87`\x05aW5V[\x81Q\x81\x10aC\x14WaC\x14aVwV[\x01` \x01Q`\xF8\x1C`0\x8BaC*\x89`\x04aW5V[\x81Q\x81\x10aC:WaC:aVwV[\x01` \x01QaCL\x91\x90`\xF8\x1CaY3V[aCW\x90`\naYLV[aCa\x91\x90a[\x8EV[aCk\x91\x90aY3V[\x90P_`0\x8AaC|\x88`\x07aW5V[\x81Q\x81\x10aC\x8CWaC\x8CaVwV[\x01` \x01Q`\xF8\x1C`0\x8CaC\xA2\x8A`\x06aW5V[\x81Q\x81\x10aC\xB2WaC\xB2aVwV[\x01` \x01QaC\xC4\x91\x90`\xF8\x1CaY3V[aC\xCF\x90`\naYLV[aC\xD9\x91\x90a[\x8EV[aC\xE3\x91\x90aY3V[\x90P_`0\x8BaC\xF4\x89`\taW5V[\x81Q\x81\x10aD\x04WaD\x04aVwV[\x01` \x01Q`\xF8\x1C`0\x8DaD\x1A\x8B`\x08aW5V[\x81Q\x81\x10aD*WaD*aVwV[\x01` \x01QaD<\x91\x90`\xF8\x1CaY3V[aDG\x90`\naYLV[aDQ\x91\x90a[\x8EV[aD[\x91\x90aY3V[\x90P_`0\x8CaDl\x8A`\x0BaW5V[\x81Q\x81\x10aD|WaD|aVwV[\x01` \x01Q`\xF8\x1C`0\x8EaD\x92\x8C`\naW5V[\x81Q\x81\x10aD\xA2WaD\xA2aVwV[\x01` \x01QaD\xB4\x91\x90`\xF8\x1CaY3V[aD\xBF\x90`\naYLV[aD\xC9\x91\x90a[\x8EV[aD\xD3\x91\x90aY3V[\x90PaD\xF6\x86a\xFF\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16\x86`\xFF\x16aL\xB3V[\x9C\x9BPPPPPPPPPPPPV[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10aE%WaE%aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x04\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14a\x12\x9CW`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x83i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x16\x81Q\x81\x10aE\xC4WaE\xC4aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16`\x03`\xFC\x1B\x14aF(W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P_\x19_\x80aFNi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x81\x16\x90`P\x88\x90\x1C\x16aW5V[\x90Pi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x86\x90\x1C\x16\x81\x81\x10\x15aI\xDAW_aFt\x88\x88a\x12\x1DV[\x90PaF\x80\x81\x84aO%V[\x91P\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10aF\xA0WaF\xA0aVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03aH\x1FW`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16`\x01\x14aG7W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x88`P\x83\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10aGZWaGZaVwV[\x01` \x01Q`\xF8\x1C\x90P\x80\x15\x80\x15\x90aGwWP\x80`\xFF\x16`\xFF\x14\x15[\x15aG\xAEW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80`\xFF\x16`\xFF\x14\x94P\x83\x83\x03aH\x05W\x84\x15\x15\x87\x15\x15\x14aG\xFBW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPPa\x05\x1EV[aH\x0F\x89\x83a\x1DLV[\x91PaH\x1B\x82\x85aO%V[\x92PP[\x83\x15\x15\x86\x15\x15\x14aH\\W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x87i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x81Q\x81\x10aHzWaHzaVwV[\x01` \x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x02\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x03aIfW`\xA0\x81\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03aI\x10W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_aI\x1B\x89\x83a\"\xC5V[\x90Pg\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aI_W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x94PaI\x98V[`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x82\x82\x14aI\xD1W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPa\x05\x1EV[\x82\x15\x15\x85\x15\x15\x14aJ\x17W`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPP\x93\x92PPPV[_aJ,\x84\x84aO\x81V[\x90P\x81\x15aJvW\x80`\x04\x16`\x04\x14aJqW`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[aJ\xB3V[\x80`\x80\x16`\x80\x14aJ\xB3W`@Q\x7F\x05\xD3\xB4N\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[PPPPV[``_aJ\xC7\x83`\x08aZ\xC0V[`\xC0\x1B\x90P_aJ\xD8`\x80\x85a[1V[\x90P_`p\x82\x10\x15aJ\xF6WaJ\xEF\x82`waW\"V[\x90PaK\x04V[aK\x01\x82`\xF7aW\"V[\x90P[_\x81g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aK\x1EWaK\x1EaS7V[`@Q\x90\x80\x82R\x80`\x1F\x01`\x1F\x19\x16` \x01\x82\x01`@R\x80\x15aKHW` \x82\x01\x81\x806\x837\x01\x90P[P\x90P_aKl\x84aKZ\x89\x8BaW5V[aKd\x91\x90aW\"V[\x8A\x90\x86a\x19dV[`@Q\x90\x91PaK\xA6\x90\x82\x90\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x85\x90\x89\x90` \x01a[\xA7V[`@Q` \x81\x83\x03\x03\x81R\x90`@R\x95PPPPPP\x93\x92PPPV[_[`\x10\x81\x10\x15aJ\xB3WaK\xEDaK\xDC\x82`\x08aZ\xC0V[aK\xE6\x90\x84aW5V[\x85\x90aR6V[\x83\x82`\x10\x81\x10aK\xFFWaK\xFFaVwV[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x90\x92\x16` \x92\x90\x92\x02\x01R`\x01\x01aK\xC5V[_`\x07\x82g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1CaL6\x83`\x08aR\x9EV[aLA\x84`\x01aR\x9EV[\x18\x18\x92\x91PPV[_`\x06\x82g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1CaLd\x83`=aR\x9EV[aLA\x84`\x13aR\x9EV[_aL{\x82`)aR\x9EV[aL\x86\x83`\x12aR\x9EV[aLA\x84`\x0EaR\x9EV[_aL\x9D\x82`'aR\x9EV[aL\xA8\x83`\"aR\x9EV[aLA\x84`\x1CaR\x9EV[_a\x07\xB2\x87\x10\x15aL\xC2W__\xFD[\x85`\x01\x11\x15\x80\x15aL\xD4WP`\x0C\x86\x11\x15[aL\xDCW__\xFD[\x84`\x01\x11\x15\x80\x15aL\xEEWP`\x1F\x85\x11\x15[aL\xF6W__\xFD[\x85`\x02\x03aMUW`\x1C\x85\x11\x15\x80aMHWP\x84`\x1D\x14\x80\x15aMHWPaM\x1F`\x04\x88a[1V[\x15\x80\x15aMHWPaM2`d\x88a[1V[\x15\x15\x80aMHWPaMFa\x01\x90\x88a[1V[\x15[aMPW__\xFD[aM\x8CV[\x85`\x04\x14\x80aMdWP\x85`\x06\x14[\x80aMoWP\x85`\t\x14[\x80aMzWP\x85`\x0B\x14[\x15aM\x8CW`\x1E\x85\x11\x15aM\x8CW__\xFD[`\x17\x84\x11\x15aM\x99W__\xFD[`;\x83\x11\x15aM\xA6W__\xFD[`;\x82\x11\x15aM\xB3W__\xFD[\x86\x86\x86_b%=\x8C`\x04`d`\x0CaM\xCC`\x0E\x88a\\\x1AV[aM\xD6\x91\x90a\\9V[aM\xE2\x88a\x13$a\\\x81V[aM\xEC\x91\x90a\\\x81V[aM\xF6\x91\x90a\\9V[aN\x01\x90`\x03a\\\xA8V[aN\x0B\x91\x90a\\9V[`\x0C\x80aN\x19`\x0E\x88a\\\x1AV[aN#\x91\x90a\\9V[aN.\x90`\x0Ca\\\xA8V[aN9`\x02\x88a\\\x1AV[aNC\x91\x90a\\\x1AV[aNO\x90a\x01oa\\\xA8V[aNY\x91\x90a\\9V[`\x04`\x0CaNh`\x0E\x89a\\\x1AV[aNr\x91\x90a\\9V[aN~\x89a\x12\xC0a\\\x81V[aN\x88\x91\x90a\\\x81V[aN\x94\x90a\x05\xB5a\\\xA8V[aN\x9E\x91\x90a\\9V[aN\xAAa}K\x87a\\\x1AV[aN\xB4\x91\x90a\\\x81V[aN\xBE\x91\x90a\\\x81V[aN\xC8\x91\x90a\\\x1AV[aN\xD2\x91\x90a\\\x1AV[\x90P\x85\x87\x89aN\xE2\x84`\x18aZ\xC0V[aN\xEC\x91\x90aW5V[aN\xF7\x90`<aZ\xC0V[aO\x01\x91\x90aW5V[aO\x0C\x90`<aZ\xC0V[aO\x16\x91\x90aW5V[\x9B\x9APPPPPPPPPPPV[_aO/\x83a\x13\xB9V[aOE\x90i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x85\x16aW5V[\x90P\x81\x81\x11\x15a\x07\xDAW`@Q\x7FyJ\n\xC7\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x82i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x16\x81Q\x81\x10aO\xA0WaO\xA0aVwV[` \x91\x01\x01Q\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x7F\x03\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x14aP W`@Q\x7F\nJ\xE2\xB4\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[`\xA0\x82\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16_\x03aPPW`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x83`P\x84\x90\x1Ci\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x81Q\x81\x10aPsWaPsaVwV[\x01` \x01Q`\xF8\x1C\x90P`\x07\x81\x11\x15aP\xB8W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_aP\xD4`\x01i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x87\x90\x1C\x16aW\"V[\x90P` \x81\x11\x15aP\xF8W`@Qc*\xAE\xFA3`\xE2\x1B\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[\x80_\x03aQAW\x81\x15aQ7W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[_\x92PPPa\x07\xDAV[\x81\x15aQ\xC8W_aQU`\x01\x80\x85\x1BaW\"V[\x90P\x80\x86aQs\x84i\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x8A\x90\x1C\x16aW5V[\x81Q\x81\x10aQ\x83WaQ\x83aVwV[\x01` \x01Q`\xF8\x1C\x16`\xFF\x16\x15aQ\xC6W`@Q\x7F\x14&\x18\xF6\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R`\x04\x01`@Q\x80\x91\x03\x90\xFD[P[_\x80[\x82\x81\x10\x15aR,WaQ\xDE\x81`\x08aZ\xC0V[\x87\x82aQ\xFBi\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`P\x8B\x90\x1C\x16`\x01aW5V[aR\x05\x91\x90aW5V[\x81Q\x81\x10aR\x15WaR\x15aVwV[\x01` \x01Q`\xF8\x1C\x90\x1B\x91\x90\x91\x17\x90`\x01\x01aQ\xCBV[P\x95\x94PPPPPV[_aRB\x82`\x08aW5V[\x83Q\x10\x15aR\x92W`@QbF\x1B\xCD`\xE5\x1B\x81R` `\x04\x82\x01R`\x13`$\x82\x01R\x7Findex out of bounds\0\0\0\0\0\0\0\0\0\0\0\0\0`D\x82\x01R`d\x01a\x0B\xEEV[P\x01` \x01Q`\xC0\x1C\x90V[_g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x83\x81\x16\x90\x83\x16\x1CaR\xBA\x83`@a\\\xF3V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x84g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x16\x90\x1B\x17\x90P\x92\x91PPV[`@Q\x80a\n\0\x01`@R\x80`P\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[`@Q\x80a\x01\0\x01`@R\x80`\x08\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[`@Q\x80a\x02\0\x01`@R\x80`\x10\x90` \x82\x02\x806\x837P\x91\x92\x91PPV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`A`\x04R`$_\xFD[_\x82`\x1F\x83\x01\x12aSsW__\xFD[\x815g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aS\x8DWaS\x8DaS7V[`@Q\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`?\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F\x85\x01\x16\x01\x16\x81\x01\x81\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17\x15aS\xF9WaS\xF9aS7V[`@R\x81\x81R\x83\x82\x01` \x01\x85\x10\x15aT\x10W__\xFD[\x81` \x85\x01` \x83\x017_\x91\x81\x01` \x01\x91\x90\x91R\x93\x92PPPV[___``\x84\x86\x03\x12\x15aT>W__\xFD[\x835g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aTTW__\xFD[aT`\x86\x82\x87\x01aSdV[\x93PP` \x84\x015\x91P`@\x84\x015g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aT\x83W__\xFD[aT\x8F\x86\x82\x87\x01aSdV[\x91PP\x92P\x92P\x92V[__`@\x83\x85\x03\x12\x15aT\xAAW__\xFD[\x825g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aT\xC0W__\xFD[aT\xCC\x85\x82\x86\x01aSdV[\x95` \x94\x90\x94\x015\x94PPPPV[_` \x82\x84\x03\x12\x15aT\xEBW__\xFD[P5\x91\x90PV[_\x81Q\x80\x84R\x80` \x84\x01` \x86\x01^_` \x82\x86\x01\x01R` \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0`\x1F\x83\x01\x16\x85\x01\x01\x91PP\x92\x91PPV[` \x81R\x81Q\x15\x15` \x82\x01Rg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF` \x83\x01Q\x16`@\x82\x01R`@\x82\x01Q`\x07\x0B``\x82\x01R``\x82\x01Q`\x80\x82\x01R_`\x80\x83\x01Q`\xA0\x80\x84\x01Ra\x06\x98`\xC0\x84\x01\x82aT\xF2V[_` \x82\x84\x03\x12\x15aU\x9FW__\xFD[\x815s\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x16\x81\x14a\x05\x1EW__\xFD[__` \x83\x85\x03\x12\x15aU\xD3W__\xFD[\x825g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aU\xE9W__\xFD[\x83\x01`\x1F\x81\x01\x85\x13aU\xF9W__\xFD[\x805g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aV\x0FW__\xFD[\x85` \x82`\x05\x1B\x84\x01\x01\x11\x15aV#W__\xFD[` \x91\x90\x91\x01\x95\x90\x94P\x92PPPV[` \x81R_a\x05\x1E` \x83\x01\x84aT\xF2V[_` \x82\x84\x03\x12\x15aVUW__\xFD[\x815g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aVkW__\xFD[a\x06\x98\x84\x82\x85\x01aSdV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`2`\x04R`$_\xFD[`\x01\x81\x81\x1C\x90\x82\x16\x80aV\xB8W`\x7F\x82\x16\x91P[` \x82\x10\x81\x03aV\xEFW\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\"`\x04R`$_\xFD[P\x91\x90PV[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x11`\x04R`$_\xFD[\x81\x81\x03\x81\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[\x80\x82\x01\x80\x82\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\x07\x82\x81\x0B\x90\x82\x90\x0B\x03\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x80\0\0\0\0\0\0\0\x81\x12g\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x13\x17\x15a\x07\xDAWa\x07\xDAaV\xF5V[_\x81Q\x80` \x84\x01\x85^_\x93\x01\x92\x83RP\x90\x91\x90PV[\x85\x15\x15`\xF8\x1B\x81R\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x85`\xC0\x1B\x16`\x01\x82\x01R\x83`\xC0\x1B`\t\x82\x01R\x82`\x11\x82\x01R_aW\xF5`1\x83\x01\x84aW\x8EV[\x97\x96PPPPPPPV[`\x1F\x82\x11\x15a\x084W\x82\x82\x11\x15a\x084W\x80_R` _ `\x1F\x84\x01`\x05\x1C` \x85\x10\x15aX+WP_[\x90\x81\x01\x90`\x1F\x84\x01`\x05\x1C\x03_[\x81\x81\x10\x15aXNW_\x83\x82\x01U`\x01\x01aX9V[PPPPPPV[\x81Qg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11\x15aXpWaXpaS7V[aX\x84\x81aX~\x84TaV\xA4V[\x84aX\0V[` `\x1F\x82\x11`\x01\x81\x14aX\xB6W_\x83\x15aX\x9FWP\x84\x82\x01Q[_\x19`\x03\x85\x90\x1B\x1C\x19\x16`\x01\x84\x90\x1B\x17\x84UaY,V[_\x84\x81R` \x81 \x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xE0\x85\x16\x91[\x82\x81\x10\x15aY\x03W\x87\x85\x01Q\x82U` \x94\x85\x01\x94`\x01\x90\x92\x01\x91\x01aX\xE3V[P\x84\x82\x10\x15aY W\x86\x84\x01Q_\x19`\x03\x87\x90\x1B`\xF8\x16\x1C\x19\x16\x81U[PP`\x01\x83`\x01\x1B\x01\x84U[PPPPPV[`\xFF\x82\x81\x16\x82\x82\x16\x03\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\xFF\x81\x81\x16\x83\x82\x16\x02\x90\x81\x16\x90\x81\x81\x14aYhWaYhaV\xF5V[P\x92\x91PPV[`\x80\x81R_aY\x81`\x80\x83\x01\x87aT\xF2V[\x82\x81\x03` \x84\x01RaY\x93\x81\x87aT\xF2V[\x90P\x82\x81\x03`@\x84\x01RaY\xA7\x81\x86aT\xF2V[\x90P\x82\x81\x03``\x84\x01RaW\xF5\x81\x85aT\xF2V[_` \x82\x84\x03\x12\x15aY\xCBW__\xFD[\x81Q\x80\x15\x15\x81\x14a\x05\x1EW__\xFD[`\x01\x81[`\x01\x84\x11\x15a*NW\x80\x85\x04\x81\x11\x15aY\xF9WaY\xF9aV\xF5V[`\x01\x84\x16\x15aZ\x07W\x90\x81\x02\x90[`\x01\x93\x90\x93\x1C\x92\x80\x02aY\xDEV[_\x82aZ#WP`\x01a\x07\xDAV[\x81aZ/WP_a\x07\xDAV[\x81`\x01\x81\x14aZEW`\x02\x81\x14aZOWaZkV[`\x01\x91PPa\x07\xDAV[`\xFF\x84\x11\x15aZ`WaZ`aV\xF5V[PP`\x01\x82\x1Ba\x07\xDAV[P` \x83\x10a\x013\x83\x10\x16`N\x84\x10`\x0B\x84\x10\x16\x17\x15aZ\x8EWP\x81\x81\na\x07\xDAV[aZ\x9A_\x19\x84\x84aY\xDAV[\x80_\x19\x04\x82\x11\x15aZ\xADWaZ\xADaV\xF5V[\x02\x93\x92PPPV[_a\x05\x1E\x83\x83aZ\x15V[\x80\x82\x02\x81\x15\x82\x82\x04\x84\x14\x17a\x07\xDAWa\x07\xDAaV\xF5V[__\x19\x82\x03aZ\xE8WaZ\xE8aV\xF5V[P`\x01\x01\x90V[_\x81aZ\xFDWaZ\xFDaV\xF5V[P_\x19\x01\x90V[\x7FNH{q\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0_R`\x12`\x04R`$_\xFD[_\x82a[?Wa[?a[\x04V[P\x06\x90V[_\x82a[RWa[Ra[\x04V[P\x04\x90V[a\xFF\xFF\x81\x81\x16\x83\x82\x16\x02\x90\x81\x16\x90\x81\x81\x14aYhWaYhaV\xF5V[a\xFF\xFF\x81\x81\x16\x83\x82\x16\x01\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[`\xFF\x81\x81\x16\x83\x82\x16\x01\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V[_a[\xB2\x82\x87aW\x8EV[\x7F\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x86\x16\x81Ra[\xE4`\x01\x82\x01\x86aW\x8EV[\x7F\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x94\x90\x94\x16\x84RPP`\x08\x90\x91\x01\x94\x93PPPPV[\x81\x81\x03_\x83\x12\x80\x15\x83\x83\x13\x16\x83\x83\x12\x82\x16\x17\x15aYhWaYhaV\xF5V[_\x82a\\GWa\\Ga[\x04V[_\x19\x83\x14\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x83\x14\x16\x15a\\|Wa\\|aV\xF5V[P\x05\x90V[\x80\x82\x01\x82\x81\x12_\x83\x12\x80\x15\x82\x16\x82\x15\x82\x16\x17\x15a\\\xA0Wa\\\xA0aV\xF5V[PP\x92\x91PPV[\x80\x82\x02_\x82\x12\x7F\x80\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x84\x14\x16\x15a\\\xDFWa\\\xDFaV\xF5V[\x81\x81\x05\x83\x14\x82\x15\x17a\x07\xDAWa\x07\xDAaV\xF5V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x81\x16\x82\x82\x16\x03\x90\x81\x11\x15a\x07\xDAWa\x07\xDAaV\xF5V\xFE\xFC\x02T\xEB\xA6\x08\xC1\xF3hp\xE2\x9A\xDA\x90\xBEF82\x92sn\x89K\xFF\xF6r\xD9\x89DKPQ\xE54\xA4\xB1\xF6\xDB\xE3\xC0\xBCX\x1A2\xB7\xB1v\x07\x0E\xDE\x12\xD6\x9A?\xEA!\x1Bf\xE7R\xCF}\xD1\xDD\t_o\x13p\xF4\x17\x08C\xD9\xDC\x10\x01!\xE4\xCFc\x01(\tfD\x87\xC9yb\x840M\xC5?\xF4",
    );
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DeprecatedEntrypoint()` and selector `0xd5876520`.
    ```solidity
    error DeprecatedEntrypoint();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DeprecatedEntrypoint;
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
        impl ::core::convert::From<DeprecatedEntrypoint> for UnderlyingRustTuple<'_> {
            fn from(value: DeprecatedEntrypoint) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for DeprecatedEntrypoint {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DeprecatedEntrypoint {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DeprecatedEntrypoint()";
            const SELECTOR: [u8; 4] = [213u8, 135u8, 101u8, 32u8];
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
    /**Custom error with signature `IncompleteCertChain()` and selector `0xf01bc339`.
    ```solidity
    error IncompleteCertChain();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IncompleteCertChain;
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
        impl ::core::convert::From<IncompleteCertChain> for UnderlyingRustTuple<'_> {
            fn from(value: IncompleteCertChain) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for IncompleteCertChain {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for IncompleteCertChain {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "IncompleteCertChain()";
            const SELECTOR: [u8; 4] = [240u8, 27u8, 195u8, 57u8];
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
    /**Custom error with signature `InvalidAsn1Length()` and selector `0xaabbe8cc`.
    ```solidity
    error InvalidAsn1Length();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidAsn1Length;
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
        impl ::core::convert::From<InvalidAsn1Length> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidAsn1Length) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidAsn1Length {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidAsn1Length {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidAsn1Length()";
            const SELECTOR: [u8; 4] = [170u8, 187u8, 232u8, 204u8];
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
    /**Custom error with signature `InvalidAsn1Tag()` and selector `0x90cb89b3`.
    ```solidity
    error InvalidAsn1Tag();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidAsn1Tag;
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
        impl ::core::convert::From<InvalidAsn1Tag> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidAsn1Tag) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidAsn1Tag {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidAsn1Tag {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidAsn1Tag()";
            const SELECTOR: [u8; 4] = [144u8, 203u8, 137u8, 179u8];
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
    /**Custom error with signature `InvalidAsn1Type()` and selector `0x0a4ae2b4`.
    ```solidity
    error InvalidAsn1Type();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidAsn1Type;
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
        impl ::core::convert::From<InvalidAsn1Type> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidAsn1Type) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidAsn1Type {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidAsn1Type {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidAsn1Type()";
            const SELECTOR: [u8; 4] = [10u8, 74u8, 226u8, 180u8];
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
    /**Custom error with signature `InvalidAsn1Value()` and selector `0x142618f6`.
    ```solidity
    error InvalidAsn1Value();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidAsn1Value;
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
        impl ::core::convert::From<InvalidAsn1Value> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidAsn1Value) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidAsn1Value {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidAsn1Value {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidAsn1Value()";
            const SELECTOR: [u8; 4] = [20u8, 38u8, 24u8, 246u8];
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
    /**Custom error with signature `InvalidBasicConstraints()` and selector `0x794a0ac7`.
    ```solidity
    error InvalidBasicConstraints();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidBasicConstraints;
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
        impl ::core::convert::From<InvalidBasicConstraints> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidBasicConstraints) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidBasicConstraints {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidBasicConstraints {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidBasicConstraints()";
            const SELECTOR: [u8; 4] = [121u8, 74u8, 10u8, 199u8];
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
    /**Custom error with signature `InvalidCertAlgorithm()` and selector `0xa54c8325`.
    ```solidity
    error InvalidCertAlgorithm();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidCertAlgorithm;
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
        impl ::core::convert::From<InvalidCertAlgorithm> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidCertAlgorithm) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidCertAlgorithm {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidCertAlgorithm {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidCertAlgorithm()";
            const SELECTOR: [u8; 4] = [165u8, 76u8, 131u8, 37u8];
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
    /**Custom error with signature `InvalidCertVersion()` and selector `0x85f6c88f`.
    ```solidity
    error InvalidCertVersion();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidCertVersion;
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
        impl ::core::convert::From<InvalidCertVersion> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidCertVersion) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidCertVersion {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidCertVersion {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidCertVersion()";
            const SELECTOR: [u8; 4] = [133u8, 246u8, 200u8, 143u8];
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
    /**Custom error with signature `InvalidExtension()` and selector `0x05d3b44e`.
    ```solidity
    error InvalidExtension();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidExtension;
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
        impl ::core::convert::From<InvalidExtension> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidExtension) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidExtension {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidExtension {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidExtension()";
            const SELECTOR: [u8; 4] = [5u8, 211u8, 180u8, 78u8];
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
    /**Custom error with signature `InvalidOwner()` and selector `0x49e27cff`.
    ```solidity
    error InvalidOwner();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidOwner;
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
        impl ::core::convert::From<InvalidOwner> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidOwner) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidOwner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidOwner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidOwner()";
            const SELECTOR: [u8; 4] = [73u8, 226u8, 124u8, 255u8];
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
    /**Custom error with signature `InvalidRevoker()` and selector `0x59180dc6`.
    ```solidity
    error InvalidRevoker();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidRevoker;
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
        impl ::core::convert::From<InvalidRevoker> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidRevoker) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidRevoker {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidRevoker {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidRevoker()";
            const SELECTOR: [u8; 4] = [89u8, 24u8, 13u8, 198u8];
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
    /**Custom error with signature `InvalidSubjectPublicKey()` and selector `0xa88fd43f`.
    ```solidity
    error InvalidSubjectPublicKey();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidSubjectPublicKey;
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
        impl ::core::convert::From<InvalidSubjectPublicKey> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidSubjectPublicKey) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidSubjectPublicKey {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidSubjectPublicKey {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidSubjectPublicKey()";
            const SELECTOR: [u8; 4] = [168u8, 143u8, 212u8, 63u8];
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
    /**Custom error with signature `NotOwner()` and selector `0x30cd7471`.
    ```solidity
    error NotOwner();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct NotOwner;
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
        impl ::core::convert::From<NotOwner> for UnderlyingRustTuple<'_> {
            fn from(value: NotOwner) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for NotOwner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for NotOwner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "NotOwner()";
            const SELECTOR: [u8; 4] = [48u8, 205u8, 116u8, 113u8];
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
    /**Custom error with signature `NotRevoker()` and selector `0x2ad3d44f`.
    ```solidity
    error NotRevoker();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct NotRevoker;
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
        impl ::core::convert::From<NotRevoker> for UnderlyingRustTuple<'_> {
            fn from(value: NotRevoker) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for NotRevoker {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for NotRevoker {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "NotRevoker()";
            const SELECTOR: [u8; 4] = [42u8, 211u8, 212u8, 79u8];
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
    /**Custom error with signature `UnsupportedAsn1Tag()` and selector `0x720059ab`.
    ```solidity
    error UnsupportedAsn1Tag();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct UnsupportedAsn1Tag;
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
        impl ::core::convert::From<UnsupportedAsn1Tag> for UnderlyingRustTuple<'_> {
            fn from(value: UnsupportedAsn1Tag) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for UnsupportedAsn1Tag {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for UnsupportedAsn1Tag {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "UnsupportedAsn1Tag()";
            const SELECTOR: [u8; 4] = [114u8, 0u8, 89u8, 171u8];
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
    /**Custom error with signature `UnsupportedCriticalExtension()` and selector `0x8e206449`.
    ```solidity
    error UnsupportedCriticalExtension();
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct UnsupportedCriticalExtension;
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
        impl ::core::convert::From<UnsupportedCriticalExtension> for UnderlyingRustTuple<'_> {
            fn from(value: UnsupportedCriticalExtension) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for UnsupportedCriticalExtension {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for UnsupportedCriticalExtension {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "UnsupportedCriticalExtension()";
            const SELECTOR: [u8; 4] = [142u8, 32u8, 100u8, 73u8];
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
    /**Event with signature `CertRevoked(bytes32,address)` and selector `0xd583933aeca95bc15deb9ec8cbfb68dde382b5f3e2d26d7a331e7d7e62d3732d`.
    ```solidity
    event CertRevoked(bytes32 indexed certHash, address indexed account);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct CertRevoked {
        #[allow(missing_docs)]
        pub certHash: alloy::sol_types::private::FixedBytes<32>,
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
        impl alloy_sol_types::SolEvent for CertRevoked {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "CertRevoked(bytes32,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    213u8, 131u8, 147u8, 58u8, 236u8, 169u8, 91u8, 193u8, 93u8, 235u8, 158u8,
                    200u8, 203u8, 251u8, 104u8, 221u8, 227u8, 130u8, 181u8, 243u8, 226u8, 210u8,
                    109u8, 122u8, 51u8, 30u8, 125u8, 126u8, 98u8, 211u8, 115u8, 45u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    certHash: topics.1,
                    account: topics.2,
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
                    self.certHash.clone(),
                    self.account.clone(),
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
                > as alloy_sol_types::EventTopic>::encode_topic(&self.certHash);
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.account,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for CertRevoked {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&CertRevoked> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &CertRevoked) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `CertUnrevoked(bytes32,address)` and selector `0x875e80e04c071a07000116daf291ae83b2e0b2f016b5369482c5b855dfd84697`.
    ```solidity
    event CertUnrevoked(bytes32 indexed certHash, address indexed account);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct CertUnrevoked {
        #[allow(missing_docs)]
        pub certHash: alloy::sol_types::private::FixedBytes<32>,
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
        impl alloy_sol_types::SolEvent for CertUnrevoked {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "CertUnrevoked(bytes32,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    135u8, 94u8, 128u8, 224u8, 76u8, 7u8, 26u8, 7u8, 0u8, 1u8, 22u8, 218u8, 242u8,
                    145u8, 174u8, 131u8, 178u8, 224u8, 178u8, 240u8, 22u8, 181u8, 54u8, 148u8,
                    130u8, 197u8, 184u8, 85u8, 223u8, 216u8, 70u8, 151u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    certHash: topics.1,
                    account: topics.2,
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
                    self.certHash.clone(),
                    self.account.clone(),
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
                > as alloy_sol_types::EventTopic>::encode_topic(&self.certHash);
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.account,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for CertUnrevoked {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&CertUnrevoked> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &CertUnrevoked) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `CertVerified(bytes32)` and selector `0x694e63280ec3524c75db17994cf1341b1dbc3efa9f68ad3f4b8da1f00804828e`.
    ```solidity
    event CertVerified(bytes32 indexed certHash);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct CertVerified {
        #[allow(missing_docs)]
        pub certHash: alloy::sol_types::private::FixedBytes<32>,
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
        impl alloy_sol_types::SolEvent for CertVerified {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            const SIGNATURE: &'static str = "CertVerified(bytes32)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    105u8, 78u8, 99u8, 40u8, 14u8, 195u8, 82u8, 76u8, 117u8, 219u8, 23u8, 153u8,
                    76u8, 241u8, 52u8, 27u8, 29u8, 188u8, 62u8, 250u8, 159u8, 104u8, 173u8, 63u8,
                    75u8, 141u8, 161u8, 240u8, 8u8, 4u8, 130u8, 142u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self { certHash: topics.1 }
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
                (Self::SIGNATURE_HASH.into(), self.certHash.clone())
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
                > as alloy_sol_types::EventTopic>::encode_topic(&self.certHash);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for CertVerified {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&CertVerified> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &CertVerified) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `OwnershipTransferred(address,address)` and selector `0x8be0079c531659141344cd1fd0a4f28419497f9722a3daafe3b4186f6b6457e0`.
    ```solidity
    event OwnershipTransferred(address indexed previousOwner, address indexed newOwner);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct OwnershipTransferred {
        #[allow(missing_docs)]
        pub previousOwner: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub newOwner: alloy::sol_types::private::Address,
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
        impl alloy_sol_types::SolEvent for OwnershipTransferred {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "OwnershipTransferred(address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    139u8, 224u8, 7u8, 156u8, 83u8, 22u8, 89u8, 20u8, 19u8, 68u8, 205u8, 31u8,
                    208u8, 164u8, 242u8, 132u8, 25u8, 73u8, 127u8, 151u8, 34u8, 163u8, 218u8,
                    175u8, 227u8, 180u8, 24u8, 111u8, 107u8, 100u8, 87u8, 224u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    previousOwner: topics.1,
                    newOwner: topics.2,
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
                    self.previousOwner.clone(),
                    self.newOwner.clone(),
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
                    &self.previousOwner,
                );
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.newOwner,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for OwnershipTransferred {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&OwnershipTransferred> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &OwnershipTransferred) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `RevokerUpdated(address,address)` and selector `0x99f8e0b3045f0b2f05192da79e25a5564759735adfee8dd3a642ba1093a7c936`.
    ```solidity
    event RevokerUpdated(address indexed previousRevoker, address indexed newRevoker);
    ```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct RevokerUpdated {
        #[allow(missing_docs)]
        pub previousRevoker: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub newRevoker: alloy::sol_types::private::Address,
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
        impl alloy_sol_types::SolEvent for RevokerUpdated {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "RevokerUpdated(address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 =
                alloy_sol_types::private::B256::new([
                    153u8, 248u8, 224u8, 179u8, 4u8, 95u8, 11u8, 47u8, 5u8, 25u8, 45u8, 167u8,
                    158u8, 37u8, 165u8, 86u8, 71u8, 89u8, 115u8, 90u8, 223u8, 238u8, 141u8, 211u8,
                    166u8, 66u8, 186u8, 16u8, 147u8, 167u8, 201u8, 54u8,
                ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    previousRevoker: topics.1,
                    newRevoker: topics.2,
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
                    self.previousRevoker.clone(),
                    self.newRevoker.clone(),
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
                    &self.previousRevoker,
                );
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.newRevoker,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for RevokerUpdated {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&RevokerUpdated> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &RevokerUpdated) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    /**Constructor`.
    ```solidity
    constructor(address p384Verifier_, address initialOwner, address initialRevoker);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct constructorCall {
        #[allow(missing_docs)]
        pub p384Verifier_: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub initialOwner: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub initialRevoker: alloy::sol_types::private::Address,
    }
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                alloy::sol_types::private::Address,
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
                        value.p384Verifier_,
                        value.initialOwner,
                        value.initialRevoker,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for constructorCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        p384Verifier_: tuple.0,
                        initialOwner: tuple.1,
                        initialRevoker: tuple.2,
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolConstructor for constructorCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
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
                        &self.p384Verifier_,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.initialOwner,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.initialRevoker,
                    ),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `BASIC_CONSTRAINTS_OID()` and selector `0x4519a352`.
    ```solidity
    function BASIC_CONSTRAINTS_OID() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct BASIC_CONSTRAINTS_OIDCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`BASIC_CONSTRAINTS_OID()`](BASIC_CONSTRAINTS_OIDCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct BASIC_CONSTRAINTS_OIDReturn {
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
            impl ::core::convert::From<BASIC_CONSTRAINTS_OIDCall> for UnderlyingRustTuple<'_> {
                fn from(value: BASIC_CONSTRAINTS_OIDCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for BASIC_CONSTRAINTS_OIDCall {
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
            impl ::core::convert::From<BASIC_CONSTRAINTS_OIDReturn> for UnderlyingRustTuple<'_> {
                fn from(value: BASIC_CONSTRAINTS_OIDReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for BASIC_CONSTRAINTS_OIDReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for BASIC_CONSTRAINTS_OIDCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "BASIC_CONSTRAINTS_OID()";
            const SELECTOR: [u8; 4] = [69u8, 25u8, 163u8, 82u8];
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
                        let r: BASIC_CONSTRAINTS_OIDReturn = r.into();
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
                        let r: BASIC_CONSTRAINTS_OIDReturn = r.into();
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
    /**Function with signature `CERT_ALGO_OID()` and selector `0xaf9bdbc2`.
    ```solidity
    function CERT_ALGO_OID() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CERT_ALGO_OIDCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`CERT_ALGO_OID()`](CERT_ALGO_OIDCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CERT_ALGO_OIDReturn {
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
            impl ::core::convert::From<CERT_ALGO_OIDCall> for UnderlyingRustTuple<'_> {
                fn from(value: CERT_ALGO_OIDCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for CERT_ALGO_OIDCall {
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
            impl ::core::convert::From<CERT_ALGO_OIDReturn> for UnderlyingRustTuple<'_> {
                fn from(value: CERT_ALGO_OIDReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for CERT_ALGO_OIDReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for CERT_ALGO_OIDCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CERT_ALGO_OID()";
            const SELECTOR: [u8; 4] = [175u8, 155u8, 219u8, 194u8];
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
                        let r: CERT_ALGO_OIDReturn = r.into();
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
                        let r: CERT_ALGO_OIDReturn = r.into();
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
    /**Function with signature `EC_PUB_KEY_OID()` and selector `0xf69a82fe`.
    ```solidity
    function EC_PUB_KEY_OID() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct EC_PUB_KEY_OIDCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`EC_PUB_KEY_OID()`](EC_PUB_KEY_OIDCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct EC_PUB_KEY_OIDReturn {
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
            impl ::core::convert::From<EC_PUB_KEY_OIDCall> for UnderlyingRustTuple<'_> {
                fn from(value: EC_PUB_KEY_OIDCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for EC_PUB_KEY_OIDCall {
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
            impl ::core::convert::From<EC_PUB_KEY_OIDReturn> for UnderlyingRustTuple<'_> {
                fn from(value: EC_PUB_KEY_OIDReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for EC_PUB_KEY_OIDReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for EC_PUB_KEY_OIDCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "EC_PUB_KEY_OID()";
            const SELECTOR: [u8; 4] = [246u8, 154u8, 130u8, 254u8];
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
                        let r: EC_PUB_KEY_OIDReturn = r.into();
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
                        let r: EC_PUB_KEY_OIDReturn = r.into();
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
    /**Function with signature `KEY_USAGE_OID()` and selector `0xaeb255ea`.
    ```solidity
    function KEY_USAGE_OID() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct KEY_USAGE_OIDCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`KEY_USAGE_OID()`](KEY_USAGE_OIDCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct KEY_USAGE_OIDReturn {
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
            impl ::core::convert::From<KEY_USAGE_OIDCall> for UnderlyingRustTuple<'_> {
                fn from(value: KEY_USAGE_OIDCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for KEY_USAGE_OIDCall {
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
            impl ::core::convert::From<KEY_USAGE_OIDReturn> for UnderlyingRustTuple<'_> {
                fn from(value: KEY_USAGE_OIDReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for KEY_USAGE_OIDReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for KEY_USAGE_OIDCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "KEY_USAGE_OID()";
            const SELECTOR: [u8; 4] = [174u8, 178u8, 85u8, 234u8];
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
                        let r: KEY_USAGE_OIDReturn = r.into();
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
                        let r: KEY_USAGE_OIDReturn = r.into();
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
    /**Function with signature `ROOT_CA_CERT_HASH()` and selector `0x8fb57b62`.
    ```solidity
    function ROOT_CA_CERT_HASH() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_HASHCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ROOT_CA_CERT_HASH()`](ROOT_CA_CERT_HASHCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_HASHReturn {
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
            impl ::core::convert::From<ROOT_CA_CERT_HASHCall> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_HASHCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_HASHCall {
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
            impl ::core::convert::From<ROOT_CA_CERT_HASHReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_HASHReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_HASHReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ROOT_CA_CERT_HASHCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ROOT_CA_CERT_HASH()";
            const SELECTOR: [u8; 4] = [143u8, 181u8, 123u8, 98u8];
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
                        let r: ROOT_CA_CERT_HASHReturn = r.into();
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
                        let r: ROOT_CA_CERT_HASHReturn = r.into();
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
    /**Function with signature `ROOT_CA_CERT_MAX_PATH_LEN()` and selector `0x9ecc0050`.
    ```solidity
    function ROOT_CA_CERT_MAX_PATH_LEN() external view returns (int64);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_MAX_PATH_LENCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ROOT_CA_CERT_MAX_PATH_LEN()`](ROOT_CA_CERT_MAX_PATH_LENCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_MAX_PATH_LENReturn {
        #[allow(missing_docs)]
        pub _0: i64,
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
            impl ::core::convert::From<ROOT_CA_CERT_MAX_PATH_LENCall> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_MAX_PATH_LENCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_MAX_PATH_LENCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Int<64>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (i64,);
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
            impl ::core::convert::From<ROOT_CA_CERT_MAX_PATH_LENReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_MAX_PATH_LENReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_MAX_PATH_LENReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ROOT_CA_CERT_MAX_PATH_LENCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = i64;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Int<64>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ROOT_CA_CERT_MAX_PATH_LEN()";
            const SELECTOR: [u8; 4] = [158u8, 204u8, 0u8, 80u8];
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
                    <alloy::sol_types::sol_data::Int<64> as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: ROOT_CA_CERT_MAX_PATH_LENReturn = r.into();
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
                        let r: ROOT_CA_CERT_MAX_PATH_LENReturn = r.into();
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
    /**Function with signature `ROOT_CA_CERT_NOT_AFTER()` and selector `0x58e3139e`.
    ```solidity
    function ROOT_CA_CERT_NOT_AFTER() external view returns (uint64);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_NOT_AFTERCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ROOT_CA_CERT_NOT_AFTER()`](ROOT_CA_CERT_NOT_AFTERCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_NOT_AFTERReturn {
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
            impl ::core::convert::From<ROOT_CA_CERT_NOT_AFTERCall> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_NOT_AFTERCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_NOT_AFTERCall {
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
            impl ::core::convert::From<ROOT_CA_CERT_NOT_AFTERReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_NOT_AFTERReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_NOT_AFTERReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ROOT_CA_CERT_NOT_AFTERCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = u64;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<64>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ROOT_CA_CERT_NOT_AFTER()";
            const SELECTOR: [u8; 4] = [88u8, 227u8, 19u8, 158u8];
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
                        let r: ROOT_CA_CERT_NOT_AFTERReturn = r.into();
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
                        let r: ROOT_CA_CERT_NOT_AFTERReturn = r.into();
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
    /**Function with signature `ROOT_CA_CERT_PUB_KEY()` and selector `0xab68988d`.
    ```solidity
    function ROOT_CA_CERT_PUB_KEY() external view returns (bytes memory);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_PUB_KEYCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ROOT_CA_CERT_PUB_KEY()`](ROOT_CA_CERT_PUB_KEYCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_PUB_KEYReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Bytes,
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
            impl ::core::convert::From<ROOT_CA_CERT_PUB_KEYCall> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_PUB_KEYCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_PUB_KEYCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bytes,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Bytes,);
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
            impl ::core::convert::From<ROOT_CA_CERT_PUB_KEYReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_PUB_KEYReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_PUB_KEYReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ROOT_CA_CERT_PUB_KEYCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Bytes;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bytes,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ROOT_CA_CERT_PUB_KEY()";
            const SELECTOR: [u8; 4] = [171u8, 104u8, 152u8, 141u8];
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
                (<alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: ROOT_CA_CERT_PUB_KEYReturn = r.into();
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
                        let r: ROOT_CA_CERT_PUB_KEYReturn = r.into();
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
    /**Function with signature `ROOT_CA_CERT_SUBJECT_HASH()` and selector `0x441b31df`.
    ```solidity
    function ROOT_CA_CERT_SUBJECT_HASH() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_SUBJECT_HASHCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`ROOT_CA_CERT_SUBJECT_HASH()`](ROOT_CA_CERT_SUBJECT_HASHCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ROOT_CA_CERT_SUBJECT_HASHReturn {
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
            impl ::core::convert::From<ROOT_CA_CERT_SUBJECT_HASHCall> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_SUBJECT_HASHCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_SUBJECT_HASHCall {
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
            impl ::core::convert::From<ROOT_CA_CERT_SUBJECT_HASHReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ROOT_CA_CERT_SUBJECT_HASHReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ROOT_CA_CERT_SUBJECT_HASHReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ROOT_CA_CERT_SUBJECT_HASHCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ROOT_CA_CERT_SUBJECT_HASH()";
            const SELECTOR: [u8; 4] = [68u8, 27u8, 49u8, 223u8];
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
                        let r: ROOT_CA_CERT_SUBJECT_HASHReturn = r.into();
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
                        let r: ROOT_CA_CERT_SUBJECT_HASHReturn = r.into();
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
    /**Function with signature `SECP_384_R1_OID()` and selector `0x5ab70904`.
    ```solidity
    function SECP_384_R1_OID() external view returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct SECP_384_R1_OIDCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`SECP_384_R1_OID()`](SECP_384_R1_OIDCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct SECP_384_R1_OIDReturn {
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
            impl ::core::convert::From<SECP_384_R1_OIDCall> for UnderlyingRustTuple<'_> {
                fn from(value: SECP_384_R1_OIDCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for SECP_384_R1_OIDCall {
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
            impl ::core::convert::From<SECP_384_R1_OIDReturn> for UnderlyingRustTuple<'_> {
                fn from(value: SECP_384_R1_OIDReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for SECP_384_R1_OIDReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for SECP_384_R1_OIDCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "SECP_384_R1_OID()";
            const SELECTOR: [u8; 4] = [90u8, 183u8, 9u8, 4u8];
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
                        let r: SECP_384_R1_OIDReturn = r.into();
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
                        let r: SECP_384_R1_OIDReturn = r.into();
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
    /**Function with signature `computeCertId(bytes)` and selector `0xad1fd8bd`.
    ```solidity
    function computeCertId(bytes memory cert) external pure returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct computeCertIdCall {
        #[allow(missing_docs)]
        pub cert: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`computeCertId(bytes)`](computeCertIdCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct computeCertIdReturn {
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
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bytes,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Bytes,);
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
            impl ::core::convert::From<computeCertIdCall> for UnderlyingRustTuple<'_> {
                fn from(value: computeCertIdCall) -> Self {
                    (value.cert,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for computeCertIdCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { cert: tuple.0 }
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
            impl ::core::convert::From<computeCertIdReturn> for UnderlyingRustTuple<'_> {
                fn from(value: computeCertIdReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for computeCertIdReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for computeCertIdCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Bytes,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "computeCertId(bytes)";
            const SELECTOR: [u8; 4] = [173u8, 31u8, 216u8, 189u8];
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
                        &self.cert,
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
                        let r: computeCertIdReturn = r.into();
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
                        let r: computeCertIdReturn = r.into();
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
    /**Function with signature `isRevoked(bytes32)` and selector `0x4294857f`.
    ```solidity
    function isRevoked(bytes32 certId) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isRevokedCall {
        #[allow(missing_docs)]
        pub certId: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`isRevoked(bytes32)`](isRevokedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isRevokedReturn {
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
            impl ::core::convert::From<isRevokedCall> for UnderlyingRustTuple<'_> {
                fn from(value: isRevokedCall) -> Self {
                    (value.certId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isRevokedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { certId: tuple.0 }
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
            impl ::core::convert::From<isRevokedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: isRevokedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for isRevokedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for isRevokedCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "isRevoked(bytes32)";
            const SELECTOR: [u8; 4] = [66u8, 148u8, 133u8, 127u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.certId),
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
                        let r: isRevokedReturn = r.into();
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
                        let r: isRevokedReturn = r.into();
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
    /**Function with signature `loadVerified(bytes32)` and selector `0x9c3256ed`.
    ```solidity
    function loadVerified(bytes32 certHash) external view returns (ICertManager.VerifiedCert memory);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct loadVerifiedCall {
        #[allow(missing_docs)]
        pub certHash: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`loadVerified(bytes32)`](loadVerifiedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct loadVerifiedReturn {
        #[allow(missing_docs)]
        pub _0: <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<loadVerifiedCall> for UnderlyingRustTuple<'_> {
                fn from(value: loadVerifiedCall) -> Self {
                    (value.certHash,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for loadVerifiedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { certHash: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (ICertManager::VerifiedCert,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> =
                (<ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,);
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
            impl ::core::convert::From<loadVerifiedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: loadVerifiedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for loadVerifiedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for loadVerifiedCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (ICertManager::VerifiedCert,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "loadVerified(bytes32)";
            const SELECTOR: [u8; 4] = [156u8, 50u8, 86u8, 237u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.certHash),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<ICertManager::VerifiedCert as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: loadVerifiedReturn = r.into();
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
                        let r: loadVerifiedReturn = r.into();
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
    /**Function with signature `owner()` and selector `0x8da5cb5b`.
    ```solidity
    function owner() external view returns (address);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ownerCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`owner()`](ownerCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ownerReturn {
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
            impl ::core::convert::From<ownerCall> for UnderlyingRustTuple<'_> {
                fn from(value: ownerCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ownerCall {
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
            impl ::core::convert::From<ownerReturn> for UnderlyingRustTuple<'_> {
                fn from(value: ownerReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for ownerReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for ownerCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "owner()";
            const SELECTOR: [u8; 4] = [141u8, 165u8, 203u8, 91u8];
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
                        let r: ownerReturn = r.into();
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
                        let r: ownerReturn = r.into();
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
    /**Function with signature `p384Verifier()` and selector `0x4e33f7ca`.
    ```solidity
    function p384Verifier() external view returns (address);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct p384VerifierCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`p384Verifier()`](p384VerifierCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct p384VerifierReturn {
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
            impl ::core::convert::From<p384VerifierCall> for UnderlyingRustTuple<'_> {
                fn from(value: p384VerifierCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for p384VerifierCall {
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
            impl ::core::convert::From<p384VerifierReturn> for UnderlyingRustTuple<'_> {
                fn from(value: p384VerifierReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for p384VerifierReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for p384VerifierCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "p384Verifier()";
            const SELECTOR: [u8; 4] = [78u8, 51u8, 247u8, 202u8];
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
                        let r: p384VerifierReturn = r.into();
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
                        let r: p384VerifierReturn = r.into();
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
    /**Function with signature `revokeCert(bytes32)` and selector `0x8cb50c44`.
    ```solidity
    function revokeCert(bytes32 certId) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeCertCall {
        #[allow(missing_docs)]
        pub certId: alloy::sol_types::private::FixedBytes<32>,
    }
    ///Container type for the return parameters of the [`revokeCert(bytes32)`](revokeCertCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeCertReturn {}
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
            impl ::core::convert::From<revokeCertCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokeCertCall) -> Self {
                    (value.certId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeCertCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { certId: tuple.0 }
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
            impl ::core::convert::From<revokeCertReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokeCertReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeCertReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl revokeCertReturn {
            fn _tokenize(&self) -> <revokeCertCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokeCertCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = revokeCertReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revokeCert(bytes32)";
            const SELECTOR: [u8; 4] = [140u8, 181u8, 12u8, 68u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.certId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                revokeCertReturn::_tokenize(ret)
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
    /**Function with signature `revokeCerts(bytes32[])` and selector `0x9ce4db62`.
    ```solidity
    function revokeCerts(bytes32[] memory certIds) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeCertsCall {
        #[allow(missing_docs)]
        pub certIds: alloy::sol_types::private::Vec<alloy::sol_types::private::FixedBytes<32>>,
    }
    ///Container type for the return parameters of the [`revokeCerts(bytes32[])`](revokeCertsCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokeCertsReturn {}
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
                (alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::FixedBytes<32>>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> =
                (alloy::sol_types::private::Vec<alloy::sol_types::private::FixedBytes<32>>,);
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
            impl ::core::convert::From<revokeCertsCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokeCertsCall) -> Self {
                    (value.certIds,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeCertsCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { certIds: tuple.0 }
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
            impl ::core::convert::From<revokeCertsReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokeCertsReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokeCertsReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl revokeCertsReturn {
            fn _tokenize(&self) -> <revokeCertsCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokeCertsCall {
            type Parameters<'a> =
                (alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::FixedBytes<32>>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = revokeCertsReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revokeCerts(bytes32[])";
            const SELECTOR: [u8; 4] = [156u8, 228u8, 219u8, 98u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (<alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                > as alloy_sol_types::SolType>::tokenize(
                    &self.certIds
                ),)
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                revokeCertsReturn::_tokenize(ret)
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
    /**Function with signature `revoked(bytes32)` and selector `0x328a93e8`.
    ```solidity
    function revoked(bytes32) external view returns (bool);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokedCall(pub alloy::sol_types::private::FixedBytes<32>);
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`revoked(bytes32)`](revokedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokedReturn {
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
            impl ::core::convert::From<revokedCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokedCall) -> Self {
                    (value.0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self(tuple.0)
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
            impl ::core::convert::From<revokedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokedCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revoked(bytes32)";
            const SELECTOR: [u8; 4] = [50u8, 138u8, 147u8, 232u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.0),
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
                        let r: revokedReturn = r.into();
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
                        let r: revokedReturn = r.into();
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
    /**Function with signature `revoker()` and selector `0x35dec5d1`.
    ```solidity
    function revoker() external view returns (address);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokerCall;
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`revoker()`](revokerCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct revokerReturn {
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
            impl ::core::convert::From<revokerCall> for UnderlyingRustTuple<'_> {
                fn from(value: revokerCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokerCall {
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
            impl ::core::convert::From<revokerReturn> for UnderlyingRustTuple<'_> {
                fn from(value: revokerReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for revokerReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for revokerCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "revoker()";
            const SELECTOR: [u8; 4] = [53u8, 222u8, 197u8, 209u8];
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
                        let r: revokerReturn = r.into();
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
                        let r: revokerReturn = r.into();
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
    /**Function with signature `setRevoker(address)` and selector `0x9083dd9d`.
    ```solidity
    function setRevoker(address newRevoker) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct setRevokerCall {
        #[allow(missing_docs)]
        pub newRevoker: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`setRevoker(address)`](setRevokerCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct setRevokerReturn {}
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
            impl ::core::convert::From<setRevokerCall> for UnderlyingRustTuple<'_> {
                fn from(value: setRevokerCall) -> Self {
                    (value.newRevoker,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for setRevokerCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        newRevoker: tuple.0,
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
            impl ::core::convert::From<setRevokerReturn> for UnderlyingRustTuple<'_> {
                fn from(value: setRevokerReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for setRevokerReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl setRevokerReturn {
            fn _tokenize(&self) -> <setRevokerCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for setRevokerCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = setRevokerReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "setRevoker(address)";
            const SELECTOR: [u8; 4] = [144u8, 131u8, 221u8, 157u8];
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
                        &self.newRevoker,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                setRevokerReturn::_tokenize(ret)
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
    /**Function with signature `transferOwnership(address)` and selector `0xf2fde38b`.
    ```solidity
    function transferOwnership(address newOwner) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct transferOwnershipCall {
        #[allow(missing_docs)]
        pub newOwner: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`transferOwnership(address)`](transferOwnershipCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct transferOwnershipReturn {}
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
            impl ::core::convert::From<transferOwnershipCall> for UnderlyingRustTuple<'_> {
                fn from(value: transferOwnershipCall) -> Self {
                    (value.newOwner,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for transferOwnershipCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { newOwner: tuple.0 }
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
            impl ::core::convert::From<transferOwnershipReturn> for UnderlyingRustTuple<'_> {
                fn from(value: transferOwnershipReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for transferOwnershipReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl transferOwnershipReturn {
            fn _tokenize(
                &self,
            ) -> <transferOwnershipCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for transferOwnershipCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = transferOwnershipReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "transferOwnership(address)";
            const SELECTOR: [u8; 4] = [242u8, 253u8, 227u8, 139u8];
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
                        &self.newOwner,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                transferOwnershipReturn::_tokenize(ret)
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
    /**Function with signature `unrevokeCert(bytes32)` and selector `0x2075ae04`.
    ```solidity
    function unrevokeCert(bytes32 certId) external;
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct unrevokeCertCall {
        #[allow(missing_docs)]
        pub certId: alloy::sol_types::private::FixedBytes<32>,
    }
    ///Container type for the return parameters of the [`unrevokeCert(bytes32)`](unrevokeCertCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct unrevokeCertReturn {}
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
            impl ::core::convert::From<unrevokeCertCall> for UnderlyingRustTuple<'_> {
                fn from(value: unrevokeCertCall) -> Self {
                    (value.certId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for unrevokeCertCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { certId: tuple.0 }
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
            impl ::core::convert::From<unrevokeCertReturn> for UnderlyingRustTuple<'_> {
                fn from(value: unrevokeCertReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for unrevokeCertReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl unrevokeCertReturn {
            fn _tokenize(&self) -> <unrevokeCertCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for unrevokeCertCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = unrevokeCertReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "unrevokeCert(bytes32)";
            const SELECTOR: [u8; 4] = [32u8, 117u8, 174u8, 4u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.certId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                unrevokeCertReturn::_tokenize(ret)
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
    /**Function with signature `verified(bytes32)` and selector `0xc59e43e5`.
    ```solidity
    function verified(bytes32) external view returns (bytes memory);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifiedCall(pub alloy::sol_types::private::FixedBytes<32>);
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`verified(bytes32)`](verifiedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifiedReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Bytes,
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
            impl ::core::convert::From<verifiedCall> for UnderlyingRustTuple<'_> {
                fn from(value: verifiedCall) -> Self {
                    (value.0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifiedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self(tuple.0)
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bytes,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Bytes,);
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
            impl ::core::convert::From<verifiedReturn> for UnderlyingRustTuple<'_> {
                fn from(value: verifiedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifiedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for verifiedCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Bytes;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bytes,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "verified(bytes32)";
            const SELECTOR: [u8; 4] = [197u8, 158u8, 67u8, 229u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.0),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: verifiedReturn = r.into();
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
                        let r: verifiedReturn = r.into();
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
    /**Function with signature `verifyCACert(bytes,bytes32)` and selector `0x0890702c`.
    ```solidity
    function verifyCACert(bytes memory, bytes32) external pure returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyCACertCall {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub _1: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`verifyCACert(bytes,bytes32)`](verifyCACertCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyCACertReturn {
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
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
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
            impl ::core::convert::From<verifyCACertCall> for UnderlyingRustTuple<'_> {
                fn from(value: verifyCACertCall) -> Self {
                    (value._0, value._1)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyCACertCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        _0: tuple.0,
                        _1: tuple.1,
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
            impl ::core::convert::From<verifyCACertReturn> for UnderlyingRustTuple<'_> {
                fn from(value: verifyCACertReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyCACertReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for verifyCACertCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "verifyCACert(bytes,bytes32)";
            const SELECTOR: [u8; 4] = [8u8, 144u8, 112u8, 44u8];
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
                        &self._0,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self._1),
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
                        let r: verifyCACertReturn = r.into();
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
                        let r: verifyCACertReturn = r.into();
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
    /**Function with signature `verifyCACertWithHints(bytes,bytes32,bytes)` and selector `0x031cf067`.
    ```solidity
    function verifyCACertWithHints(bytes memory cert, bytes32 parentCertHash, bytes memory signatureHints) external returns (bytes32);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyCACertWithHintsCall {
        #[allow(missing_docs)]
        pub cert: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub parentCertHash: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub signatureHints: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`verifyCACertWithHints(bytes,bytes32,bytes)`](verifyCACertWithHintsCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyCACertWithHintsReturn {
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
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::FixedBytes<32>,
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
            impl ::core::convert::From<verifyCACertWithHintsCall> for UnderlyingRustTuple<'_> {
                fn from(value: verifyCACertWithHintsCall) -> Self {
                    (value.cert, value.parentCertHash, value.signatureHints)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyCACertWithHintsCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        cert: tuple.0,
                        parentCertHash: tuple.1,
                        signatureHints: tuple.2,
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
            impl ::core::convert::From<verifyCACertWithHintsReturn> for UnderlyingRustTuple<'_> {
                fn from(value: verifyCACertWithHintsReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyCACertWithHintsReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for verifyCACertWithHintsCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "verifyCACertWithHints(bytes,bytes32,bytes)";
            const SELECTOR: [u8; 4] = [3u8, 28u8, 240u8, 103u8];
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
                        &self.cert,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.parentCertHash),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.signatureHints,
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
                        let r: verifyCACertWithHintsReturn = r.into();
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
                        let r: verifyCACertWithHintsReturn = r.into();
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
    /**Function with signature `verifyClientCert(bytes,bytes32)` and selector `0x28c54637`.
    ```solidity
    function verifyClientCert(bytes memory, bytes32) external pure returns (ICertManager.VerifiedCert memory);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyClientCertCall {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub _1: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`verifyClientCert(bytes,bytes32)`](verifyClientCertCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyClientCertReturn {
        #[allow(missing_docs)]
        pub _0: <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,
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
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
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
            impl ::core::convert::From<verifyClientCertCall> for UnderlyingRustTuple<'_> {
                fn from(value: verifyClientCertCall) -> Self {
                    (value._0, value._1)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyClientCertCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        _0: tuple.0,
                        _1: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (ICertManager::VerifiedCert,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> =
                (<ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,);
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
            impl ::core::convert::From<verifyClientCertReturn> for UnderlyingRustTuple<'_> {
                fn from(value: verifyClientCertReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyClientCertReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for verifyClientCertCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (ICertManager::VerifiedCert,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "verifyClientCert(bytes,bytes32)";
            const SELECTOR: [u8; 4] = [40u8, 197u8, 70u8, 55u8];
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
                        &self._0,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self._1),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<ICertManager::VerifiedCert as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: verifyClientCertReturn = r.into();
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
                        let r: verifyClientCertReturn = r.into();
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
    /**Function with signature `verifyClientCertWithHints(bytes,bytes32,bytes)` and selector `0x77f2dd74`.
    ```solidity
    function verifyClientCertWithHints(bytes memory cert, bytes32 parentCertHash, bytes memory signatureHints) external returns (ICertManager.VerifiedCert memory);
    ```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyClientCertWithHintsCall {
        #[allow(missing_docs)]
        pub cert: alloy::sol_types::private::Bytes,
        #[allow(missing_docs)]
        pub parentCertHash: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub signatureHints: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`verifyClientCertWithHints(bytes,bytes32,bytes)`](verifyClientCertWithHintsCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct verifyClientCertWithHintsReturn {
        #[allow(missing_docs)]
        pub _0: <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,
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
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Bytes,
                alloy::sol_types::private::FixedBytes<32>,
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
            impl ::core::convert::From<verifyClientCertWithHintsCall> for UnderlyingRustTuple<'_> {
                fn from(value: verifyClientCertWithHintsCall) -> Self {
                    (value.cert, value.parentCertHash, value.signatureHints)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyClientCertWithHintsCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        cert: tuple.0,
                        parentCertHash: tuple.1,
                        signatureHints: tuple.2,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (ICertManager::VerifiedCert,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> =
                (<ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType,);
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
            impl ::core::convert::From<verifyClientCertWithHintsReturn> for UnderlyingRustTuple<'_> {
                fn from(value: verifyClientCertWithHintsReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for verifyClientCertWithHintsReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for verifyClientCertWithHintsCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Bytes,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<'a> as alloy_sol_types::SolType>::Token<'a>;
            type Return = <ICertManager::VerifiedCert as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (ICertManager::VerifiedCert,);
            type ReturnToken<'a> = <Self::ReturnTuple<'a> as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "verifyClientCertWithHints(bytes,bytes32,bytes)";
            const SELECTOR: [u8; 4] = [119u8, 242u8, 221u8, 116u8];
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
                        &self.cert,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.parentCertHash),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.signatureHints,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<ICertManager::VerifiedCert as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<'_> as alloy_sol_types::SolType>::abi_decode_sequence(data).map(
                    |r| {
                        let r: verifyClientCertWithHintsReturn = r.into();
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
                        let r: verifyClientCertWithHintsReturn = r.into();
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
    ///Container for all the [`CertManager`](self) function calls.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum CertManagerCalls {
        #[allow(missing_docs)]
        BASIC_CONSTRAINTS_OID(BASIC_CONSTRAINTS_OIDCall),
        #[allow(missing_docs)]
        CERT_ALGO_OID(CERT_ALGO_OIDCall),
        #[allow(missing_docs)]
        EC_PUB_KEY_OID(EC_PUB_KEY_OIDCall),
        #[allow(missing_docs)]
        KEY_USAGE_OID(KEY_USAGE_OIDCall),
        #[allow(missing_docs)]
        ROOT_CA_CERT_HASH(ROOT_CA_CERT_HASHCall),
        #[allow(missing_docs)]
        ROOT_CA_CERT_MAX_PATH_LEN(ROOT_CA_CERT_MAX_PATH_LENCall),
        #[allow(missing_docs)]
        ROOT_CA_CERT_NOT_AFTER(ROOT_CA_CERT_NOT_AFTERCall),
        #[allow(missing_docs)]
        ROOT_CA_CERT_PUB_KEY(ROOT_CA_CERT_PUB_KEYCall),
        #[allow(missing_docs)]
        ROOT_CA_CERT_SUBJECT_HASH(ROOT_CA_CERT_SUBJECT_HASHCall),
        #[allow(missing_docs)]
        SECP_384_R1_OID(SECP_384_R1_OIDCall),
        #[allow(missing_docs)]
        computeCertId(computeCertIdCall),
        #[allow(missing_docs)]
        isRevoked(isRevokedCall),
        #[allow(missing_docs)]
        loadVerified(loadVerifiedCall),
        #[allow(missing_docs)]
        owner(ownerCall),
        #[allow(missing_docs)]
        p384Verifier(p384VerifierCall),
        #[allow(missing_docs)]
        revokeCert(revokeCertCall),
        #[allow(missing_docs)]
        revokeCerts(revokeCertsCall),
        #[allow(missing_docs)]
        revoked(revokedCall),
        #[allow(missing_docs)]
        revoker(revokerCall),
        #[allow(missing_docs)]
        setRevoker(setRevokerCall),
        #[allow(missing_docs)]
        transferOwnership(transferOwnershipCall),
        #[allow(missing_docs)]
        unrevokeCert(unrevokeCertCall),
        #[allow(missing_docs)]
        verified(verifiedCall),
        #[allow(missing_docs)]
        verifyCACert(verifyCACertCall),
        #[allow(missing_docs)]
        verifyCACertWithHints(verifyCACertWithHintsCall),
        #[allow(missing_docs)]
        verifyClientCert(verifyClientCertCall),
        #[allow(missing_docs)]
        verifyClientCertWithHints(verifyClientCertWithHintsCall),
    }
    impl CertManagerCalls {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [3u8, 28u8, 240u8, 103u8],
            [8u8, 144u8, 112u8, 44u8],
            [32u8, 117u8, 174u8, 4u8],
            [40u8, 197u8, 70u8, 55u8],
            [50u8, 138u8, 147u8, 232u8],
            [53u8, 222u8, 197u8, 209u8],
            [66u8, 148u8, 133u8, 127u8],
            [68u8, 27u8, 49u8, 223u8],
            [69u8, 25u8, 163u8, 82u8],
            [78u8, 51u8, 247u8, 202u8],
            [88u8, 227u8, 19u8, 158u8],
            [90u8, 183u8, 9u8, 4u8],
            [119u8, 242u8, 221u8, 116u8],
            [140u8, 181u8, 12u8, 68u8],
            [141u8, 165u8, 203u8, 91u8],
            [143u8, 181u8, 123u8, 98u8],
            [144u8, 131u8, 221u8, 157u8],
            [156u8, 50u8, 86u8, 237u8],
            [156u8, 228u8, 219u8, 98u8],
            [158u8, 204u8, 0u8, 80u8],
            [171u8, 104u8, 152u8, 141u8],
            [173u8, 31u8, 216u8, 189u8],
            [174u8, 178u8, 85u8, 234u8],
            [175u8, 155u8, 219u8, 194u8],
            [197u8, 158u8, 67u8, 229u8],
            [242u8, 253u8, 227u8, 139u8],
            [246u8, 154u8, 130u8, 254u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(verifyCACertWithHints),
            ::core::stringify!(verifyCACert),
            ::core::stringify!(unrevokeCert),
            ::core::stringify!(verifyClientCert),
            ::core::stringify!(revoked),
            ::core::stringify!(revoker),
            ::core::stringify!(isRevoked),
            ::core::stringify!(ROOT_CA_CERT_SUBJECT_HASH),
            ::core::stringify!(BASIC_CONSTRAINTS_OID),
            ::core::stringify!(p384Verifier),
            ::core::stringify!(ROOT_CA_CERT_NOT_AFTER),
            ::core::stringify!(SECP_384_R1_OID),
            ::core::stringify!(verifyClientCertWithHints),
            ::core::stringify!(revokeCert),
            ::core::stringify!(owner),
            ::core::stringify!(ROOT_CA_CERT_HASH),
            ::core::stringify!(setRevoker),
            ::core::stringify!(loadVerified),
            ::core::stringify!(revokeCerts),
            ::core::stringify!(ROOT_CA_CERT_MAX_PATH_LEN),
            ::core::stringify!(ROOT_CA_CERT_PUB_KEY),
            ::core::stringify!(computeCertId),
            ::core::stringify!(KEY_USAGE_OID),
            ::core::stringify!(CERT_ALGO_OID),
            ::core::stringify!(verified),
            ::core::stringify!(transferOwnership),
            ::core::stringify!(EC_PUB_KEY_OID),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <verifyCACertWithHintsCall as alloy_sol_types::SolCall>::SIGNATURE,
            <verifyCACertCall as alloy_sol_types::SolCall>::SIGNATURE,
            <unrevokeCertCall as alloy_sol_types::SolCall>::SIGNATURE,
            <verifyClientCertCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <isRevokedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ROOT_CA_CERT_SUBJECT_HASHCall as alloy_sol_types::SolCall>::SIGNATURE,
            <BASIC_CONSTRAINTS_OIDCall as alloy_sol_types::SolCall>::SIGNATURE,
            <p384VerifierCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ROOT_CA_CERT_NOT_AFTERCall as alloy_sol_types::SolCall>::SIGNATURE,
            <SECP_384_R1_OIDCall as alloy_sol_types::SolCall>::SIGNATURE,
            <verifyClientCertWithHintsCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokeCertCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ownerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ROOT_CA_CERT_HASHCall as alloy_sol_types::SolCall>::SIGNATURE,
            <setRevokerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <loadVerifiedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <revokeCertsCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ROOT_CA_CERT_MAX_PATH_LENCall as alloy_sol_types::SolCall>::SIGNATURE,
            <ROOT_CA_CERT_PUB_KEYCall as alloy_sol_types::SolCall>::SIGNATURE,
            <computeCertIdCall as alloy_sol_types::SolCall>::SIGNATURE,
            <KEY_USAGE_OIDCall as alloy_sol_types::SolCall>::SIGNATURE,
            <CERT_ALGO_OIDCall as alloy_sol_types::SolCall>::SIGNATURE,
            <verifiedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <transferOwnershipCall as alloy_sol_types::SolCall>::SIGNATURE,
            <EC_PUB_KEY_OIDCall as alloy_sol_types::SolCall>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for CertManagerCalls {
        const NAME: &'static str = "CertManagerCalls";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 27usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::BASIC_CONSTRAINTS_OID(_) => {
                    <BASIC_CONSTRAINTS_OIDCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::CERT_ALGO_OID(_) => <CERT_ALGO_OIDCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::EC_PUB_KEY_OID(_) => {
                    <EC_PUB_KEY_OIDCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::KEY_USAGE_OID(_) => <KEY_USAGE_OIDCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::ROOT_CA_CERT_HASH(_) => {
                    <ROOT_CA_CERT_HASHCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::ROOT_CA_CERT_MAX_PATH_LEN(_) => {
                    <ROOT_CA_CERT_MAX_PATH_LENCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::ROOT_CA_CERT_NOT_AFTER(_) => {
                    <ROOT_CA_CERT_NOT_AFTERCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::ROOT_CA_CERT_PUB_KEY(_) => {
                    <ROOT_CA_CERT_PUB_KEYCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::ROOT_CA_CERT_SUBJECT_HASH(_) => {
                    <ROOT_CA_CERT_SUBJECT_HASHCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::SECP_384_R1_OID(_) => {
                    <SECP_384_R1_OIDCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::computeCertId(_) => <computeCertIdCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::isRevoked(_) => <isRevokedCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::loadVerified(_) => <loadVerifiedCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::owner(_) => <ownerCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::p384Verifier(_) => <p384VerifierCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revokeCert(_) => <revokeCertCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revokeCerts(_) => <revokeCertsCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revoked(_) => <revokedCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::revoker(_) => <revokerCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::setRevoker(_) => <setRevokerCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::transferOwnership(_) => {
                    <transferOwnershipCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::unrevokeCert(_) => <unrevokeCertCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::verified(_) => <verifiedCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::verifyCACert(_) => <verifyCACertCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::verifyCACertWithHints(_) => {
                    <verifyCACertWithHintsCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::verifyClientCert(_) => {
                    <verifyClientCertCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::verifyClientCertWithHints(_) => {
                    <verifyClientCertWithHintsCall as alloy_sol_types::SolCall>::SELECTOR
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
            ) -> alloy_sol_types::Result<CertManagerCalls>] = &[
                {
                    fn verifyCACertWithHints(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <verifyCACertWithHintsCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::verifyCACertWithHints)
                    }
                    verifyCACertWithHints
                },
                {
                    fn verifyCACert(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <verifyCACertCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::verifyCACert)
                    }
                    verifyCACert
                },
                {
                    fn unrevokeCert(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <unrevokeCertCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::unrevokeCert)
                    }
                    unrevokeCert
                },
                {
                    fn verifyClientCert(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <verifyClientCertCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::verifyClientCert)
                    }
                    verifyClientCert
                },
                {
                    fn revoked(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <revokedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::revoked)
                    }
                    revoked
                },
                {
                    fn revoker(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <revokerCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::revoker)
                    }
                    revoker
                },
                {
                    fn isRevoked(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <isRevokedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::isRevoked)
                    }
                    isRevoked
                },
                {
                    fn ROOT_CA_CERT_SUBJECT_HASH(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ROOT_CA_CERT_SUBJECT_HASHCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::ROOT_CA_CERT_SUBJECT_HASH)
                    }
                    ROOT_CA_CERT_SUBJECT_HASH
                },
                {
                    fn BASIC_CONSTRAINTS_OID(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <BASIC_CONSTRAINTS_OIDCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::BASIC_CONSTRAINTS_OID)
                    }
                    BASIC_CONSTRAINTS_OID
                },
                {
                    fn p384Verifier(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <p384VerifierCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::p384Verifier)
                    }
                    p384Verifier
                },
                {
                    fn ROOT_CA_CERT_NOT_AFTER(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ROOT_CA_CERT_NOT_AFTERCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::ROOT_CA_CERT_NOT_AFTER)
                    }
                    ROOT_CA_CERT_NOT_AFTER
                },
                {
                    fn SECP_384_R1_OID(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <SECP_384_R1_OIDCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::SECP_384_R1_OID)
                    }
                    SECP_384_R1_OID
                },
                {
                    fn verifyClientCertWithHints(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <verifyClientCertWithHintsCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::verifyClientCertWithHints)
                    }
                    verifyClientCertWithHints
                },
                {
                    fn revokeCert(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <revokeCertCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::revokeCert)
                    }
                    revokeCert
                },
                {
                    fn owner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ownerCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::owner)
                    }
                    owner
                },
                {
                    fn ROOT_CA_CERT_HASH(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ROOT_CA_CERT_HASHCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::ROOT_CA_CERT_HASH)
                    }
                    ROOT_CA_CERT_HASH
                },
                {
                    fn setRevoker(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <setRevokerCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::setRevoker)
                    }
                    setRevoker
                },
                {
                    fn loadVerified(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <loadVerifiedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::loadVerified)
                    }
                    loadVerified
                },
                {
                    fn revokeCerts(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <revokeCertsCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::revokeCerts)
                    }
                    revokeCerts
                },
                {
                    fn ROOT_CA_CERT_MAX_PATH_LEN(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ROOT_CA_CERT_MAX_PATH_LENCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::ROOT_CA_CERT_MAX_PATH_LEN)
                    }
                    ROOT_CA_CERT_MAX_PATH_LEN
                },
                {
                    fn ROOT_CA_CERT_PUB_KEY(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <ROOT_CA_CERT_PUB_KEYCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::ROOT_CA_CERT_PUB_KEY)
                    }
                    ROOT_CA_CERT_PUB_KEY
                },
                {
                    fn computeCertId(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <computeCertIdCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::computeCertId)
                    }
                    computeCertId
                },
                {
                    fn KEY_USAGE_OID(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <KEY_USAGE_OIDCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::KEY_USAGE_OID)
                    }
                    KEY_USAGE_OID
                },
                {
                    fn CERT_ALGO_OID(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <CERT_ALGO_OIDCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::CERT_ALGO_OID)
                    }
                    CERT_ALGO_OID
                },
                {
                    fn verified(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <verifiedCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerCalls::verified)
                    }
                    verified
                },
                {
                    fn transferOwnership(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <transferOwnershipCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::transferOwnership)
                    }
                    transferOwnership
                },
                {
                    fn EC_PUB_KEY_OID(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerCalls> {
                        <EC_PUB_KEY_OIDCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerCalls::EC_PUB_KEY_OID)
                    }
                    EC_PUB_KEY_OID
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
                Self::BASIC_CONSTRAINTS_OID(inner) => {
                    <BASIC_CONSTRAINTS_OIDCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::CERT_ALGO_OID(inner) => {
                    <CERT_ALGO_OIDCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::EC_PUB_KEY_OID(inner) => {
                    <EC_PUB_KEY_OIDCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::KEY_USAGE_OID(inner) => {
                    <KEY_USAGE_OIDCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::ROOT_CA_CERT_HASH(inner) => {
                    <ROOT_CA_CERT_HASHCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::ROOT_CA_CERT_MAX_PATH_LEN(inner) => {
                    <ROOT_CA_CERT_MAX_PATH_LENCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ROOT_CA_CERT_NOT_AFTER(inner) => {
                    <ROOT_CA_CERT_NOT_AFTERCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ROOT_CA_CERT_PUB_KEY(inner) => {
                    <ROOT_CA_CERT_PUB_KEYCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::ROOT_CA_CERT_SUBJECT_HASH(inner) => {
                    <ROOT_CA_CERT_SUBJECT_HASHCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::SECP_384_R1_OID(inner) => {
                    <SECP_384_R1_OIDCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::computeCertId(inner) => {
                    <computeCertIdCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::isRevoked(inner) => {
                    <isRevokedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::loadVerified(inner) => {
                    <loadVerifiedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::owner(inner) => {
                    <ownerCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::p384Verifier(inner) => {
                    <p384VerifierCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revokeCert(inner) => {
                    <revokeCertCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revokeCerts(inner) => {
                    <revokeCertsCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revoked(inner) => {
                    <revokedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::revoker(inner) => {
                    <revokerCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::setRevoker(inner) => {
                    <setRevokerCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::transferOwnership(inner) => {
                    <transferOwnershipCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::unrevokeCert(inner) => {
                    <unrevokeCertCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::verified(inner) => {
                    <verifiedCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::verifyCACert(inner) => {
                    <verifyCACertCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::verifyCACertWithHints(inner) => {
                    <verifyCACertWithHintsCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::verifyClientCert(inner) => {
                    <verifyClientCertCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::verifyClientCertWithHints(inner) => {
                    <verifyClientCertWithHintsCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::BASIC_CONSTRAINTS_OID(inner) => {
                    <BASIC_CONSTRAINTS_OIDCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::CERT_ALGO_OID(inner) => {
                    <CERT_ALGO_OIDCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::EC_PUB_KEY_OID(inner) => {
                    <EC_PUB_KEY_OIDCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::KEY_USAGE_OID(inner) => {
                    <KEY_USAGE_OIDCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::ROOT_CA_CERT_HASH(inner) => {
                    <ROOT_CA_CERT_HASHCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::ROOT_CA_CERT_MAX_PATH_LEN(inner) => {
                    <ROOT_CA_CERT_MAX_PATH_LENCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::ROOT_CA_CERT_NOT_AFTER(inner) => {
                    <ROOT_CA_CERT_NOT_AFTERCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::ROOT_CA_CERT_PUB_KEY(inner) => {
                    <ROOT_CA_CERT_PUB_KEYCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::ROOT_CA_CERT_SUBJECT_HASH(inner) => {
                    <ROOT_CA_CERT_SUBJECT_HASHCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::SECP_384_R1_OID(inner) => {
                    <SECP_384_R1_OIDCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::computeCertId(inner) => {
                    <computeCertIdCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::isRevoked(inner) => {
                    <isRevokedCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::loadVerified(inner) => {
                    <loadVerifiedCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::owner(inner) => {
                    <ownerCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::p384Verifier(inner) => {
                    <p384VerifierCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revokeCert(inner) => {
                    <revokeCertCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revokeCerts(inner) => {
                    <revokeCertsCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revoked(inner) => {
                    <revokedCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::revoker(inner) => {
                    <revokerCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::setRevoker(inner) => {
                    <setRevokerCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::transferOwnership(inner) => {
                    <transferOwnershipCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::unrevokeCert(inner) => {
                    <unrevokeCertCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::verified(inner) => {
                    <verifiedCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::verifyCACert(inner) => {
                    <verifyCACertCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::verifyCACertWithHints(inner) => {
                    <verifyCACertWithHintsCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::verifyClientCert(inner) => {
                    <verifyClientCertCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::verifyClientCertWithHints(inner) => {
                    <verifyClientCertWithHintsCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner, out,
                    )
                }
            }
        }
    }
    ///Container for all the [`CertManager`](self) custom errors.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum CertManagerErrors {
        #[allow(missing_docs)]
        DeprecatedEntrypoint(DeprecatedEntrypoint),
        #[allow(missing_docs)]
        IncompleteCertChain(IncompleteCertChain),
        #[allow(missing_docs)]
        InvalidAsn1Length(InvalidAsn1Length),
        #[allow(missing_docs)]
        InvalidAsn1Tag(InvalidAsn1Tag),
        #[allow(missing_docs)]
        InvalidAsn1Type(InvalidAsn1Type),
        #[allow(missing_docs)]
        InvalidAsn1Value(InvalidAsn1Value),
        #[allow(missing_docs)]
        InvalidBasicConstraints(InvalidBasicConstraints),
        #[allow(missing_docs)]
        InvalidCertAlgorithm(InvalidCertAlgorithm),
        #[allow(missing_docs)]
        InvalidCertVersion(InvalidCertVersion),
        #[allow(missing_docs)]
        InvalidExtension(InvalidExtension),
        #[allow(missing_docs)]
        InvalidOwner(InvalidOwner),
        #[allow(missing_docs)]
        InvalidRevoker(InvalidRevoker),
        #[allow(missing_docs)]
        InvalidSubjectPublicKey(InvalidSubjectPublicKey),
        #[allow(missing_docs)]
        NotOwner(NotOwner),
        #[allow(missing_docs)]
        NotRevoker(NotRevoker),
        #[allow(missing_docs)]
        UnsupportedAsn1Tag(UnsupportedAsn1Tag),
        #[allow(missing_docs)]
        UnsupportedCriticalExtension(UnsupportedCriticalExtension),
    }
    impl CertManagerErrors {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [5u8, 211u8, 180u8, 78u8],
            [10u8, 74u8, 226u8, 180u8],
            [20u8, 38u8, 24u8, 246u8],
            [42u8, 211u8, 212u8, 79u8],
            [48u8, 205u8, 116u8, 113u8],
            [73u8, 226u8, 124u8, 255u8],
            [89u8, 24u8, 13u8, 198u8],
            [114u8, 0u8, 89u8, 171u8],
            [121u8, 74u8, 10u8, 199u8],
            [133u8, 246u8, 200u8, 143u8],
            [142u8, 32u8, 100u8, 73u8],
            [144u8, 203u8, 137u8, 179u8],
            [165u8, 76u8, 131u8, 37u8],
            [168u8, 143u8, 212u8, 63u8],
            [170u8, 187u8, 232u8, 204u8],
            [213u8, 135u8, 101u8, 32u8],
            [240u8, 27u8, 195u8, 57u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(InvalidExtension),
            ::core::stringify!(InvalidAsn1Type),
            ::core::stringify!(InvalidAsn1Value),
            ::core::stringify!(NotRevoker),
            ::core::stringify!(NotOwner),
            ::core::stringify!(InvalidOwner),
            ::core::stringify!(InvalidRevoker),
            ::core::stringify!(UnsupportedAsn1Tag),
            ::core::stringify!(InvalidBasicConstraints),
            ::core::stringify!(InvalidCertVersion),
            ::core::stringify!(UnsupportedCriticalExtension),
            ::core::stringify!(InvalidAsn1Tag),
            ::core::stringify!(InvalidCertAlgorithm),
            ::core::stringify!(InvalidSubjectPublicKey),
            ::core::stringify!(InvalidAsn1Length),
            ::core::stringify!(DeprecatedEntrypoint),
            ::core::stringify!(IncompleteCertChain),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <InvalidExtension as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidAsn1Type as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidAsn1Value as alloy_sol_types::SolError>::SIGNATURE,
            <NotRevoker as alloy_sol_types::SolError>::SIGNATURE,
            <NotOwner as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidOwner as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidRevoker as alloy_sol_types::SolError>::SIGNATURE,
            <UnsupportedAsn1Tag as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidBasicConstraints as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidCertVersion as alloy_sol_types::SolError>::SIGNATURE,
            <UnsupportedCriticalExtension as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidAsn1Tag as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidCertAlgorithm as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidSubjectPublicKey as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidAsn1Length as alloy_sol_types::SolError>::SIGNATURE,
            <DeprecatedEntrypoint as alloy_sol_types::SolError>::SIGNATURE,
            <IncompleteCertChain as alloy_sol_types::SolError>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for CertManagerErrors {
        const NAME: &'static str = "CertManagerErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 17usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::DeprecatedEntrypoint(_) => {
                    <DeprecatedEntrypoint as alloy_sol_types::SolError>::SELECTOR
                }
                Self::IncompleteCertChain(_) => {
                    <IncompleteCertChain as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidAsn1Length(_) => {
                    <InvalidAsn1Length as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidAsn1Tag(_) => <InvalidAsn1Tag as alloy_sol_types::SolError>::SELECTOR,
                Self::InvalidAsn1Type(_) => {
                    <InvalidAsn1Type as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidAsn1Value(_) => {
                    <InvalidAsn1Value as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidBasicConstraints(_) => {
                    <InvalidBasicConstraints as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidCertAlgorithm(_) => {
                    <InvalidCertAlgorithm as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidCertVersion(_) => {
                    <InvalidCertVersion as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidExtension(_) => {
                    <InvalidExtension as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidOwner(_) => <InvalidOwner as alloy_sol_types::SolError>::SELECTOR,
                Self::InvalidRevoker(_) => <InvalidRevoker as alloy_sol_types::SolError>::SELECTOR,
                Self::InvalidSubjectPublicKey(_) => {
                    <InvalidSubjectPublicKey as alloy_sol_types::SolError>::SELECTOR
                }
                Self::NotOwner(_) => <NotOwner as alloy_sol_types::SolError>::SELECTOR,
                Self::NotRevoker(_) => <NotRevoker as alloy_sol_types::SolError>::SELECTOR,
                Self::UnsupportedAsn1Tag(_) => {
                    <UnsupportedAsn1Tag as alloy_sol_types::SolError>::SELECTOR
                }
                Self::UnsupportedCriticalExtension(_) => {
                    <UnsupportedCriticalExtension as alloy_sol_types::SolError>::SELECTOR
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
            )
                -> alloy_sol_types::Result<CertManagerErrors>] = &[
                {
                    fn InvalidExtension(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidExtension as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidExtension)
                    }
                    InvalidExtension
                },
                {
                    fn InvalidAsn1Type(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidAsn1Type as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidAsn1Type)
                    }
                    InvalidAsn1Type
                },
                {
                    fn InvalidAsn1Value(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidAsn1Value as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidAsn1Value)
                    }
                    InvalidAsn1Value
                },
                {
                    fn NotRevoker(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <NotRevoker as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::NotRevoker)
                    }
                    NotRevoker
                },
                {
                    fn NotOwner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <NotOwner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::NotOwner)
                    }
                    NotOwner
                },
                {
                    fn InvalidOwner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidOwner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidOwner)
                    }
                    InvalidOwner
                },
                {
                    fn InvalidRevoker(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidRevoker as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidRevoker)
                    }
                    InvalidRevoker
                },
                {
                    fn UnsupportedAsn1Tag(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <UnsupportedAsn1Tag as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::UnsupportedAsn1Tag)
                    }
                    UnsupportedAsn1Tag
                },
                {
                    fn InvalidBasicConstraints(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidBasicConstraints as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::InvalidBasicConstraints)
                    }
                    InvalidBasicConstraints
                },
                {
                    fn InvalidCertVersion(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidCertVersion as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::InvalidCertVersion)
                    }
                    InvalidCertVersion
                },
                {
                    fn UnsupportedCriticalExtension(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <UnsupportedCriticalExtension as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::UnsupportedCriticalExtension)
                    }
                    UnsupportedCriticalExtension
                },
                {
                    fn InvalidAsn1Tag(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidAsn1Tag as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                            data, config,
                        )
                        .map(CertManagerErrors::InvalidAsn1Tag)
                    }
                    InvalidAsn1Tag
                },
                {
                    fn InvalidCertAlgorithm(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidCertAlgorithm as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::InvalidCertAlgorithm)
                    }
                    InvalidCertAlgorithm
                },
                {
                    fn InvalidSubjectPublicKey(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidSubjectPublicKey as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::InvalidSubjectPublicKey)
                    }
                    InvalidSubjectPublicKey
                },
                {
                    fn InvalidAsn1Length(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <InvalidAsn1Length as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::InvalidAsn1Length)
                    }
                    InvalidAsn1Length
                },
                {
                    fn DeprecatedEntrypoint(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <DeprecatedEntrypoint as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::DeprecatedEntrypoint)
                    }
                    DeprecatedEntrypoint
                },
                {
                    fn IncompleteCertChain(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<CertManagerErrors> {
                        <IncompleteCertChain as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(CertManagerErrors::IncompleteCertChain)
                    }
                    IncompleteCertChain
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
                Self::DeprecatedEntrypoint(inner) => {
                    <DeprecatedEntrypoint as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::IncompleteCertChain(inner) => {
                    <IncompleteCertChain as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidAsn1Length(inner) => {
                    <InvalidAsn1Length as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidAsn1Tag(inner) => {
                    <InvalidAsn1Tag as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidAsn1Type(inner) => {
                    <InvalidAsn1Type as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidAsn1Value(inner) => {
                    <InvalidAsn1Value as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidBasicConstraints(inner) => {
                    <InvalidBasicConstraints as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidCertAlgorithm(inner) => {
                    <InvalidCertAlgorithm as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidCertVersion(inner) => {
                    <InvalidCertVersion as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidExtension(inner) => {
                    <InvalidExtension as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidOwner(inner) => {
                    <InvalidOwner as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidRevoker(inner) => {
                    <InvalidRevoker as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::InvalidSubjectPublicKey(inner) => {
                    <InvalidSubjectPublicKey as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::NotOwner(inner) => {
                    <NotOwner as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::NotRevoker(inner) => {
                    <NotRevoker as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::UnsupportedAsn1Tag(inner) => {
                    <UnsupportedAsn1Tag as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::UnsupportedCriticalExtension(inner) => {
                    <UnsupportedCriticalExtension as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::DeprecatedEntrypoint(inner) => {
                    <DeprecatedEntrypoint as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::IncompleteCertChain(inner) => {
                    <IncompleteCertChain as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidAsn1Length(inner) => {
                    <InvalidAsn1Length as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidAsn1Tag(inner) => {
                    <InvalidAsn1Tag as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidAsn1Type(inner) => {
                    <InvalidAsn1Type as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidAsn1Value(inner) => {
                    <InvalidAsn1Value as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidBasicConstraints(inner) => {
                    <InvalidBasicConstraints as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::InvalidCertAlgorithm(inner) => {
                    <InvalidCertAlgorithm as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidCertVersion(inner) => {
                    <InvalidCertVersion as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidExtension(inner) => {
                    <InvalidExtension as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidOwner(inner) => {
                    <InvalidOwner as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidRevoker(inner) => {
                    <InvalidRevoker as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::InvalidSubjectPublicKey(inner) => {
                    <InvalidSubjectPublicKey as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
                Self::NotOwner(inner) => {
                    <NotOwner as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::NotRevoker(inner) => {
                    <NotRevoker as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::UnsupportedAsn1Tag(inner) => {
                    <UnsupportedAsn1Tag as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::UnsupportedCriticalExtension(inner) => {
                    <UnsupportedCriticalExtension as alloy_sol_types::SolError>::abi_encode_raw(
                        inner, out,
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl CertManagerErrors {
        /**Creates a [`DeprecatedEntrypoint`] error.

        ```solidity
        error DeprecatedEntrypoint()
        ```*/
        #[inline]
        pub fn deprecated_entrypoint() -> Self {
            Self::DeprecatedEntrypoint(DeprecatedEntrypoint)
        }
        /**Creates a [`IncompleteCertChain`] error.

        ```solidity
        error IncompleteCertChain()
        ```*/
        #[inline]
        pub fn incomplete_cert_chain() -> Self {
            Self::IncompleteCertChain(IncompleteCertChain)
        }
        /**Creates a [`InvalidAsn1Length`] error.

        ```solidity
        error InvalidAsn1Length()
        ```*/
        #[inline]
        pub fn invalid_asn_1_length() -> Self {
            Self::InvalidAsn1Length(InvalidAsn1Length)
        }
        /**Creates a [`InvalidAsn1Tag`] error.

        ```solidity
        error InvalidAsn1Tag()
        ```*/
        #[inline]
        pub fn invalid_asn_1_tag() -> Self {
            Self::InvalidAsn1Tag(InvalidAsn1Tag)
        }
        /**Creates a [`InvalidAsn1Type`] error.

        ```solidity
        error InvalidAsn1Type()
        ```*/
        #[inline]
        pub fn invalid_asn_1_type() -> Self {
            Self::InvalidAsn1Type(InvalidAsn1Type)
        }
        /**Creates a [`InvalidAsn1Value`] error.

        ```solidity
        error InvalidAsn1Value()
        ```*/
        #[inline]
        pub fn invalid_asn_1_value() -> Self {
            Self::InvalidAsn1Value(InvalidAsn1Value)
        }
        /**Creates a [`InvalidBasicConstraints`] error.

        ```solidity
        error InvalidBasicConstraints()
        ```*/
        #[inline]
        pub fn invalid_basic_constraints() -> Self {
            Self::InvalidBasicConstraints(InvalidBasicConstraints)
        }
        /**Creates a [`InvalidCertAlgorithm`] error.

        ```solidity
        error InvalidCertAlgorithm()
        ```*/
        #[inline]
        pub fn invalid_cert_algorithm() -> Self {
            Self::InvalidCertAlgorithm(InvalidCertAlgorithm)
        }
        /**Creates a [`InvalidCertVersion`] error.

        ```solidity
        error InvalidCertVersion()
        ```*/
        #[inline]
        pub fn invalid_cert_version() -> Self {
            Self::InvalidCertVersion(InvalidCertVersion)
        }
        /**Creates a [`InvalidExtension`] error.

        ```solidity
        error InvalidExtension()
        ```*/
        #[inline]
        pub fn invalid_extension() -> Self {
            Self::InvalidExtension(InvalidExtension)
        }
        /**Creates a [`InvalidOwner`] error.

        ```solidity
        error InvalidOwner()
        ```*/
        #[inline]
        pub fn invalid_owner() -> Self {
            Self::InvalidOwner(InvalidOwner)
        }
        /**Creates a [`InvalidRevoker`] error.

        ```solidity
        error InvalidRevoker()
        ```*/
        #[inline]
        pub fn invalid_revoker() -> Self {
            Self::InvalidRevoker(InvalidRevoker)
        }
        /**Creates a [`InvalidSubjectPublicKey`] error.

        ```solidity
        error InvalidSubjectPublicKey()
        ```*/
        #[inline]
        pub fn invalid_subject_public_key() -> Self {
            Self::InvalidSubjectPublicKey(InvalidSubjectPublicKey)
        }
        /**Creates a [`NotOwner`] error.

        ```solidity
        error NotOwner()
        ```*/
        #[inline]
        pub fn not_owner() -> Self {
            Self::NotOwner(NotOwner)
        }
        /**Creates a [`NotRevoker`] error.

        ```solidity
        error NotRevoker()
        ```*/
        #[inline]
        pub fn not_revoker() -> Self {
            Self::NotRevoker(NotRevoker)
        }
        /**Creates a [`UnsupportedAsn1Tag`] error.

        ```solidity
        error UnsupportedAsn1Tag()
        ```*/
        #[inline]
        pub fn unsupported_asn_1_tag() -> Self {
            Self::UnsupportedAsn1Tag(UnsupportedAsn1Tag)
        }
        /**Creates a [`UnsupportedCriticalExtension`] error.

        ```solidity
        error UnsupportedCriticalExtension()
        ```*/
        #[inline]
        pub fn unsupported_critical_extension() -> Self {
            Self::UnsupportedCriticalExtension(UnsupportedCriticalExtension)
        }
    }
    ///Container for all the [`CertManager`](self) events.
    #[derive(Clone, serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq, Hash)]
    pub enum CertManagerEvents {
        #[allow(missing_docs)]
        CertRevoked(CertRevoked),
        #[allow(missing_docs)]
        CertUnrevoked(CertUnrevoked),
        #[allow(missing_docs)]
        CertVerified(CertVerified),
        #[allow(missing_docs)]
        OwnershipTransferred(OwnershipTransferred),
        #[allow(missing_docs)]
        RevokerUpdated(RevokerUpdated),
    }
    impl CertManagerEvents {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 32usize]] = &[
            [
                105u8, 78u8, 99u8, 40u8, 14u8, 195u8, 82u8, 76u8, 117u8, 219u8, 23u8, 153u8, 76u8,
                241u8, 52u8, 27u8, 29u8, 188u8, 62u8, 250u8, 159u8, 104u8, 173u8, 63u8, 75u8,
                141u8, 161u8, 240u8, 8u8, 4u8, 130u8, 142u8,
            ],
            [
                135u8, 94u8, 128u8, 224u8, 76u8, 7u8, 26u8, 7u8, 0u8, 1u8, 22u8, 218u8, 242u8,
                145u8, 174u8, 131u8, 178u8, 224u8, 178u8, 240u8, 22u8, 181u8, 54u8, 148u8, 130u8,
                197u8, 184u8, 85u8, 223u8, 216u8, 70u8, 151u8,
            ],
            [
                139u8, 224u8, 7u8, 156u8, 83u8, 22u8, 89u8, 20u8, 19u8, 68u8, 205u8, 31u8, 208u8,
                164u8, 242u8, 132u8, 25u8, 73u8, 127u8, 151u8, 34u8, 163u8, 218u8, 175u8, 227u8,
                180u8, 24u8, 111u8, 107u8, 100u8, 87u8, 224u8,
            ],
            [
                153u8, 248u8, 224u8, 179u8, 4u8, 95u8, 11u8, 47u8, 5u8, 25u8, 45u8, 167u8, 158u8,
                37u8, 165u8, 86u8, 71u8, 89u8, 115u8, 90u8, 223u8, 238u8, 141u8, 211u8, 166u8,
                66u8, 186u8, 16u8, 147u8, 167u8, 201u8, 54u8,
            ],
            [
                213u8, 131u8, 147u8, 58u8, 236u8, 169u8, 91u8, 193u8, 93u8, 235u8, 158u8, 200u8,
                203u8, 251u8, 104u8, 221u8, 227u8, 130u8, 181u8, 243u8, 226u8, 210u8, 109u8, 122u8,
                51u8, 30u8, 125u8, 126u8, 98u8, 211u8, 115u8, 45u8,
            ],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(CertVerified),
            ::core::stringify!(CertUnrevoked),
            ::core::stringify!(OwnershipTransferred),
            ::core::stringify!(RevokerUpdated),
            ::core::stringify!(CertRevoked),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <CertVerified as alloy_sol_types::SolEvent>::SIGNATURE,
            <CertUnrevoked as alloy_sol_types::SolEvent>::SIGNATURE,
            <OwnershipTransferred as alloy_sol_types::SolEvent>::SIGNATURE,
            <RevokerUpdated as alloy_sol_types::SolEvent>::SIGNATURE,
            <CertRevoked as alloy_sol_types::SolEvent>::SIGNATURE,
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
    impl alloy_sol_types::SolEventInterface for CertManagerEvents {
        const NAME: &'static str = "CertManagerEvents";
        const COUNT: usize = 5usize;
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
                Some(<CertRevoked as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <CertRevoked as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                        topics, data, config,
                    )
                    .map(Self::CertRevoked)
                }
                Some(<CertUnrevoked as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <CertUnrevoked as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                        topics, data, config,
                    )
                    .map(Self::CertUnrevoked)
                }
                Some(<CertVerified as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <CertVerified as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                        topics, data, config,
                    )
                    .map(Self::CertVerified)
                }
                Some(<OwnershipTransferred as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <OwnershipTransferred as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                        topics, data, config,
                    )
                    .map(Self::OwnershipTransferred)
                }
                Some(<RevokerUpdated as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <RevokerUpdated as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                        topics, data, config,
                    )
                    .map(Self::RevokerUpdated)
                }
                _ => {
                    if topics
                        .len()
                        .checked_mul(alloy_sol_types::Word::len_bytes())
                        .and_then(|len| len.checked_add(data.len()))
                        .is_none_or(|len| len > config.get_memory_limit())
                    {
                        return alloy_sol_types::private::Err(
                            alloy_sol_types::Error::MemoryLimitExceeded(config.get_memory_limit()),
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
    impl alloy_sol_types::private::IntoLogData for CertManagerEvents {
        fn to_log_data(&self) -> alloy_sol_types::private::LogData {
            match self {
                Self::CertRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::CertUnrevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::CertVerified(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::OwnershipTransferred(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::RevokerUpdated(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
            }
        }
        fn into_log_data(self) -> alloy_sol_types::private::LogData {
            match self {
                Self::CertRevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::CertUnrevoked(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::CertVerified(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::OwnershipTransferred(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::RevokerUpdated(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
            }
        }
    }
    #[automatically_derived]
    impl CertManagerEvents {
        /**Creates a [`CertRevoked`] event.

        ```solidity
        event CertRevoked(bytes32,address)
        ```*/
        #[inline]
        pub fn cert_revoked(
            cert_hash: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
        ) -> Self {
            Self::CertRevoked(CertRevoked {
                certHash: cert_hash,
                account: account,
            })
        }
        /**Creates a [`CertUnrevoked`] event.

        ```solidity
        event CertUnrevoked(bytes32,address)
        ```*/
        #[inline]
        pub fn cert_unrevoked(
            cert_hash: alloy::sol_types::private::FixedBytes<32>,
            account: alloy::sol_types::private::Address,
        ) -> Self {
            Self::CertUnrevoked(CertUnrevoked {
                certHash: cert_hash,
                account: account,
            })
        }
        /**Creates a [`CertVerified`] event.

        ```solidity
        event CertVerified(bytes32)
        ```*/
        #[inline]
        pub fn cert_verified(cert_hash: alloy::sol_types::private::FixedBytes<32>) -> Self {
            Self::CertVerified(CertVerified {
                certHash: cert_hash,
            })
        }
        /**Creates a [`OwnershipTransferred`] event.

        ```solidity
        event OwnershipTransferred(address,address)
        ```*/
        #[inline]
        pub fn ownership_transferred(
            previous_owner: alloy::sol_types::private::Address,
            new_owner: alloy::sol_types::private::Address,
        ) -> Self {
            Self::OwnershipTransferred(OwnershipTransferred {
                previousOwner: previous_owner,
                newOwner: new_owner,
            })
        }
        /**Creates a [`RevokerUpdated`] event.

        ```solidity
        event RevokerUpdated(address,address)
        ```*/
        #[inline]
        pub fn revoker_updated(
            previous_revoker: alloy::sol_types::private::Address,
            new_revoker: alloy::sol_types::private::Address,
        ) -> Self {
            Self::RevokerUpdated(RevokerUpdated {
                previousRevoker: previous_revoker,
                newRevoker: new_revoker,
            })
        }
    }
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`CertManager`](self) contract instance.

    See the [wrapper's documentation](`CertManagerInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> CertManagerInstance<P, N> {
        CertManagerInstance::<P, N>::new(address, __provider)
    }
    /**Deploys this contract using the given `provider` and constructor arguments, if any.

    Returns a new instance of the contract, if the deployment was successful.

    For more fine-grained control over the deployment process, use [`deploy_builder`] instead.*/
    #[inline]
    pub fn deploy<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>(
        __provider: P,
        p384Verifier_: alloy::sol_types::private::Address,
        initialOwner: alloy::sol_types::private::Address,
        initialRevoker: alloy::sol_types::private::Address,
    ) -> impl ::core::future::Future<Output = alloy_contract::Result<CertManagerInstance<P, N>>>
    {
        CertManagerInstance::<P, N>::deploy(__provider, p384Verifier_, initialOwner, initialRevoker)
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
        p384Verifier_: alloy::sol_types::private::Address,
        initialOwner: alloy::sol_types::private::Address,
        initialRevoker: alloy::sol_types::private::Address,
    ) -> alloy_contract::RawCallBuilder<P, N> {
        CertManagerInstance::<P, N>::deploy_builder(
            __provider,
            p384Verifier_,
            initialOwner,
            initialRevoker,
        )
    }
    /**A [`CertManager`](self) instance.

    Contains type-safe methods for interacting with an on-chain instance of the
    [`CertManager`](self) contract located at a given `address`, using a given
    provider `P`.

    If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
    documentation on how to provide it), the `deploy` and `deploy_builder` methods can
    be used to deploy a new instance of the contract.

    See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct CertManagerInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for CertManagerInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("CertManagerInstance")
                .field(&self.address)
                .finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        CertManagerInstance<P, N>
    {
        /**Creates a new wrapper around an on-chain [`CertManager`](self) contract instance.

        See the [wrapper's documentation](`CertManagerInstance`) for more details.*/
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
            p384Verifier_: alloy::sol_types::private::Address,
            initialOwner: alloy::sol_types::private::Address,
            initialRevoker: alloy::sol_types::private::Address,
        ) -> alloy_contract::Result<CertManagerInstance<P, N>> {
            let call_builder =
                Self::deploy_builder(__provider, p384Verifier_, initialOwner, initialRevoker);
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
            p384Verifier_: alloy::sol_types::private::Address,
            initialOwner: alloy::sol_types::private::Address,
            initialRevoker: alloy::sol_types::private::Address,
        ) -> alloy_contract::RawCallBuilder<P, N> {
            alloy_contract::RawCallBuilder::new_raw_deploy(
                __provider,
                [
                    &BYTECODE[..],
                    &alloy_sol_types::SolConstructor::abi_encode(&constructorCall {
                        p384Verifier_,
                        initialOwner,
                        initialRevoker,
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
    impl<P: ::core::clone::Clone, N> CertManagerInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> CertManagerInstance<P, N> {
            CertManagerInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        CertManagerInstance<P, N>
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
        ///Creates a new call builder for the [`BASIC_CONSTRAINTS_OID`] function.
        pub fn BASIC_CONSTRAINTS_OID(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, BASIC_CONSTRAINTS_OIDCall, N> {
            self.call_builder(&BASIC_CONSTRAINTS_OIDCall)
        }
        ///Creates a new call builder for the [`CERT_ALGO_OID`] function.
        pub fn CERT_ALGO_OID(&self) -> alloy_contract::SolCallBuilder<&P, CERT_ALGO_OIDCall, N> {
            self.call_builder(&CERT_ALGO_OIDCall)
        }
        ///Creates a new call builder for the [`EC_PUB_KEY_OID`] function.
        pub fn EC_PUB_KEY_OID(&self) -> alloy_contract::SolCallBuilder<&P, EC_PUB_KEY_OIDCall, N> {
            self.call_builder(&EC_PUB_KEY_OIDCall)
        }
        ///Creates a new call builder for the [`KEY_USAGE_OID`] function.
        pub fn KEY_USAGE_OID(&self) -> alloy_contract::SolCallBuilder<&P, KEY_USAGE_OIDCall, N> {
            self.call_builder(&KEY_USAGE_OIDCall)
        }
        ///Creates a new call builder for the [`ROOT_CA_CERT_HASH`] function.
        pub fn ROOT_CA_CERT_HASH(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ROOT_CA_CERT_HASHCall, N> {
            self.call_builder(&ROOT_CA_CERT_HASHCall)
        }
        ///Creates a new call builder for the [`ROOT_CA_CERT_MAX_PATH_LEN`] function.
        pub fn ROOT_CA_CERT_MAX_PATH_LEN(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ROOT_CA_CERT_MAX_PATH_LENCall, N> {
            self.call_builder(&ROOT_CA_CERT_MAX_PATH_LENCall)
        }
        ///Creates a new call builder for the [`ROOT_CA_CERT_NOT_AFTER`] function.
        pub fn ROOT_CA_CERT_NOT_AFTER(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ROOT_CA_CERT_NOT_AFTERCall, N> {
            self.call_builder(&ROOT_CA_CERT_NOT_AFTERCall)
        }
        ///Creates a new call builder for the [`ROOT_CA_CERT_PUB_KEY`] function.
        pub fn ROOT_CA_CERT_PUB_KEY(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ROOT_CA_CERT_PUB_KEYCall, N> {
            self.call_builder(&ROOT_CA_CERT_PUB_KEYCall)
        }
        ///Creates a new call builder for the [`ROOT_CA_CERT_SUBJECT_HASH`] function.
        pub fn ROOT_CA_CERT_SUBJECT_HASH(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, ROOT_CA_CERT_SUBJECT_HASHCall, N> {
            self.call_builder(&ROOT_CA_CERT_SUBJECT_HASHCall)
        }
        ///Creates a new call builder for the [`SECP_384_R1_OID`] function.
        pub fn SECP_384_R1_OID(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, SECP_384_R1_OIDCall, N> {
            self.call_builder(&SECP_384_R1_OIDCall)
        }
        ///Creates a new call builder for the [`computeCertId`] function.
        pub fn computeCertId(
            &self,
            cert: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, computeCertIdCall, N> {
            self.call_builder(&computeCertIdCall { cert })
        }
        ///Creates a new call builder for the [`isRevoked`] function.
        pub fn isRevoked(
            &self,
            certId: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, isRevokedCall, N> {
            self.call_builder(&isRevokedCall { certId })
        }
        ///Creates a new call builder for the [`loadVerified`] function.
        pub fn loadVerified(
            &self,
            certHash: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, loadVerifiedCall, N> {
            self.call_builder(&loadVerifiedCall { certHash })
        }
        ///Creates a new call builder for the [`owner`] function.
        pub fn owner(&self) -> alloy_contract::SolCallBuilder<&P, ownerCall, N> {
            self.call_builder(&ownerCall)
        }
        ///Creates a new call builder for the [`p384Verifier`] function.
        pub fn p384Verifier(&self) -> alloy_contract::SolCallBuilder<&P, p384VerifierCall, N> {
            self.call_builder(&p384VerifierCall)
        }
        ///Creates a new call builder for the [`revokeCert`] function.
        pub fn revokeCert(
            &self,
            certId: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, revokeCertCall, N> {
            self.call_builder(&revokeCertCall { certId })
        }
        ///Creates a new call builder for the [`revokeCerts`] function.
        pub fn revokeCerts(
            &self,
            certIds: alloy::sol_types::private::Vec<alloy::sol_types::private::FixedBytes<32>>,
        ) -> alloy_contract::SolCallBuilder<&P, revokeCertsCall, N> {
            self.call_builder(&revokeCertsCall { certIds })
        }
        ///Creates a new call builder for the [`revoked`] function.
        pub fn revoked(
            &self,
            _0: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, revokedCall, N> {
            self.call_builder(&revokedCall(_0))
        }
        ///Creates a new call builder for the [`revoker`] function.
        pub fn revoker(&self) -> alloy_contract::SolCallBuilder<&P, revokerCall, N> {
            self.call_builder(&revokerCall)
        }
        ///Creates a new call builder for the [`setRevoker`] function.
        pub fn setRevoker(
            &self,
            newRevoker: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, setRevokerCall, N> {
            self.call_builder(&setRevokerCall { newRevoker })
        }
        ///Creates a new call builder for the [`transferOwnership`] function.
        pub fn transferOwnership(
            &self,
            newOwner: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, transferOwnershipCall, N> {
            self.call_builder(&transferOwnershipCall { newOwner })
        }
        ///Creates a new call builder for the [`unrevokeCert`] function.
        pub fn unrevokeCert(
            &self,
            certId: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, unrevokeCertCall, N> {
            self.call_builder(&unrevokeCertCall { certId })
        }
        ///Creates a new call builder for the [`verified`] function.
        pub fn verified(
            &self,
            _0: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, verifiedCall, N> {
            self.call_builder(&verifiedCall(_0))
        }
        ///Creates a new call builder for the [`verifyCACert`] function.
        pub fn verifyCACert(
            &self,
            _0: alloy::sol_types::private::Bytes,
            _1: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, verifyCACertCall, N> {
            self.call_builder(&verifyCACertCall { _0, _1 })
        }
        ///Creates a new call builder for the [`verifyCACertWithHints`] function.
        pub fn verifyCACertWithHints(
            &self,
            cert: alloy::sol_types::private::Bytes,
            parentCertHash: alloy::sol_types::private::FixedBytes<32>,
            signatureHints: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, verifyCACertWithHintsCall, N> {
            self.call_builder(&verifyCACertWithHintsCall {
                cert,
                parentCertHash,
                signatureHints,
            })
        }
        ///Creates a new call builder for the [`verifyClientCert`] function.
        pub fn verifyClientCert(
            &self,
            _0: alloy::sol_types::private::Bytes,
            _1: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, verifyClientCertCall, N> {
            self.call_builder(&verifyClientCertCall { _0, _1 })
        }
        ///Creates a new call builder for the [`verifyClientCertWithHints`] function.
        pub fn verifyClientCertWithHints(
            &self,
            cert: alloy::sol_types::private::Bytes,
            parentCertHash: alloy::sol_types::private::FixedBytes<32>,
            signatureHints: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, verifyClientCertWithHintsCall, N> {
            self.call_builder(&verifyClientCertWithHintsCall {
                cert,
                parentCertHash,
                signatureHints,
            })
        }
    }
    /// Event filters.
    impl<P: alloy_contract::private::Provider<N>, N: alloy_contract::private::Network>
        CertManagerInstance<P, N>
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
        ///Creates a new event filter for the [`CertRevoked`] event.
        pub fn CertRevoked_filter(&self) -> alloy_contract::Event<&P, CertRevoked, N> {
            self.event_filter::<CertRevoked>()
        }
        ///Creates a new event filter for the [`CertUnrevoked`] event.
        pub fn CertUnrevoked_filter(&self) -> alloy_contract::Event<&P, CertUnrevoked, N> {
            self.event_filter::<CertUnrevoked>()
        }
        ///Creates a new event filter for the [`CertVerified`] event.
        pub fn CertVerified_filter(&self) -> alloy_contract::Event<&P, CertVerified, N> {
            self.event_filter::<CertVerified>()
        }
        ///Creates a new event filter for the [`OwnershipTransferred`] event.
        pub fn OwnershipTransferred_filter(
            &self,
        ) -> alloy_contract::Event<&P, OwnershipTransferred, N> {
            self.event_filter::<OwnershipTransferred>()
        }
        ///Creates a new event filter for the [`RevokerUpdated`] event.
        pub fn RevokerUpdated_filter(&self) -> alloy_contract::Event<&P, RevokerUpdated, N> {
            self.event_filter::<RevokerUpdated>()
        }
    }
}
