// SPDX-License-Identifier: Apache-2.0
//! The wire form and the serde traits of [`crate::Cid`]
//!
//! The multiformats form (the `multiformats` feature) is the only wire
//! form: the varint of the version codec, the varint of the target codec,
//! and the multiformats bytes of the multihash, with the `multi-trait`
//! impls of `Cid`. With the `dag_cbor` feature the binary serde form wraps
//! those bytes in the IPLD DAG-CBOR tag 42 envelope.
//!
//! The `Serialize` and `Deserialize` impls of `Cid` (the `serde` feature)
//! do not depend on the wire form beyond the bytes. Human-readable formats
//! carry the struct of the version, the codec name, and the multihash, the
//! readable form of every build. Binary formats carry the multiformats
//! bytes of the CID.

#[cfg(feature = "multiformats")]
pub mod multiformats;

/// The wire form of the binary serde form
#[cfg(feature = "serde")]
use self::multiformats as wire;

#[cfg(feature = "serde")]
mod de;

#[cfg(feature = "serde")]
mod ser;
