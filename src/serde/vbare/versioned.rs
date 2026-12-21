// SPDX-License-Identifier: Apache-2.0
//! The versioned envelope of the `cid` schema: one enum with one variant
//! per schema version.

use ::vbare::{Bytes, DecodeError, DecodeErrorKind, EncodeError, Sink, Versioned};

use super::cid_v1;

/// The top-level `cid` value, at one schema version.
///
/// The value is the generated `Cid` message of the `v1.bare` schema: the
/// struct of the version codec code, the target codec code, and the sealed
/// bytes of the hash. The sealed framing and the rejection rules come from
/// the [`Versioned`] trait. The `hash` field holds the sealed message of
/// the nested multihash, with the version header of the multihash schema
/// behind its length varint, so one sealed byte string carries two version
/// headers: the [`CidVersioned`] header, and the header of the nested
/// multihash inside it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CidVersioned {
    /// The CID, as the `v1.bare` schema writes it.
    V1(cid_v1::Cid),
}

impl Versioned for CidVersioned {
    type Latest = cid_v1::Cid;

    /// The newest schema version, `v1.bare`.
    const LATEST: u16 = 1;

    fn wrap_latest(latest: Self::Latest) -> Self {
        Self::V1(latest)
    }

    fn unwrap_latest(self) -> Result<Self::Latest, anyhow::Error> {
        match self {
            Self::V1(body) => Ok(body),
        }
    }

    /// Nothing precedes version 1, so no older body decodes.
    fn decode_version(version: u16, _body: Bytes) -> Result<Self, DecodeError> {
        Err(DecodeError::with_detail(
            DecodeErrorKind::UnsupportedVersion,
            0,
            format!("version {version}, latest is {}", Self::LATEST),
        ))
    }

    /// Nothing precedes version 1, so no older body encodes.
    fn encode_version<S: Sink>(&self, version: u16, _out: &mut S) -> Result<(), EncodeError> {
        Err(EncodeError::UnsupportedVersion(version))
    }
}
