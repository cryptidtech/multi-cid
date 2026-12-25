// SPDX-License-Identifier: Apache-2.0
//! The multiformats wire form of [`crate::Cid`]: the unsigned varint of the
//! version codec, the unsigned varint of the target codec, and the
//! multiformats bytes of the multihash
//!
//! Present only with the `multiformats` feature. This module holds every
//! `multi-trait` impl of [`Cid`] and the multiformats byte conversions. A
//! CID v0 carries no version and target codec varints; its bytes are only
//! the multiformats bytes of its multihash. With the `serde` feature, the
//! binary serde form of a CID is these bytes, strict about trailing data,
//! and with the `dag_cbor` feature it is the IPLD DAG-CBOR tag 42 envelope
//! over them.
//!
//! ```
//! # #[cfg(not(feature = "pqc"))] {
//! use multi_codec::Codec;
//! use multi_cid::{cid, Cid};
//! use multi_hash::Builder;
//! use multi_trait::TryDecodeFrom;
//!
//! let mut builder = Builder::new(Codec::Sha2256).unwrap();
//! builder.update(b"multihash");
//! let cid = cid::Builder::new(Codec::Cidv1)
//!     .with_target_codec(Codec::DagCbor)
//!     .with_hash(&builder.try_build().unwrap())
//!     .try_build()
//!     .unwrap();
//!
//! // The multiformats bytes of a CID v1: the varint of the Cid version
//! // codec, the varint of the target codec, and the multihash bytes
//! let bytes: Vec<u8> = cid.clone().into();
//! assert_eq!(&bytes[..2], &[0x01, 0x71]);
//!
//! // Decode the value at the start of the bytes
//! let (decoded, remaining) = Cid::try_decode_from(&bytes).unwrap();
//! assert_eq!(decoded, cid);
//! assert_eq!(remaining, b"");
//! # }
//! # Ok::<(), multi_cid::Error>(())
//! ```

use crate::{Cid, Error};
use multi_codec::Codec;
use multi_hash::Multihash;
use multi_trait::{EncodeInto, EncodeIntoBuffer, TryDecodeFrom};
use multi_util::CodecInfo;

/// The multiformats bytes of `value`: the varint of the version codec, the
/// varint of the target codec, and the multiformats bytes of the multihash,
/// exactly as the binary serde form writes them
///
/// A CID v0 carries no version and target codec varints; its bytes are only
/// the multiformats bytes of its multihash.
#[cfg(feature = "serde")]
pub(crate) fn to_wire(value: &Cid) -> Vec<u8> {
    value.clone().into()
}

/// The CID of one multiformats byte string, exactly as the binary serde
/// form reads it
///
/// One serialized value is exactly one CID, so an input that carries bytes
/// behind the multihash rejects. With the `dag_cbor` feature the binary
/// serde form reads the IPLD DAG-CBOR tag 42 envelope instead, whose decode
/// carries its own rules, so this decode carries only the builds without
/// the `dag_cbor` feature.
///
/// # Errors
///
/// Returns the errors of the [`TryDecodeFrom`] decode of a CID: a malformed
/// varint, an unknown codec, or a digest length above the remaining buffer,
/// and [`multi_codec::Error::TrailingData`] for an input that continues
/// after the multihash.
#[cfg(all(feature = "serde", not(feature = "dag_cbor")))]
pub(crate) fn from_wire(bytes: &[u8]) -> Result<Cid, Error> {
    decode_exact(bytes)
}

/// Serialize the multiformats bytes of a CID
impl From<Cid> for Vec<u8> {
    fn from(cid: Cid) -> Self {
        let mut v = Self::default();
        // if we're not a v0 Cid, add in the version and the encoding codec
        if cid.codec() != Codec::Identity {
            // add in the Cid codec
            let codec_bytes: Self = cid.codec.into();
            v.extend_from_slice(&codec_bytes);
            // add in the target encoding codec
            let target_bytes: Self = cid.target_codec.into();
            v.extend_from_slice(&target_bytes);
        }
        // add in the multihash data
        let hash_bytes: Self = cid.hash.into();
        v.extend_from_slice(&hash_bytes);
        v
    }
}

impl EncodeInto for Cid {
    fn encode_into(&self) -> Vec<u8> {
        self.clone().into()
    }
}

impl EncodeIntoBuffer for Cid {
    fn encode_into_buffer(&self, buffer: &mut Vec<u8>) {
        buffer.extend_from_slice(&self.clone().encode_into());
    }
}

/// Try to deserialize a CID from the multiformats bytes, rejecting bytes
/// behind the CID
///
/// One input of this form carries exactly one CID, so the bytes behind the
/// multihash reject with [`multi_codec::Error::TrailingData`]. Callers
/// parsing a byte stream that may carry trailing data use
/// [`TryDecodeFrom`], which decodes the first value and returns the rest.
impl<'a> TryFrom<&'a [u8]> for Cid {
    type Error = Error;

    fn try_from(s: &'a [u8]) -> Result<Self, Self::Error> {
        decode_exact(s)
    }
}

/// Try to deserialize a CID from a byte slice and also return the position
/// in the byte slice after the value
impl<'a> TryDecodeFrom<'a> for Cid {
    type Error = Error;

    fn try_decode_from(bytes: &'a [u8]) -> Result<(Self, &'a [u8]), Self::Error> {
        // decode the codec at the start
        let (codec, ptr) = Codec::try_decode_from(bytes)?;
        let (codec, target_codec, hash, ptr) = if codec == Codec::Cidv1 {
            // the only modern CID version: the non-standard Cidv2 and
            // Cidv3 sigils carry no producer and reject (CID-05)

            // decode the target encoding codec
            let (target_codec, ptr) = Codec::try_decode_from(ptr)?;

            // decode the multihash
            let (hash, ptr) = Multihash::try_decode_from(ptr)?;

            (codec, target_codec, hash, ptr)
        } else {
            // CID v0: the bytes are just the multiformats bytes of the
            // multihash, so the v0 form has no version and target
            // codec varints
            let (hash, ptr) = Multihash::try_decode_from(bytes)?;

            (Codec::Identity, Codec::DagPb, hash, ptr)
        };

        // the version rules of the CID pair: the v0 form pins dag-pb and
        // the sha2-256 digest of 32 octets (CID-01), and every codec that
        // is not CID v0 or CID v1 rejects (CID-05)
        crate::cid::validate_version(codec, target_codec, &hash)?;

        Ok((
            Self {
                codec,
                target_codec,
                hash,
            },
            ptr,
        ))
    }
}

/// The CID of one multiformats byte string that carries exactly one CID
///
/// An input that carries bytes behind the multihash rejects, so the
/// binary serde form reads one serialized value as one CID.
fn decode_exact(bytes: &[u8]) -> Result<Cid, Error> {
    let (cid, remaining) = Cid::try_decode_from(bytes)?;
    if !remaining.is_empty() {
        return Err(Error::Multicodec(multi_codec::Error::TrailingData {
            consumed: bytes.len() - remaining.len(),
            remaining: remaining.len(),
        }));
    }
    Ok(cid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use multi_hash::mh;

    /// build a multihash of `data` with `codec`, streaming the data
    #[cfg(not(feature = "pqc"))]
    fn multihash(codec: Codec, data: &[u8]) -> Multihash {
        let mut hasher = mh::Builder::new(codec).unwrap();
        hasher.update(data);
        hasher.try_build().unwrap()
    }

    /// build a sha3-512 multihash of `data` with the streaming builder,
    /// which every build accepts (the `pqc` profile allows 512 octets)
    fn sha3_512(data: &[u8]) -> Multihash {
        let mut hasher = mh::Builder::new(Codec::Sha3512).unwrap();
        hasher.update(data);
        hasher.try_build().unwrap()
    }

    /// the CID v0 of the sha2-256 multihash of `data`, built directly as
    /// the wire bytes of the bare multihash
    #[cfg(not(feature = "pqc"))]
    fn v0_wire(data: &[u8]) -> Vec<u8> {
        Vec::from(multihash(Codec::Sha2256, data))
    }

    /// the multiformats wire bytes of a CID v1 of a sha2-256 multihash
    /// with the target codec of `target`
    fn v1_wire(target: Codec, hash: &Multihash) -> Vec<u8> {
        let mut bytes = Vec::<u8>::from(Codec::Cidv1);
        bytes.extend_from_slice(&Vec::<u8>::from(target));
        bytes.extend_from_slice(&Vec::from(hash));
        bytes
    }

    // CID-01: the v0 fallback carries only the identity multihash form of
    // the sha2-256 digest of exactly 32 octets

    #[test]
    #[cfg(not(feature = "pqc"))]
    fn test_v0_fallback_rejects_a_non_sha2_256_multihash() {
        use multi_trait::Null;
        // a bare sha3-512 multihash is not the v0 form
        let bytes = Vec::from(multihash(Codec::Sha3512, b"for great justice"));
        assert!(Cid::try_from(bytes.as_ref()).is_err(), "sha3-512 v0");

        // a bare sha3-256 multihash carries 32 octets, but the v0 form
        // pins the codec too
        let bytes = Vec::from(multihash(Codec::Sha3256, b"for great justice"));
        assert!(Cid::try_from(bytes.as_ref()).is_err(), "sha3-256 v0");

        // the identity multihash is not a v0 digest: this input is a bare
        // `Multihash::null()`, which decodes the v0 fallback nowhere
        let bytes = Vec::from(Multihash::null());
        assert!(Cid::try_from(bytes.as_ref()).is_err(), "identity v0");

        // the control: a bare sha2-256 multihash of 32 octets is the v0
        // form and decodes with the dag-pb target codec
        let bytes = v0_wire(b"for great justice, move every zig!");
        let decoded = Cid::try_from(bytes.as_ref()).unwrap();
        assert_eq!(decoded.codec(), Codec::Identity);
        assert_eq!(decoded.target_codec, Codec::DagPb);
        assert_eq!(decoded.hash.codec(), Codec::Sha2256);
    }

    // CID-05: the non-standard Cidv2 and Cidv3 sigils reject

    #[test]
    fn test_non_standard_version_sigils_reject() {
        for sigil in [0x02_u8, 0x03] {
            let mut bytes = vec![sigil];
            bytes.extend_from_slice(&v1_wire(Codec::DagCbor, &sha3_512(b"mh"))[1..]);
            assert!(
                Cid::try_from(bytes.as_ref()).is_err(),
                "the non-standard sigil {sigil:#04x} rejected nowhere"
            );
        }

        // the control: the CID v1 sigil decodes
        let bytes = v1_wire(Codec::DagCbor, &sha3_512(b"mh"));
        let decoded = Cid::try_from(bytes.as_ref()).unwrap();
        assert_eq!(decoded.codec(), Codec::Cidv1);
    }

    // CID-04: one wire input carries exactly one CID, so the bytes behind
    // the multihash reject

    #[test]
    #[cfg(not(feature = "pqc"))]
    fn test_try_from_rejects_bytes_behind_the_multihash() {
        use multi_trait::TryDecodeFrom;
        let mut bytes = v0_wire(b"for great justice, move every zig!");
        bytes.push(0xff);
        assert!(Cid::try_from(bytes.as_ref()).is_err(), "v0 trailing");

        let mut bytes = v1_wire(Codec::DagCbor, &multihash(Codec::Sha2256, b"mh"));
        bytes.push(0xff);
        assert!(Cid::try_from(bytes.as_ref()).is_err(), "v1 trailing");

        // the try_decode_from form keeps returning the remainder for the
        // stream callers
        let bytes = v0_wire(b"for great justice, move every zig!");
        let (decoded, remaining) = Cid::try_decode_from(bytes.as_ref()).unwrap();
        assert_eq!(remaining, b"");
        assert_eq!(decoded.target_codec, Codec::DagPb);
    }
}
