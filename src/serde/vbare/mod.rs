// SPDX-License-Identifier: Apache-2.0
//! The sealed VBARE wire form of [`crate::Cid`]
//!
//! Present only with the `vbare` feature. One sealed message is the schema
//! version as a little-endian `u16` of two bytes, and then the BARE body of
//! the CID: two `uint` varints of the version codec and the target codec,
//! then one `data` of the sealed message of the hash. The `data` of the
//! hash holds the sealed bytes of the nested multihash, with the version
//! header of the multihash schema as its first two bytes, so one sealed
//! byte string carries two version headers: the [`CidVersioned`] header at
//! the start, and the header of the nested multihash behind its length
//! varint. [`Versioned`] rejects a truncated input, trailing bytes, a
//! varint that is not in its shortest form, a varint above 64 bits, an
//! unknown codec, and a nested multihash that does not open, so one sealed
//! byte string carries one CID. With the `serde` feature, the binary serde
//! form of a CID is its sealed bytes.
//!
//! The build script compiles the schemas of the crate's `schemas/vbare`
//! directory into the [`generated`] module. The generated type of the
//! `cid` schema is [`cid_v1::Cid`], the struct of the version codec code,
//! the target codec code, and the `data` bytes of the sealed multihash. A
//! `Cid` converts into it through `u64::from` on its two codecs and
//! `Bytes::copy_from_slice` on the sealed multihash, and back through
//! `Codec::try_from` on the two codes and [`Multihash::open`] on the
//! sealed multihash.
//!
//! ```rust
//! use multi_codec::Codec;
//! use multi_cid::prelude::*;
//! use multi_hash::Builder;
//!
//! let mut builder = Builder::new(Codec::Sha2256).unwrap();
//! builder.update(b"multihash");
//! let cid = cid::Builder::new(Codec::Cidv1)
//!     .with_target_codec(Codec::DagCbor)
//!     .with_hash(&builder.try_build().unwrap())
//!     .try_build()
//!     .unwrap();
//!
//! // A sealed message is the schema version as a little-endian `u16`, then
//! // the BARE body
//! assert_eq!(cid.seal()[..2], [0x01, 0x00]);
//! assert_eq!(Cid::open(&cid.seal()).unwrap(), cid);
//! ```

use ::vbare::{Bytes, Encode};
use multi_codec::Codec;
use multi_hash::Multihash;

use crate::Cid;

/// The schema modules the build script writes into `OUT_DIR`, one module per
/// schema folder and version.
///
/// This one module carries an approved deviation from the crate lint rules:
/// the generated code carries no item documents, carries the `unsafe impl`
/// of the `Wire` trait of the runtime, and clippy flags parts of it, so the
/// allow list is scoped to it.
#[allow(unsafe_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
#[rustfmt::skip]
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/combined_imports.rs"));
}

/// The generated schema module of the `cid` folder: the struct of the
/// version codec code, the target codec code, and the sealed multihash
/// bytes
pub use generated::cid_v1;

/// The error of the sealed VBARE form
pub mod error;
pub use error::WireError;

/// The versioned envelope, one per top-level schema type
pub mod versioned;
pub use versioned::CidVersioned;

/// The versioned-framing trait of the `vbare` runtime, re-exported because
/// the envelope methods on [`CidVersioned`] come from it
pub use ::vbare::Versioned;

/// The sealed-form value trait of the wrappers, re-exported because the
/// `seal` and `open` methods of `Cid` come from it
pub use ::multi_util::serde::vbare::VbareValue;

/// The schema version of the sealed form: the `v1.bare` schema of the
/// `cid` folder
///
/// `seal` writes this version behind the two-byte header, and `open`
/// rejects every other version, then opens the nested multihash with the
/// newest version of the multihash schema.
pub const SCHEMA_VERSION: u16 = CidVersioned::LATEST;

/// The sealed bytes of `value`: the schema version, then the BARE body, as
/// the binary serde form writes them
#[cfg(feature = "serde")]
pub(crate) fn to_wire(value: &Cid) -> Vec<u8> {
    VbareValue::seal(value)
}

/// The CID of one sealed message, exactly as the binary serde form reads it
///
/// # Errors
///
/// Returns the rejections of the sealed form: a truncated header, an
/// unsupported version, trailing bytes, a varint that is not in its
/// shortest form, a varint above 64 bits, an unknown codec of the CID, or a
/// nested multihash that does not open.
#[cfg(feature = "serde")]
pub(crate) fn from_wire(bytes: &[u8]) -> Result<Cid, WireError> {
    open_sealed(bytes)
}

/// Opens the sealed VBARE bytes of a CID
///
/// # Errors
///
/// Returns [`WireError`] when the bytes break the framing rules: a
/// truncated input, trailing bytes, a varint that is not in its shortest
/// form, a varint above 64 bits, an unsupported version, a version or
/// target codec code that the table does not know, or a nested multihash
/// that does not open.
fn open_sealed(bytes: &[u8]) -> Result<Cid, WireError> {
    let body = CidVersioned::decode(Bytes::copy_from_slice(bytes))?;
    let codec = Codec::try_from(body.codec).map_err(|_| {
        WireError::Decode(::vbare::DecodeError::conversion(anyhow::anyhow!(
            "the CID version codec code {} is not a known codec",
            body.codec
        )))
    })?;
    let target_codec = Codec::try_from(body.target_codec).map_err(|_| {
        WireError::Decode(::vbare::DecodeError::conversion(anyhow::anyhow!(
            "the CID target codec code {} is not a known codec",
            body.target_codec
        )))
    })?;
    // The `data` of the hash carries the sealed message of the nested
    // multihash, which opens through its own version header. The
    // `WireError` of the multihash form carries the same variants, so it
    // converts, with one catch-all arm for a variant that the runtime adds
    // in a later release.
    let hash = Multihash::open(body.hash.as_ref()).map_err(|error| match error {
        ::multi_util::serde::vbare::WireError::Decode(decode_error) => {
            WireError::Decode(decode_error)
        }
        ::multi_util::serde::vbare::WireError::Encode(encode_error) => {
            WireError::Encode(encode_error)
        }
        other => WireError::Decode(::vbare::DecodeError::conversion(anyhow::anyhow!(
            "the nested multihash does not open: {other}"
        ))),
    })?;
    Ok(Cid {
        codec,
        target_codec,
        hash,
    })
}

impl VbareValue for Cid {
    /// The sealed VBARE bytes of the CID
    ///
    /// The bytes are the schema version as a little-endian `u16`, and then
    /// the BARE body: the `uint` varint of the version codec, the `uint`
    /// varint of the target codec, and the `data` of the sealed multihash.
    /// This is the envelope of [`CidVersioned`] at [`SCHEMA_VERSION`], so
    /// `CidVersioned::seal_to_vec` at that version gives the same bytes.
    ///
    /// ```
    /// use multi_codec::Codec;
    /// use multi_cid::prelude::*;
    /// use multi_hash::Builder;
    ///
    /// let mut builder = Builder::new(Codec::Sha2256).unwrap();
    /// builder.update(b"multihash");
    /// let cid = cid::Builder::new(Codec::Cidv1)
    ///     .with_target_codec(Codec::DagCbor)
    ///     .with_hash(&builder.try_build().unwrap())
    ///     .try_build()
    ///     .unwrap();
    /// // A sha2-256 digest has 32 bytes; its sealed multihash is the
    /// // header of two bytes, the varint of the codec, the varint of the
    /// // digest length, and 32 digest bytes, 36 bytes, so the sealed CID
    /// // message is the CID header, two codec varints, the length varint,
    /// // and 36 bytes of hash data
    /// assert_eq!(cid.seal().len(), 2 + 1 + 1 + 1 + 36);
    /// ```
    fn seal(&self) -> Vec<u8> {
        // The hash rides as BARE `data` that holds the sealed message of
        // the nested multihash, with its own version header
        let sealed_hash = self.hash.seal();
        let body = cid_v1::Cid {
            codec: u64::from(self.codec),
            target_codec: u64::from(self.target_codec),
            hash: Bytes::copy_from_slice(&sealed_hash),
        };
        let mut sealed = Vec::with_capacity(CidVersioned::sealed_len(&body));
        sealed.extend_from_slice(&SCHEMA_VERSION.to_le_bytes());
        // The BARE body of a CID cannot fail to encode, so the seal at the
        // newest schema version cannot fail with it.
        body.encode(&mut sealed);
        sealed
    }

    /// Opens the sealed VBARE bytes of a CID
    ///
    /// The bytes carry the schema version header and the BARE body, exactly
    /// the bytes `seal` writes for the same CID.
    ///
    /// # Errors
    ///
    /// Returns [`WireError`] when the bytes break the framing rules: a
    /// truncated input, trailing bytes, a varint that is not in its
    /// shortest form, a varint above 64 bits, an unsupported version, an
    /// unknown codec, or a nested multihash that does not open.
    fn open(bytes: &[u8]) -> Result<Self, ::multi_util::serde::vbare::WireError> {
        match open_sealed(bytes) {
            Ok(value) => Ok(value),
            Err(error) => Err(match error {
                WireError::Decode(decode_error) => {
                    ::multi_util::serde::vbare::WireError::Decode(decode_error)
                }
                WireError::Encode(encode_error) => {
                    ::multi_util::serde::vbare::WireError::Encode(encode_error)
                }
            }),
        }
    }
}
