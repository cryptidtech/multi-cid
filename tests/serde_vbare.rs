// SPDX-License-Identifier: Apache-2.0
//! The serde pass of the sealed VBARE wire form
//!
//! Binary formats carry the sealed bytes of a CID: the two-byte
//! little-endian schema version, then the BARE body of the CID, which is
//! the `uint` varint of the version codec, the `uint` varint of the target
//! codec, and the `data` of the sealed message of the nested multihash,
//! with its own version header. One sealed message is one CID: trailing
//! bytes, an unsupported version, a varint that is not in its shortest
//! form, a varint above 64 bits, a truncated header, a truncated nested
//! multihash, or a codec that the table does not know reject. Human
//! readable formats carry the struct of the version, the codec name, and
//! the multihash, the readable form of every build. This target needs the
//! `serde` and `vbare` features.

use multi_cbor::value::Value;
use multi_cid::{cid, Cid};
use multi_codec::Codec;
use multi_hash::Builder;
use multi_trait::Null;
use serde::{Deserialize, Serialize};
use serde_test::{assert_tokens, Configure, Token};

/// build a multihash of `data` with sha2-256, streaming the data
fn sha2_256(data: &[u8]) -> multi_hash::Multihash {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(data);
    hasher.try_build().unwrap()
}

/// the CID v1 of the sha2-256 multihash of `multihash`, targeting dag-cbor
fn sample_cid() -> Cid {
    cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::DagCbor)
        .with_hash(&sha2_256(b"multihash"))
        .try_build()
        .unwrap()
}

/// the sealed bytes of `sample_cid()`: the two-byte version header, the
/// varint `01` of the CID v1 codec, the varint `71` of the target codec,
/// the varuint `24` of the 36 hash bytes, and the 36 bytes of the sealed
/// multihash, which carry the two-byte multihash version header at the
/// fifth and sixth byte
const SAMPLE_SEALED: [u8; 41] = [
    0x01, 0x00, 0x01, 0x71, 0x24, 0x01, 0x00, 0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72,
    0x58, 0x36, 0xa3, 0xaa, 0x2a, 0x58, 0x1c, 0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99,
    0xbc, 0x0e, 0x13, 0x1d, 0x9f, 0x3e, 0x2c, 0xbe, 0x47,
];

/// the sealed bytes of the null CID: the two-byte version header, the
/// varint `01` of the CID v1 codec, the varint `00` of the identity target
/// codec, the varuint `04` of the 4 hash bytes, and the sealed multihash
/// of the null digest, which is its version header and two bytes
const NULL_SEALED: [u8; 9] = [0x01, 0x00, 0x01, 0x00, 0x04, 0x01, 0x00, 0x00, 0x00];

/// wrap the bytes in a CBOR byte string, the shape the binary serde form
/// reads in every format that carries byte strings
fn byte_string(bytes: Vec<u8>) -> Vec<u8> {
    multi_cbor::to_vec(&Value::Bytes(bytes)).unwrap()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Wrapper {
    v: Cid,
}

// the sealed pins

#[test]
fn test_sample_sealed_tokens() {
    // The nested multihash header of two bytes sits behind the length
    // varint of the `data`, at the fifth and sixth byte of the message
    assert_eq!(&SAMPLE_SEALED[5..7], &[0x01, 0x00]);
    assert_tokens(
        &sample_cid().compact(),
        &[Token::BorrowedBytes(&SAMPLE_SEALED)],
    );
}

#[test]
fn test_null_sealed_tokens() {
    assert_tokens(
        &cid::Cid::null().compact(),
        &[Token::BorrowedBytes(&NULL_SEALED)],
    );
}

// the readable form stays the same

#[test]
fn test_readable_v0_stays_the_same() {
    let mut hasher = Builder::new(Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    assert_tokens(
        &v0.readable(),
        &[
            Token::Struct {
                name: "cid",
                len: 3,
            },
            Token::BorrowedStr("version"),
            Token::U64(0),
            Token::BorrowedStr("encoding"),
            Token::BorrowedStr("dag-pb"),
            Token::BorrowedStr("hash"),
            Token::Struct {
                name: "multihash",
                len: 2,
            },
            Token::BorrowedStr("codec"),
            Token::BorrowedStr("sha2-256"),
            Token::BorrowedStr("hash"),
            Token::BorrowedStr(
                "f20e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e",
            ),
            Token::StructEnd,
            Token::StructEnd,
        ],
    );
}

#[test]
fn test_readable_null_stays_the_same() {
    assert_tokens(
        &cid::Cid::null().readable(),
        &[
            Token::Struct {
                name: "cid",
                len: 3,
            },
            Token::BorrowedStr("version"),
            Token::U64(1),
            Token::BorrowedStr("encoding"),
            Token::BorrowedStr("identity"),
            Token::BorrowedStr("hash"),
            Token::Struct {
                name: "multihash",
                len: 2,
            },
            Token::BorrowedStr("codec"),
            Token::BorrowedStr("identity"),
            Token::BorrowedStr("hash"),
            Token::BorrowedStr("f00"),
            Token::StructEnd,
            Token::StructEnd,
        ],
    );
}

#[test]
fn test_json_round_trip() {
    let w1 = Wrapper { v: sample_cid() };
    let text = serde_json::to_string(&w1).unwrap();
    let w2: Wrapper = serde_json::from_str(&text).unwrap();
    assert_eq!(w1, w2);
}

// the binary formats carry the sealed bytes

#[test]
fn test_cbor_carries_the_sealed_bytes() {
    // 41 bytes sit behind the extended-length header `58 29` in CBOR
    let mut sealed = vec![0x58, 0x29];
    sealed.extend_from_slice(&SAMPLE_SEALED);
    assert_eq!(multi_cbor::to_vec(&sample_cid()).unwrap(), sealed);
}

#[test]
fn test_cbor_carries_the_sealed_null() {
    // 9 bytes sit behind the one-byte length header `49` in CBOR
    let mut sealed = vec![0x49];
    sealed.extend_from_slice(&NULL_SEALED);
    assert_eq!(multi_cbor::to_vec(&cid::Cid::null()).unwrap(), sealed);
}

#[test]
fn test_cbor_round_trip() {
    let w1 = Wrapper { v: sample_cid() };
    let bytes = multi_cbor::to_vec(&w1).unwrap();
    let w2: Wrapper = multi_cbor::from_slice(&bytes).unwrap();
    assert_eq!(w1, w2);
}

// the rejection rules of the sealed framing

#[test]
fn test_cbor_rejects_the_bare_body() {
    // The body without the schema version header is truncated input
    let bytes = byte_string(SAMPLE_SEALED[2..].to_vec());
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_an_unknown_version() {
    let mut sealed = vec![0x02, 0x00];
    sealed.extend_from_slice(&SAMPLE_SEALED[2..]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_version_zero() {
    let mut sealed = SAMPLE_SEALED;
    sealed[0] = 0x00;
    let bytes = byte_string(sealed.to_vec());
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_a_non_shortest_codec_varint() {
    // The shortest form of the CID v1 code is one byte; the padded form of
    // two bytes rejects
    let mut sealed = vec![0x01, 0x00, 0x92, 0x00];
    sealed.extend_from_slice(&SAMPLE_SEALED[3..]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_a_varint_above_64_bits() {
    // An eleven-byte codec varint cannot fit 64 bits: the eleventh byte of
    // a 64-bit BARE varint carries two high bits at most
    let mut sealed = vec![0x01, 0x00];
    sealed.extend_from_slice(&[0xFF; 11]);
    sealed.push(0x71);
    sealed.extend_from_slice(&SAMPLE_SEALED[4..]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_a_multihash_longer_than_the_input() {
    // The BARE `data` claims 36 multihash bytes, but the body stops one
    // digest byte early
    let bytes = byte_string(SAMPLE_SEALED[..SAMPLE_SEALED.len() - 1].to_vec());
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_trailing_bytes_behind_the_body() {
    // The sealed message of the null CID, then a trailing byte
    let mut sealed = NULL_SEALED.to_vec();
    sealed.push(0xFF);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_a_nested_multihash_that_does_not_open() {
    // The CID framing is well formed, and the `data` carries a sealed
    // multihash whose length varint claims a 48-byte digest but holds four
    // bytes, which the nested multihash rejects
    let mut sealed = vec![0x01, 0x00, 0x01, 0x71, 0x08, 0x01, 0x00, 0x12, 0x30];
    sealed.extend_from_slice(&[0xA5; 4]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_an_unknown_codec() {
    // A well-formed envelope whose codec code is the largest `u64`
    // rejects, even though the framing carries it: the code takes one
    // ten-byte varint
    let mut sealed = vec![0x01, 0x00];
    sealed.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]);
    sealed.extend_from_slice(&SAMPLE_SEALED[3..]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}

#[test]
fn test_cbor_rejects_an_unknown_target_codec() {
    // The target codec rejects the same way when the framing carries its
    // largest `u64` code
    let mut sealed = vec![0x01, 0x00, 0x01];
    sealed.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]);
    sealed.extend_from_slice(&SAMPLE_SEALED[4..]);
    let bytes = byte_string(sealed);
    assert!(multi_cbor::from_slice::<Cid>(&bytes).is_err());
}
