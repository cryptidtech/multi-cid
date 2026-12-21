// SPDX-License-Identifier: Apache-2.0
//! The sealed VBARE wire form without serde: `seal` and `open`, the
//! versioned envelope, the rejection rules, and the layout of the schemas
//!
//! The sealed bytes of a CID are the schema version as a little-endian
//! `u16` of two bytes, and then the BARE body: the `uint` varint of the
//! version codec, the `uint` varint of the target codec, and the `data` of
//! the sealed message of the nested multihash, with its own version
//! header. This target needs the `vbare` feature.

use ::vbare::Bytes;
use multi_cid::prelude::*;
use multi_codec::Codec;
use multi_hash::{Builder, Multihash};
use multi_trait::Null;

/// build a CID v1 of the multihash `hash`, targeting `target`
fn v1(target: Codec, hash: &Multihash) -> Cid {
    cid::Builder::new(Codec::Cidv1)
        .with_target_codec(target)
        .with_hash(hash)
        .try_build()
        .unwrap()
}

/// build a multihash of `data` with `codec`, streaming the data
fn streamed(codec: Codec, data: &[u8]) -> Multihash {
    let mut builder = Builder::new(codec).unwrap();
    builder.update(data);
    builder.try_build().unwrap()
}

/// the CID v1 of the sha2-256 multihash of `multihash`, targeting dag-cbor
fn sample_cid() -> Cid {
    v1(Codec::DagCbor, &streamed(Codec::Sha2256, b"multihash"))
}

/// the sealed bytes of `sample_cid()`: the two-byte version header, the
/// varint `01` of the CID v1 codec, the varint `71` of the target codec,
/// the varuint `24` of the 36 hash bytes, and the sealed multihash, which
/// carries the nested multihash version header at the fifth and sixth byte
const SAMPLE_SEALED: [u8; 41] = [
    0x01, 0x00, 0x01, 0x71, 0x24, 0x01, 0x00, 0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72,
    0x58, 0x36, 0xa3, 0xaa, 0x2a, 0x58, 0x1c, 0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99,
    0xbc, 0x0e, 0x13, 0x1d, 0x9f, 0x3e, 0x2c, 0xbe, 0x47,
];

// the sealed pins

#[test]
fn test_sample_sealed_bytes() {
    // The two-byte version header, the two codec varints, the length
    // varuint of the `data`, the nested multihash header, the varint of
    // the codec and the digest length, and the 32 digest bytes
    let sealed = sample_cid().seal();
    assert_eq!(sealed[..2], [0x01, 0x00]);
    assert_eq!(sealed[2], 0x01); // CID v1
    assert_eq!(sealed[3], 0x71); // dag-cbor target
    assert_eq!(sealed[4], 0x24); // 36 hash bytes
    assert_eq!(&sealed[5..7], &[0x01, 0x00]); // the nested multihash header
    assert_eq!(sealed[7], 0x12); // sha2-256
    assert_eq!(sealed[8], 0x20); // 32 digest bytes
    assert_eq!(sealed, SAMPLE_SEALED);
}

#[test]
fn test_null_sealed_bytes() {
    // The two-byte version header, the CID v1 codec varint, the identity
    // target varint, the length varuint of the four hash bytes, and the
    // sealed multihash of the null digest: its version header and the two
    // bytes of the identity codec and the empty digest
    let sealed = Cid::null().seal();
    assert_eq!(
        sealed,
        [0x01, 0x00, 0x01, 0x00, 0x04, 0x01, 0x00, 0x00, 0x00]
    );
}

#[test]
fn test_sha2_512_sealed_bytes() {
    // A longer digest length changes nested multihash varints: sha2-512 of
    // `multihash` has a 64-byte digest, so the `data` carries 68 bytes and
    // its length varuint stays one byte
    let mh = streamed(Codec::Sha2512, b"multihash");
    let cid = v1(Codec::Raw, &mh);
    let sealed = cid.seal();
    let sealed_mh = mh.seal();
    assert_eq!(sealed[..2], [0x01, 0x00]);
    assert_eq!(sealed[2], 0x01); // CID v1
    assert_eq!(sealed[3], 0x55); // raw target
    assert_eq!(sealed[4], 0x44); // 68 hash bytes
    assert_eq!(&sealed[5..7], &[0x01, 0x00]); // the nested multihash header
    assert_eq!(sealed[7], 0x13); // sha2-512 is code 0x13
    assert_eq!(sealed[8], 0x40); // 64 digest bytes
    assert_eq!(sealed.len(), 2 + 1 + 1 + 1 + 68);
    assert_eq!(&sealed[5..], &sealed_mh[..]);
}

// the envelope gives the same bytes and decodes them

#[test]
fn test_envelope_gives_the_sealed_bytes() {
    let cid = sample_cid();
    let mh = streamed(Codec::Sha2256, b"multihash");
    let body = cid_v1::Cid {
        codec: u64::from(Codec::Cidv1),
        target_codec: u64::from(Codec::DagCbor),
        hash: Bytes::copy_from_slice(&mh.seal()),
    };
    let sealed = CidVersioned::seal_to_vec(&body, SCHEMA_VERSION).unwrap();
    assert_eq!(sealed, cid.seal());
}

#[test]
fn test_envelope_decodes_the_sealed_bytes() {
    let cid = sample_cid();
    // `decode` returns the latest body: the generated `Cid` message, whose
    // `hash` carries the sealed bytes of the nested multihash
    let body = CidVersioned::decode(Bytes::copy_from_slice(&cid.seal())).unwrap();
    assert_eq!(body.codec, u64::from(Codec::Cidv1));
    assert_eq!(body.target_codec, u64::from(Codec::DagCbor));
    assert_eq!(
        body.hash.as_ref(),
        &streamed(Codec::Sha2256, b"multihash").seal()[..]
    );
}

#[test]
fn test_envelope_views_the_sealed_bytes_in_place() {
    let cid = sample_cid();
    let view = CidVersioned::open(Bytes::copy_from_slice(&cid.seal())).unwrap();
    let body = view.get();
    assert_eq!(body.codec(), u64::from(Codec::Cidv1));
    assert_eq!(body.target_codec(), u64::from(Codec::DagCbor));
    assert_eq!(
        body.hash(),
        &streamed(Codec::Sha2256, b"multihash").seal()[..]
    );
}

// the generated module carries the schema type

#[test]
fn test_generated_module_carries_the_schema_type() {
    // The build script compiles `cid/v1.bare` into `cid_v1`; its body
    // carries the codec codes and the sealed bytes of the hash as plain
    // values
    let mh = streamed(Codec::Sha2256, b"multihash");
    let body = cid_v1::Cid {
        codec: u64::from(Codec::Cidv1),
        target_codec: u64::from(Codec::DagCbor),
        hash: Bytes::copy_from_slice(&mh.seal()),
    };
    assert_eq!(body.codec, u64::from(Codec::Cidv1));
    assert_eq!(body.target_codec, u64::from(Codec::DagCbor));
    assert_eq!(body.hash.as_ref(), &mh.seal()[..]);
}

// seal and open round trip

#[test]
fn test_sha2_256_seal_open_round_trip() {
    let cid = sample_cid();
    assert_eq!(Cid::open(&cid.seal()).unwrap(), cid);
}

#[test]
fn test_null_seal_open_round_trip() {
    let cid = Cid::null();
    assert_eq!(Cid::open(&cid.seal()).unwrap(), cid);
}

#[test]
fn test_seal_open_round_trip_all_lengths() {
    // Every digest length of the sha2 and sha3 families crosses the sealed
    // form, and so do target codec codes of one and more varint bytes
    for &codec in &[
        Codec::Sha2224,
        Codec::Sha2256,
        Codec::Sha2384,
        Codec::Sha2512,
        Codec::Sha3224,
        Codec::Sha3256,
        Codec::Sha3384,
        Codec::Sha3512,
    ] {
        for &target in &[Codec::DagCbor, Codec::Blake2S256] {
            let cid = v1(target, &streamed(codec, b"multihash"));
            assert_eq!(
                Cid::open(&cid.seal()).unwrap(),
                cid,
                "codec {codec:?}, target {target:?}"
            );
        }
    }
}

#[test]
fn test_seal_open_round_trip_legacy_target() {
    // A CID whose target codec is a codec with code above one varint byte
    // seals and opens the same
    let cid = v1(Codec::Blake2S256, &streamed(Codec::Sha2224, b"multihash"));
    assert_eq!(Cid::open(&cid.seal()).unwrap(), cid);
}

#[test]
fn test_with_hash_seal_open_round_trip() {
    // A digest computed outside the builder seals and opens the same, with
    // no field of the schema changing it
    let cid = v1(
        Codec::DagCbor,
        &Builder::new(Codec::Sha2256)
            .unwrap()
            .with_hash(vec![0x5Au8; 32])
            .try_build()
            .unwrap(),
    );
    assert_eq!(Cid::open(&cid.seal()).unwrap(), cid);
}

// the rejection rules of the sealed framing

#[test]
fn test_rejects_a_truncated_header() {
    assert!(Cid::open(&[0x01]).is_err());
    assert!(Cid::open(&[0x01, 0x00]).is_err());
}

#[test]
fn test_rejects_an_unknown_version() {
    let mut sealed = Cid::null().seal();
    sealed[0] = 0x02;
    assert!(Cid::open(&sealed).is_err());
    // version zero is not a version
    let mut sealed = Cid::null().seal();
    sealed[0] = 0x00;
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_trailing_bytes_behind_the_body() {
    let mut sealed = Cid::null().seal();
    sealed.push(0xFF);
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_a_non_shortest_codec_varint() {
    // The shortest form of the CID v1 code is one byte; the padded form of
    // two bytes rejects
    let sealed = vec![0x01, 0x00, 0x92, 0x00, 0x71, 0x04, 0x01, 0x00, 0x00, 0x00];
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_a_varint_above_64_bits() {
    // An eleven-byte codec varint cannot fit 64 bits
    let mut sealed = vec![0x01, 0x00];
    sealed.extend_from_slice(&[0xFF; 11]);
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_a_multihash_longer_than_the_input() {
    // The BARE `data` claims 36 multihash bytes, but the body stops one
    // digest byte early
    let sealed = sample_cid().seal();
    assert!(Cid::open(&sealed[..sealed.len() - 1]).is_err());
}

#[test]
fn test_rejects_an_unknown_codec() {
    // A well-formed envelope whose CID codec code is the largest `u64`
    // rejects, even though the framing carries it
    let mut sealed = vec![0x01, 0x00];
    sealed.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]);
    sealed.extend_from_slice(&SAMPLE_SEALED[3..]);
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_an_unknown_target_codec() {
    // The target codec rejects the same way
    let mut sealed = vec![0x01, 0x00, 0x01];
    sealed.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]);
    sealed.extend_from_slice(&SAMPLE_SEALED[4..]);
    assert!(Cid::open(&sealed).is_err());
}

#[test]
fn test_rejects_a_nested_multihash_that_does_not_open() {
    // The CID framing is well formed, and the `data` carries a sealed
    // multihash whose length varint claims a 48-byte digest but holds four
    // bytes, which the nested multihash rejects
    let mut sealed = vec![0x01, 0x00, 0x01, 0x71, 0x08, 0x01, 0x00, 0x12, 0x30];
    sealed.extend_from_slice(&[0xA5; 4]);
    assert!(Cid::open(&sealed).is_err());
}

// the layout of the schemas

#[test]
fn test_schema_folders_are_top_level_types() {
    // Exactly one top-level type: every folder of the schemas directory is
    // one top-level type of the schema documents
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schemas")
        .join("vbare");
    let mut found = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    found.sort();
    assert_eq!(found, vec!["cid".to_string()]);
}

#[test]
fn test_schema_versions_start_at_one_with_no_gap() {
    // The versions of each folder run from `v1.bare` with no gap
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schemas")
        .join("vbare")
        .join("cid");
    let mut files = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    files.sort();
    assert_eq!(files, vec!["v1.bare".to_string()]);
}
