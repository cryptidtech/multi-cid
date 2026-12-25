// SPDX-License-Identifier: Apache-2.0
//! The serde pass of the multiformats wire form: the human-readable formats
//!
//! Human-readable formats carry the struct of the version, the codec name,
//! and the multihash, for example `version: 1`, `"dag-cbor"`, and
//! `"f12209cb..."` for the digest. The readable form does not depend on
//! the wire form.
//! This target needs the `serde` and `multiformats` features.
//!
//! The readable pins of this target also cover the readable serde form
//! before the split of the wire forms: the pins are verbatim from the
//! single-form implementation of multi-cid 0.4. The sha2-256 tests are
//! behind `#[cfg(not(feature = "pqc"))]`: under the `pqc` profile, the
//! multihash builders of the sub-384-bit codecs reject, and the sha3-512
//! and the null CID tests keep running.

use multi_hash::mh;
use multi_trait::Null;
use serde_test::{
    assert_de_tokens, assert_de_tokens_error, assert_tokens, Configure, Token,
};

// the readable pins, verbatim from the single-form implementation of
// multi-cid 0.4

#[test]
#[cfg(not(feature = "pqc"))]
fn test_cidv0_serde_encoded_string() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = multi_cid::cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build_legacy_encoded()
        .unwrap();

    assert_tokens(
        &v0.readable(),
        &[Token::BorrowedStr(
            "Qmdb16CztyugMSs5anEPrJ6bLeo39bTGcM13zNPqjqUidT",
        )],
    );
}

#[test]
#[cfg(not(feature = "pqc"))]
fn test_cidv0_serde_readable() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = multi_cid::cid::Builder::default()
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
#[cfg(not(feature = "pqc"))]
fn test_cidv0_serde_json() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = multi_cid::cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let s = serde_json::to_string(&v0).unwrap();
    assert_eq!(s, "{\"version\":0,\"encoding\":\"dag-pb\",\"hash\":{\"codec\":\"sha2-256\",\"hash\":\"f20e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e\"}}");
    assert_eq!(v0, serde_json::from_str(&s).unwrap());
}

#[test]
fn test_cidv1_serde_encoded_string() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha3512).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v1 = multi_cid::cid::Builder::new(multi_codec::Codec::Cidv1)
        .with_target_codec(multi_codec::Codec::DagCbor)
        .with_hash(&hasher.try_build().unwrap())
        .try_build_encoded()
        .unwrap();

    assert_tokens(
        &v1.readable(),
        &[Token::BorrowedStr(
            "zBwWX6osYqv4RE9txKLpnJsiQ9kKAdRhhkmeBvsQtFVw69VXwfhxiBxstMsNXbuhsCqKoppSS3GPKQBW3tWB4CtUNUTo3",
        )],
    );
}

#[test]
fn test_cidv1_serde_readable() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha3512).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v1 = multi_cid::cid::Builder::new(multi_codec::Codec::Cidv1)
        .with_target_codec(multi_codec::Codec::DagCbor)
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    assert_tokens(
        &v1.readable(),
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
            Token::BorrowedStr("f405792dad96085b6076b8e4e63b578c90d0336bcaadef4f24704df866149526a1e6d23f89e218ad3f6172a7e26e6e37a3dea728e5f232e41696ad286bcca9201be"),
            Token::StructEnd,
            Token::StructEnd,
        ],
    );
}

#[test]
fn test_null_cid_serde_readable() {
    let c = multi_cid::cid::Cid::null();
    assert_tokens(
        &c.readable(),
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
fn test_encoded_null_cid_serde_readable() {
    let c: multi_cid::cid::EncodedCid = multi_cid::cid::Cid::null().into();
    assert_tokens(&c.readable(), &[Token::BorrowedStr("z2UzHM")]);
}

// the readable form does not depend on the wire form

#[test]
#[cfg(not(feature = "pqc"))]
fn test_cidv1_json_round_trip() {
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha2256).unwrap();
    hasher.update(b"multihash");
    let cid = multi_cid::cid::Builder::new(multi_codec::Codec::Cidv1)
        .with_target_codec(multi_codec::Codec::DagCbor)
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();

    let s = serde_json::to_string(&cid).unwrap();
    let decoded: multi_cid::Cid = serde_json::from_str(&s).unwrap();
    assert_eq!(decoded, cid);
}

// CID-02 and CID-05: the readable visitor accepts only the v0 pair and
// CID v1. The non-0 versions 2 and 3 carry no producer (CID-05), and
// `x55` is the raw codec, which is no CID version at all (CID-02).

/// the readable hex of the sha2-256 digest of
/// `for great justice, move every zig!`
const SHA2_256_READABLE: &str =
    "f20e28c7aeb3a876b25ed822472e47a696fe25214c1672f0972195f9b64eea41e7e";

/// the readable tokens of the struct with `version` as the version codec
fn readable_tokens(version: u64) -> [Token; 13] {
    [
        Token::Struct {
            name: "cid",
            len: 3,
        },
        Token::BorrowedStr("version"),
        Token::U64(version),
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
        Token::BorrowedStr(SHA2_256_READABLE),
        Token::StructEnd,
        Token::StructEnd,
    ]
}

#[test]
#[cfg(not(feature = "pqc"))]
fn test_readable_rejects_a_non_cid_version() {
    for version in [2_u64, 3, 85] {
        assert_de_tokens_error::<serde_test::Readable<multi_cid::Cid>>(
            &readable_tokens(version),
            "Unknown Cid version",
        );
    }
}

#[test]
#[cfg(not(feature = "pqc"))]
fn test_readable_accepts_the_v0_pair() {
    // the control: the same struct with the v0 version decodes as the v0
    // pair of dag-pb and the sha2-256 digest of 32 octets
    let mut hasher = mh::Builder::new(multi_codec::Codec::Sha2256).unwrap();
    hasher.update(b"for great justice, move every zig!");
    let v0 = multi_cid::cid::Builder::default()
        .with_hash(&hasher.try_build().unwrap())
        .try_build()
        .unwrap();
    assert_de_tokens(&v0.readable(), &readable_tokens(0));
}

#[test]
#[cfg(not(feature = "pqc"))]
fn test_readable_rejects_a_broken_v0_pair() {
    // CID-02: a v0 CID carries the dag-pb target and the v0 hash rule, so
    // the readable struct with a raw encoding rejects
    assert_de_tokens_error::<serde_test::Readable<multi_cid::Cid>>(
        &[
            Token::Struct {
                name: "cid",
                len: 3,
            },
            Token::BorrowedStr("version"),
            Token::U64(0),
            Token::BorrowedStr("encoding"),
            Token::BorrowedStr("raw"),
            Token::BorrowedStr("hash"),
            Token::Struct {
                name: "multihash",
                len: 2,
            },
            Token::BorrowedStr("codec"),
            Token::BorrowedStr("sha2-256"),
            Token::BorrowedStr("hash"),
            Token::BorrowedStr(SHA2_256_READABLE),
            Token::StructEnd,
            Token::StructEnd,
        ],
        "Unknown Cid version",
    );
}
