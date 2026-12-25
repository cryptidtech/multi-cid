// SPDX-License-Identifier: Apache-2.0
//! The serde pass of the multiformats wire form: the binary formats
//!
//! Binary formats carry the bytes of the multiformats wire form, with the
//! IPLD DAG-CBOR tag 42 envelope under the `dag_cbor` feature: the tag 42
//! byte string carries the identity codec varint, then the version codec
//! varint, the target codec varint, and the multiformats bytes of the
//! multihash. One serialized value is one CID, so bytes behind the
//! multihash reject through the strict decode of the binary serde form.
//! Human-readable formats carry the struct of the version, the codec name,
//! and the multihash; this target does not look at them. This target needs
//! the `serde` and `multiformats` features.
//!
//! The pins of this target also cover the binary serde form before the
//! split of the wire forms: the pin values are verbatim from the
//! single-form implementation of multi-cid 0.4. The tests behind
//! `#[cfg(not(feature = "dag_cbor"))]` do not run in the CI feature sets,
//! which carry `dag_cbor` in every set; they run in a build without the
//! feature and keep the plain byte form covered. The tests that build a
//! sub-384-bit digest are also behind `#[cfg(not(feature = "pqc"))]`:
//! under the `pqc` profile, the multihash builders of the sub-384-bit
//! codecs reject.

use multi_cbor::value::Value;
use multi_cid::{cid, Cid};
#[cfg(not(feature = "pqc"))]
use multi_codec::Codec;
#[cfg(not(feature = "pqc"))]
use multi_hash::Builder;
use multi_trait::Null;
#[cfg(not(feature = "pqc"))]
use serde::{Deserialize, Serialize};
#[cfg(not(feature = "dag_cbor"))]
use serde_test::{assert_tokens, Configure, Token};

/// build a multihash of `data` with sha2-256, streaming the data
#[cfg(not(feature = "pqc"))]
fn sha2_256(data: &[u8]) -> multi_hash::Multihash {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(data);
    hasher.try_build().unwrap()
}

/// the CID v1 of the sha2-256 multihash of `multihash`, targeting dag-cbor
#[cfg(not(feature = "pqc"))]
fn sample_cid() -> Cid {
    cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::DagCbor)
        .with_hash(&sha2_256(b"multihash"))
        .try_build()
        .unwrap()
}

/// the multiformats bytes of `sample_cid()`: the varint of the CID v1
/// codec, the varint of the dag-cbor target codec, and the multihash bytes
#[cfg(not(feature = "pqc"))]
const SAMPLE_MULTIFORMATS: [u8; 36] = [
    0x01, 0x71, 0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72, 0x58, 0x36, 0xa3, 0xaa, 0x2a,
    0x58, 0x1c, 0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99, 0xbc, 0x0e, 0x13, 0x1d, 0x9f,
    0x3e, 0x2c, 0xbe, 0x47,
];

/// the multiformats bytes of the sha2-256 multihash of `multihash`: the
/// varint `12` of the codec, the varint `20` of the digest length, and the
/// 32 digest bytes
const SHA2_256_MH_BYTES: [u8; 34] = [
    0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72, 0x58, 0x36, 0xa3, 0xaa, 0x2a, 0x58, 0x1c,
    0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99, 0xbc, 0x0e, 0x13, 0x1d, 0x9f, 0x3e, 0x2c,
    0xbe, 0x47,
];

/// the multiformats bytes of `sample_cid()`: the varint of the CID v1
/// codec, the varint of the dag-cbor target codec, and the multihash bytes
fn sample_cid_bytes() -> Vec<u8> {
    let mut bytes = vec![0x01, 0x71];
    bytes.extend_from_slice(&SHA2_256_MH_BYTES);
    bytes
}

/// wrap the bytes in the IPLD DAG-CBOR tag 42 envelope that the binary
/// serde form carries under the `dag_cbor` feature
#[cfg(feature = "dag_cbor")]
fn tagged_bytes(bytes: &[u8]) -> Vec<u8> {
    multi_cbor::to_vec(&multi_cbor::tags::Tagged::new(
        Some(42_u64),
        Value::Bytes(bytes.to_vec()),
    ))
    .unwrap()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg(not(feature = "pqc"))]
struct Wrapper {
    v: Cid,
}

// the multiformats bytes, with and without the tag 42 envelope

#[test]
#[cfg(not(feature = "pqc"))]
fn test_from_carries_the_multiformats_bytes() {
    assert_eq!(Vec::from(sample_cid()), sample_cid_bytes());
}

#[test]
#[cfg(all(feature = "dag_cbor", not(feature = "pqc")))]
fn test_cbor_carries_the_tag_42_envelope() {
    // The tag 42 envelope of the sample CID: the tag header `d8 2a`, the
    // byte string header `58 25` of 37 bytes, the identity codec varint
    // `00`, and the 36 multiformats bytes of the CID
    let mut expected = vec![0xd8, 0x2a, 0x58, 0x25, 0x00];
    expected.extend_from_slice(&SAMPLE_MULTIFORMATS);
    assert_eq!(multi_cbor::to_vec(&sample_cid()).unwrap(), expected);
}

#[test]
#[cfg(not(feature = "pqc"))]
fn test_cbor_wrapped_round_trip() {
    let w1 = Wrapper { v: sample_cid() };
    let bytes = multi_cbor::to_vec(&w1).unwrap();
    let w2: Wrapper = multi_cbor::from_slice(&bytes).unwrap();
    assert_eq!(w1, w2);
}

// the DAG-CBOR tag 42 envelope decode rules

#[test]
#[cfg(feature = "dag_cbor")]
fn test_cbor_rejects_the_untagged_multiformats_bytes() {
    // A byte string is not the tagged envelope the binary form reads
    let bytes = multi_cbor::to_vec(&Value::Bytes(sample_cid_bytes())).unwrap();
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
#[cfg(feature = "dag_cbor")]
fn test_cbor_rejects_an_improperly_tagged_envelope() {
    let bytes = multi_cbor::to_vec(&multi_cbor::tags::Tagged::new(
        Some(41_u64),
        Value::Bytes(sample_cid_bytes()),
    ))
    .unwrap();
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
#[cfg(feature = "dag_cbor")]
fn test_cbor_rejects_a_multihash_longer_than_the_input() {
    // The tag 42 envelope of the sample CID, with the last digest byte
    // dropped: the multihash length varint claims 32 bytes, but only 31
    // follow. The plain byte form rejects the same input behind the
    // `dag_cbor` gate above and in the compact tests of this target.
    let mut bytes = sample_cid_bytes();
    bytes.pop();
    assert!(multi_cbor::from_slice::<Cid>(&tagged_bytes(&bytes)).is_err());
}

// CID-03: the tag 42 envelope carries exactly one CID, so the bytes
// behind the CID reject

#[test]
#[cfg(all(feature = "dag_cbor", not(feature = "pqc")))]
fn test_cbor_rejects_bytes_behind_the_cid() {
    // The tag 42 envelope of the sample CID with one hidden octet after
    // the CID bytes inside the same byte string: the envelope decode of
    // the identity-prefixed bytes carries the whole byte string, so a
    // non-empty tail rejects
    let mut bytes = sample_cid_bytes();
    bytes.push(0xff);
    let envelope = tagged_bytes(&{
        let mut inner = vec![0x00];
        inner.extend_from_slice(&bytes);
        inner
    });
    assert!(multi_cbor::from_slice::<Cid>(&envelope).is_err());

    // the identity prefix is part of the CID: bytes after the identity
    // codec that do not decode as one CID reject too
    let mut inner = vec![0x00, 0x00, 0x12, 0x20];
    inner.extend_from_slice(&[0x5a; 31]);
    let envelope = tagged_bytes(&inner);
    assert!(multi_cbor::from_slice::<Cid>(&envelope).is_err());
}

#[test]
#[cfg(all(feature = "dag_cbor", not(feature = "pqc")))]
fn test_cbor_decodes_the_v0_fallback() {
    // An envelope byte string of the identity codec and bare multihash
    // bytes decodes as the CID v0 fallback, with no version or target
    // codec varints and the dag-pb target
    let v0 = cid::Builder::default()
        .with_hash(&sha2_256(b"multihash"))
        .try_build()
        .unwrap();
    let envelope = tagged_bytes(&{
        let mut bytes = vec![0x00];
        bytes.extend_from_slice(&SHA2_256_MH_BYTES);
        bytes
    });
    let decoded: Cid = multi_cbor::from_slice(&envelope).unwrap();
    assert_eq!(decoded, v0);
}

// the pins of the binary serde form before the split, verbatim from the
// single-form implementation of multi-cid 0.4

#[test]
#[cfg(not(feature = "dag_cbor"))]
fn test_null_cid_serde_compact() {
    let c = cid::Cid::null();
    assert_tokens(&c.compact(), &[Token::BorrowedBytes(&[1, 0, 0, 0])]);
}

#[test]
#[cfg(feature = "dag_cbor")]
fn test_null_cid_serde_dag_cbor() {
    let c = cid::Cid::null();
    // With dag_cbor feature, CIDs are serialized as CBOR tag 42 with the CID bytes
    let v = multi_cbor::to_vec(&c).unwrap();
    // d82a = CBOR tag 42, 45 = bytes(5), 00 = identity codec, 01000000 = null CID bytes
    assert_eq!(v, hex::decode("d82a450001000000").unwrap());
    assert_eq!(c, multi_cbor::from_slice(&v).unwrap());
}

#[test]
#[cfg(all(not(feature = "dag_cbor"), not(feature = "pqc")))]
fn test_cidv0_serde_compact() {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let v = multi_cbor::to_vec(&v0).unwrap();
    assert_eq!(
        v,
        hex::decode("58221220e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e")
            .unwrap()
    );
    assert_eq!(v0, multi_cbor::from_slice(&v).unwrap());
}

#[test]
#[cfg(all(feature = "dag_cbor", not(feature = "pqc")))]
fn test_cidv0_serde_dag_cbor() {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let v = multi_cbor::to_vec(&v0).unwrap();
    assert_eq!(
        v,
        hex::decode(
            "d82a5823001220e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e"
        )
        .unwrap()
    );
    assert_eq!(v0, multi_cbor::from_slice(&v).unwrap());
}

#[test]
#[cfg(all(not(feature = "dag_cbor"), not(feature = "pqc")))]
fn test_cidv1_serde_compact() {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v1 = cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::Raw)
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let v = multi_cbor::to_vec(&v1).unwrap();
    assert_eq!(
        v,
        hex::decode("582401551220e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e")
            .unwrap()
    );
    assert_eq!(v1, multi_cbor::from_slice(&v).unwrap());
}

#[test]
#[cfg(all(feature = "dag_cbor", not(feature = "pqc")))]
fn test_cidv1_serde_dag_cbor() {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v1 = cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::Raw)
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let v = multi_cbor::to_vec(&v1).unwrap();
    assert_eq!(
        v,
        hex::decode(
            "d82a58250001551220e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e"
        )
        .unwrap()
    );
    assert_eq!(v1, multi_cbor::from_slice(&v).unwrap());
}

// the strict rules of the plain byte form, which the build without the
// `dag_cbor` feature carries

#[test]
#[cfg(all(not(feature = "dag_cbor"), not(feature = "pqc")))]
fn test_compact_carries_the_multiformats_bytes() {
    assert_tokens(
        &sample_cid().compact(),
        &[Token::BorrowedBytes(&SAMPLE_MULTIFORMATS)],
    );
}

#[test]
#[cfg(not(feature = "dag_cbor"))]
fn test_compact_rejects_a_cid_behind_the_multihash() {
    // The multiformats bytes of the sample CID, then a trailing byte: one
    // serialized value is one CID, and the bytes behind the multihash
    // reject
    let mut bytes = sample_cid_bytes();
    bytes.push(0xFF);
    let value = Value::Bytes(bytes.clone());
    let bytes = multi_cbor::to_vec(&value).unwrap();
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
#[cfg(not(feature = "dag_cbor"))]
fn test_compact_rejects_a_multihash_longer_than_the_input() {
    // The multiformats bytes of the sample CID with the last digest byte
    // dropped: the multihash length varint claims 32 bytes, but only 31
    // follow
    let mut bytes = sample_cid_bytes();
    bytes.pop();
    let value = Value::Bytes(bytes.clone());
    let bytes = multi_cbor::to_vec(&value).unwrap();
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
#[cfg(all(not(feature = "dag_cbor"), not(feature = "pqc")))]
fn test_compact_rejects_two_cids_in_one_value() {
    // The multiformats bytes of two CIDs concatenated are one truncated
    // digest of the first, whose decode rejects
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"multi");
    let second = cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::DagCbor)
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();
    let mut bytes = sample_cid_bytes();
    bytes.extend_from_slice(&Vec::<u8>::from(second)[..2]);
    let value = Value::Bytes(bytes.clone());
    let bytes = multi_cbor::to_vec(&value).unwrap();
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}
