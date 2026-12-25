// SPDX-License-Identifier: Apache-2.0
//! The serde `Deserialize` impl of [`crate::Cid`]
//!
//! Human-readable formats carry the struct of the version, the codec name,
//! and the multihash, the readable form of every build. Binary formats
//! carry the multiformats bytes of the CID; with the `dag_cbor` feature
//! they read the IPLD DAG-CBOR tag 42 envelope, as the crate did before
//! the wire forms split.

#[cfg(not(feature = "dag_cbor"))]
use super::wire;
use crate::cid::validate_version;
use crate::Cid;
use core::fmt;
#[cfg(feature = "dag_cbor")]
use multi_trait::TryDecodeFrom;
#[cfg(not(feature = "dag_cbor"))]
use serde::de::SeqAccess;
use serde::{
    de::{Error, MapAccess, Visitor},
    Deserialize, Deserializer,
};

/// The field names of the readable struct
const FIELDS: &[&str] = &["version", "encoding", "hash"];

/// The readable form of one CID: the struct of the version, the codec
/// name, and the multihash
#[derive(Deserialize)]
#[serde(field_identifier, rename_all = "lowercase")]
enum Field {
    /// the version codec code of the CID
    Version,
    /// the name of the target codec
    Encoding,
    /// the multihash of the target
    Hash,
}

/// The visitor of the readable struct
struct CidVisitor;

impl<'de> Visitor<'de> for CidVisitor {
    type Value = Cid;

    fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        write!(fmt, "struct Cid")
    }

    fn visit_map<V>(self, mut map: V) -> Result<Cid, V::Error>
    where
        V: MapAccess<'de>,
    {
        let mut codec = None;
        let mut target_codec = None;
        let mut hash = None;
        while let Some(key) = map.next_key()? {
            match key {
                Field::Version => {
                    if codec.is_some() {
                        return Err(Error::duplicate_field("version"));
                    }
                    let v: u64 = map.next_value()?;
                    codec = Some(
                        multi_codec::Codec::try_from(v)
                            .map_err(|_| Error::custom("Unknown Cid version"))?,
                    );
                }
                Field::Encoding => {
                    if target_codec.is_some() {
                        return Err(Error::duplicate_field("encoding"));
                    }
                    // an owned name, so `toml` and other string-map
                    // formats decode a CID without a borrow violation
                    let s: String = map.next_value()?;
                    target_codec = Some(
                        multi_codec::Codec::try_from(s.as_str())
                            .map_err(|_| Error::custom("invalid cid encoding"))?,
                    );
                }
                Field::Hash => {
                    if hash.is_some() {
                        return Err(Error::duplicate_field("hash"));
                    }
                    let mh: multi_hash::Multihash = map.next_value()?;
                    hash = Some(mh);
                }
            }
        }
        let codec = codec.ok_or_else(|| Error::missing_field("version"))?;
        let target_codec = target_codec.ok_or_else(|| Error::missing_field("encoding"))?;
        let hash = hash.ok_or_else(|| Error::missing_field("hash"))?;

        // the version rules of the CID pair: only the v0 pair and CID v1
        // build (CID-02), and every codec that is not CID v0 or CID v1
        // rejects (CID-05)
        validate_version(codec, target_codec, &hash).map_err(|e| Error::custom(e.to_string()))?;

        Ok(Cid {
            codec,
            target_codec,
            hash,
        })
    }
}

/// The visitor of the wire bytes of the binary form, in every format that
/// carries byte strings
#[cfg(not(feature = "dag_cbor"))]
struct ByteBufVisitor;

#[cfg(not(feature = "dag_cbor"))]
impl<'de> Visitor<'de> for ByteBufVisitor {
    type Value = Cid;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the wire bytes of one CID")
    }

    // shortest lifetime
    #[inline]
    fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
    where
        E: Error,
    {
        wire::from_wire(v).map_err(|e| Error::custom(e.to_string()))
    }

    // longest lifetime
    #[inline]
    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: Error,
    {
        wire::from_wire(v).map_err(|e| Error::custom(e.to_string()))
    }

    // longest lifetime
    #[inline]
    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: Error,
    {
        wire::from_wire(v.as_slice()).map_err(|e| Error::custom(e.to_string()))
    }

    // this typically only happens when bytes are serialized into a
    // human-readable format.
    #[inline]
    fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
    where
        S: SeqAccess<'de>,
    {
        let mut v = Vec::new();
        while let Some(b) = seq.next_element()? {
            v.push(b);
        }
        wire::from_wire(v.as_slice()).map_err(|e| Error::custom(e.to_string()))
    }
}

#[cfg(feature = "dag_cbor")]
fn deserialize_binary<'de, D>(deserializer: D) -> Result<Cid, D::Error>
where
    D: Deserializer<'de>,
{
    let tagged: multi_cbor::tags::Tagged<&'de [u8]> = Deserialize::deserialize(deserializer)?;
    if tagged.tag != Some(42_u64) {
        return Err(Error::custom("improperly tagged DAG-CBOR CID"));
    }
    let (identity, ptr) = multi_codec::Codec::try_decode_from(tagged.value)
        .map_err(|e| Error::custom(e.to_string()))?;
    if identity != multi_codec::Codec::Identity {
        return Err(Error::custom(
            "improperly encoded DAG-CBOR CID; missing leading Identity codec",
        ));
    }
    let (cid, ptr) = Cid::try_decode_from(ptr).map_err(|e| Error::custom(e.to_string()))?;

    // the envelope carries exactly one CID, so the bytes behind the
    // multihash reject (CID-03) instead of the trailing data dropping
    if !ptr.is_empty() {
        return Err(Error::custom("bytes behind the DAG-CBOR CID"));
    }

    // the version rules of the CID pair apply over the envelope too: the
    // v0 hash rule, and the rejection of the non-standard versions that
    // carry no producer (CID-01, CID-05)
    validate_version(cid.codec, cid.target_codec, &cid.hash)
        .map_err(|e| Error::custom(e.to_string()))?;

    Ok(cid)
}

#[cfg(not(feature = "dag_cbor"))]
fn deserialize_binary<'de, D>(deserializer: D) -> Result<Cid, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_bytes(ByteBufVisitor)
}

/// Deserialize instance of [`crate::Cid`]: the struct of the version, the
/// codec name, and the multihash from human-readable formats, the
/// multiformats bytes from binary formats
impl<'de> Deserialize<'de> for Cid {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            deserializer.deserialize_struct("cid", FIELDS, CidVisitor)
        } else {
            deserialize_binary(deserializer)
        }
    }
}
