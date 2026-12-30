// SPDX-License-Identifier: Apache-2.0
//! The `pqc` build profile of multi-cid
//!
//! The `pqc` feature forwards to `multi-hash/pqc`. With the profile on,
//! `multi_hash::Builder::new` accepts only the 384-bit and 512-bit digest
//! codecs, and a Blake3 or Shake256 digest carries 48 or 64 octets. A CID
//! stores the `Multihash` that the caller computes, so the crate adds no
//! digest gate of its own: the rejection happens where the multihash is
//! built, and the decode of a CID whose multihash carries a sub-384-bit
//! codec stays permissive. This target needs the `pqc`, `serde`,
//! `multiformats`, and `dag_cbor` features.

use multi_cid::{cid, Cid};
use multi_codec::Codec;
use multi_hash::Builder;
use multi_trait::TryDecodeFrom;
use multi_util::CodecInfo;
use serde_test::{assert_tokens, Configure, Token};

/// the readable hex of the sha3-512 multihash of
/// `for great justice, move every zig!`,
/// as the readable serde form writes it
const SHA3_512_READABLE: &str = "f405792dad96085b6076b8e4e63b578c90d0336bcaadef4f24704df866149526a1e6d23f89e218ad3f6172a7e26e6e37a3dea728e5f232e41696ad286bcca9201be";

/// build a multihash of `data` with sha3-512, streaming the data
fn sha3_512(data: &[u8]) -> multi_hash::Multihash {
    let mut hasher = Builder::new(Codec::Sha3512).unwrap();
    hasher.update(data);
    hasher.try_build().unwrap()
}

/// the CID v1 of the sha3-512 multihash of `data`, targeting dag-cbor
fn sample_cid(data: &[u8]) -> Cid {
    cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::DagCbor)
        .with_hash(&sha3_512(data))
        .try_build()
        .unwrap()
}

// the multiformats round trip

#[test]
fn test_cid_over_sha3_512_round_trips() {
    let cid = sample_cid(b"for great justice, move every zig!");

    // the multiformats bytes: the varint of the CID v1 codec, the varint
    // of the dag-cbor target codec, and the multihash bytes of the sha3-512
    // digest: the codec varint `14`, the length varint `64`, and the 64
    // digest octets
    let bytes: Vec<u8> = cid.clone().into();
    assert_eq!(&bytes[..4], &[0x01, 0x71, 0x14, 0x40]);
    // the two codec varints, the two multihash header bytes, and the 64
    // digest octets
    assert_eq!(bytes.len(), 2 + 2 + 64);

    // the strict decode at the start of the bytes
    let (decoded, remaining) = Cid::try_decode_from(&bytes).unwrap();
    assert_eq!(decoded, cid);
    assert_eq!(remaining, b"");

    // the plain TryFrom decode
    assert_eq!(Cid::try_from(bytes.as_ref()).unwrap(), cid);
}

// the multi-hash rejection under the profile

#[test]
fn test_cid_over_a_sub_384_bit_digest_rejects() {
    // `pqc` forwards to `multi-hash/pqc`: the sha2-256 digest rejects
    // where the multihash is built, before any CID carries it
    let err = Builder::new(Codec::Sha2256).unwrap_err();
    assert!(matches!(err, multi_hash::Error::UnsupportedHash { .. }));
    assert_eq!(err.kind(), "UnsupportedHash");
    assert!(
        err.to_string()
            .contains("not a supported cryptographic hash algorithm"),
        "unexpected message: {err}"
    );

    // the same rejection reads as the `Multihash` variant of the crate
    // error on a CID build path
    let err = multi_cid::Error::from(err);
    assert!(matches!(err, multi_cid::Error::Multihash(_)));
    assert_eq!(err.kind(), "Multihash");
}

// the serde round trips

#[test]
fn test_readable_serde_round_trip() {
    let cid = sample_cid(b"for great justice, move every zig!");

    // the readable form is the struct of the version, the codec name, and
    // the multihash; the outer struct wraps the pinned multihash struct
    assert_tokens(
        &cid.clone().readable(),
        &[
            Token::Struct {
                name: "cid",
                len: 3,
            },
            Token::BorrowedStr("version"),
            Token::U64(1),
            Token::BorrowedStr("encoding"),
            Token::BorrowedStr("dag-cbor"),
            Token::BorrowedStr("hash"),
            Token::Struct {
                name: "multihash",
                len: 2,
            },
            Token::BorrowedStr("codec"),
            Token::BorrowedStr("sha3-512"),
            Token::BorrowedStr("hash"),
            Token::BorrowedStr(SHA3_512_READABLE),
            Token::StructEnd,
            Token::StructEnd,
        ],
    );

    // the JSON round trip
    let s = serde_json::to_string(&cid).unwrap();
    assert_eq!(
        s,
        "{\"version\":1,\"encoding\":\"dag-cbor\",\"hash\":{\"codec\":\"sha3-512\",\"hash\":\"f405792dad96085b6076b8e4e63b578c90d0336bcaadef4f24704df866149526a1e6d23f89e218ad3f6172a7e26e6e37a3dea728e5f232e41696ad286bcca9201be\"}}"
    );
    assert_eq!(serde_json::from_str::<Cid>(&s).unwrap(), cid);
}

#[test]
fn test_binary_serde_round_trip() {
    let cid = sample_cid(b"for great justice, move every zig!");
    let bytes = multi_cbor::to_vec(&cid).unwrap();

    // the binary serde bytes carry the IPLD DAG-CBOR tag 42 envelope: the
    // tag header `d8 2a`, the byte string header of the 69 payload bytes
    // (`58 45`), the identity codec varint `00`, and the 68 multiformats
    // bytes of the CID: the version codec, the target codec, and the
    // sha3-512 multihash
    assert_eq!(
        &bytes[..9],
        &[0xd8, 0x2a, 0x58, 0x45, 0x00, 0x01, 0x71, 0x14, 0x40]
    );
    assert_eq!(bytes.len(), 9 + 64);

    let decoded: Cid = multi_cbor::from_slice(&bytes).unwrap();
    assert_eq!(decoded, cid);
}

// the decode stays permissive under the profile

#[test]
fn test_decode_stays_permissive_for_a_sub_384_codec() {
    // a multihash of a sub-384-bit codec decodes from bytes under the
    // profile: only the builders reject, so old data keeps parsing
    let cid_bytes = {
        let mut bytes = vec![0x01, 0x55, 0x12, 0x20];
        bytes.extend_from_slice(&[0x5a; 32]);
        bytes
    };
    let (decoded, remaining) = Cid::try_decode_from(&cid_bytes).unwrap();
    assert_eq!(remaining, b"");
    assert_eq!(decoded.codec(), Codec::Cidv1);
    // CID-08: the fields are `pub(crate)`, so the outside reads go
    // through the documented getters
    assert_eq!(decoded.target_codec(), Codec::Raw);
    assert_eq!(decoded.hash().codec(), Codec::Sha2256);
}
