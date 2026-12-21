// SPDX-License-Identifier: Apache-2.0
//! The serde `Serialize` impl of [`crate::Cid`]
//!
//! Human-readable formats carry the struct of the version, the codec name,
//! and the multihash, the readable form of every build. Binary formats
//! carry the bytes of the build's wire form; with the `dag_cbor` feature
//! the multiformats form wraps the CID bytes in the IPLD DAG-CBOR tag 42
//! envelope, as the crate did before the wire forms split.

use crate::Cid;
use serde::ser::{self, SerializeStruct};

use super::wire;

/// Serialize instance of [`crate::Cid`]: the struct of the version, the
/// codec name, and the multihash in human-readable formats, the bytes of
/// the build's wire form in binary formats
impl ser::Serialize for Cid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ser::Serializer,
    {
        if serializer.is_human_readable() {
            let mut ss = serializer.serialize_struct("cid", 3)?;
            ss.serialize_field("version", &self.codec.code())?;
            ss.serialize_field("encoding", &self.target_codec)?;
            ss.serialize_field("hash", &self.hash)?;
            ss.end()
        } else {
            #[cfg(feature = "vbare")]
            {
                // the sealed VBARE message of the binary serde form
                serializer.serialize_bytes(&wire::to_wire(self))
            }

            #[cfg(all(feature = "multiformats", not(feature = "vbare")))]
            {
                #[cfg(feature = "dag_cbor")]
                {
                    // build the byte string for DAG-CBOR according to the spec
                    // https://github.com/ipld/specs/blob/master/block-layer/codecs/dag-cbor.md#links
                    // start with the Identity codec (0x00)
                    let identity: Vec<u8> = multi_codec::Codec::Identity.into();
                    // add in the binary serialized CID
                    let mut v = identity;
                    v.extend_from_slice(&wire::to_wire(self));
                    // annotate the bytes
                    let bytes = multi_cbor::value::Value::Bytes(v);
                    // wrap it as a tagged object with tag 42
                    let tagged = multi_cbor::tags::Tagged::new(Some(42_u64), bytes);
                    // serialize the tagged data
                    tagged.serialize(serializer)
                }

                #[cfg(not(feature = "dag_cbor"))]
                {
                    let v = wire::to_wire(self);
                    serializer.serialize_bytes(v.as_slice())
                }
            }
        }
    }
}
