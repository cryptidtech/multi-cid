// SPDX-License-Identifier: Apache-2.0
//! Cross-form tests: one build carries the multiformats byte form and the
//! sealed VBARE form, and each form keeps its own bytes
//!
//! This target needs the `multiformats` and `vbare` features. The two
//! forms can share a build only without the `serde` feature, which takes
//! exactly one wire form.
//!
//! The invariant of the two wire forms of a CID v1 holds on the codec
//! values and the multihash bytes: the multiformats bytes are the varint
//! of the version codec, the varint of the target codec, and the
//! multiformats bytes of the multihash, and the BARE body of the sealed
//! form carries the same two codec values, with the `data` holding the
//! sealed message of the nested multihash, whose two-byte version header
//! sits in front of the same multihash bytes. One sealed byte string
//! therefore carries two version headers, and the tests pin both sides of
//! that layout and reject the bytes of one form through the other form.
//! The invariant holds for a CID v1 only, whose multiformats bytes carry
//! the version and target codec varints; a CID v0 carries only the
//! multihash bytes.

use ::vbare::Bytes;
use multi_cid::prelude::*;
use multi_codec::Codec;
use multi_hash::{Builder, Multihash};
use multi_trait::{Null, TryDecodeFrom};

/// build a multihash of `data` with `codec`, streaming the data
fn streamed(codec: Codec, data: &[u8]) -> Multihash {
    let mut builder = Builder::new(codec).unwrap();
    builder.update(data);
    builder.try_build().unwrap()
}

/// the CID v1 of the sha2-256 multihash of `multihash`, targeting dag-cbor
fn sample_cid() -> Cid {
    cid::Builder::new(Codec::Cidv1)
        .with_target_codec(Codec::DagCbor)
        .with_hash(&streamed(Codec::Sha2256, b"multihash"))
        .try_build()
        .unwrap()
}

/// the sealed bytes of `sample_cid()`, with the nested multihash header at
/// the fifth and sixth byte
const SAMPLE_SEALED: [u8; 41] = [
    0x01, 0x00, 0x01, 0x71, 0x24, 0x01, 0x00, 0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72,
    0x58, 0x36, 0xa3, 0xaa, 0x2a, 0x58, 0x1c, 0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99,
    0xbc, 0x0e, 0x13, 0x1d, 0x9f, 0x3e, 0x2c, 0xbe, 0x47,
];

/// the multiformats bytes of `sample_cid()`: the varint of the CID v1
/// codec, the varint of the dag-cbor target codec, and the multihash bytes
const SAMPLE_MULTIFORMATS: [u8; 36] = [
    0x01, 0x71, 0x12, 0x20, 0x9c, 0xbc, 0x07, 0xc3, 0xf9, 0x91, 0x72, 0x58, 0x36, 0xa3, 0xaa, 0x2a,
    0x58, 0x1c, 0xa2, 0x02, 0x91, 0x98, 0xaa, 0x42, 0x0b, 0x9d, 0x99, 0xbc, 0x0e, 0x13, 0x1d, 0x9f,
    0x3e, 0x2c, 0xbe, 0x47,
];

#[test]
fn both_forms_round_trip_in_one_build() {
    for cid in [Cid::null(), sample_cid()] {
        // the multiformats form keeps its bytes and only its bytes
        let bytes: Vec<u8> = cid.clone().into();
        let (decoded, remaining) = Cid::try_decode_from(&bytes).unwrap();
        assert_eq!(decoded, cid);
        assert_eq!(remaining, b"");

        // the sealed form keeps its bytes and only its bytes
        let sealed = cid.seal();
        assert_eq!(Cid::open(&sealed).unwrap(), cid);
    }
}

#[test]
fn each_form_pins_its_own_bytes() {
    let cid = sample_cid();
    let multiformats: Vec<u8> = cid.clone().into();
    assert_eq!(
        multiformats, SAMPLE_MULTIFORMATS,
        "the multiformats bytes: the two codec varints and the multihash bytes"
    );
    assert_eq!(
        cid.seal(),
        SAMPLE_SEALED,
        "the sealed bytes: the version header, the two codec varints, the length varuint of the `data`, and the sealed multihash"
    );
}

#[test]
fn the_sealed_parts_carry_the_multiformats_parts() {
    // Behind the two-byte schema header the sealed body carries the two
    // codec varints of the multiformats bytes, and the `data` carries the
    // sealed multihash, whose two-byte version header sits in front of the
    // same multihash bytes
    for cid in [Cid::null(), sample_cid()] {
        let multiformats: Vec<u8> = cid.clone().into();
        let sealed = cid.seal();
        let body = CidVersioned::decode(Bytes::copy_from_slice(&sealed)).unwrap();

        // the two codec varints, behind the schema header
        assert_eq!(&sealed[2..4], &multiformats[0..2]);

        // the multihash bytes, behind the nested version header
        assert_eq!(&body.hash.as_ref()[2..], &multiformats[2..]);
    }
}

#[test]
fn the_sealed_data_is_the_sealed_multihash() {
    // The whole `data` of the body is the sealed message of the nested
    // multihash, so decoding the CID carries the nested version header and
    // decoding the multihash carries its own
    let cid = sample_cid();
    let mh = streamed(Codec::Sha2256, b"multihash");
    let body = CidVersioned::decode(Bytes::copy_from_slice(&cid.seal())).unwrap();
    assert_eq!(body.hash.as_ref(), &mh.seal()[..]);

    // opening the same bytes as a multihash gives the same multihash
    let hash = Multihash::open(&cid.seal()[5..]).unwrap();
    assert_eq!(hash, mh);
}

#[test]
fn each_form_keeps_its_own_framing() {
    let cid = sample_cid();
    let null = Cid::null();
    let multiformats: Vec<u8> = cid.clone().into();
    let null_multiformats: Vec<u8> = null.clone().into();
    let sealed = cid.seal();
    let null_sealed = null.seal();

    // the sealed form rejects the multiformats bytes: the two header bytes
    // of the sample CID name another schema version, and the truncated
    // body of the null CID has no target codec left behind the version
    // header
    assert!(Cid::open(&multiformats).is_err());
    assert!(Cid::open(&null_multiformats).is_err());

    // the multiformats form rejects the sealed bytes of the sample CID:
    // the version header bytes decode as the CID v1 codec and the identity
    // target codec, and the `data` varuint decodes as the length varint of
    // a multihash codec that claims a 113-byte digest behind 37 remaining
    // bytes
    assert!(Cid::try_decode_from(&sealed).is_err());

    // For the sealed bytes of the null CID, no rejection holds: they
    // decode to a different CID, whose multihash is the codec code one
    // with an empty digest, and which is not the null CID
    let (wrong, rest) = Cid::try_decode_from(&null_sealed).unwrap();
    assert_ne!(wrong, null);
    assert_ne!(rest, []);
}
