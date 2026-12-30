# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).
This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.9.0] - 2026-12-30

### Security

- CID-07: the base-encoded builders (`with_base_encoding`, the
  `base_encoding` builder field, `try_build_encoded`,
  `try_build_legacy_encoded`) are feature-gated on `multiformats`. A
  build without that wire form compiles, and CI checks and lints it
  (`cargo +1.99.1 check --no-default-features` and the zero-feature
  clippy run); the two E0599 errors of the audit build no longer occur.
  A build without the feature no longer reaches the base-encoded
  builders.
- CID-08: the `target_codec` and `hash` fields become `pub(crate)` with
  documented getters `target_codec()` and `hash()`; `Builder` stays the
  only constructor and no setter exists. A `compile_fail` doc test
  rejects the field access. The v0 encoder omits `target_codec`, so the
  private field removes the only way to make two unequal values with
  equal bytes.
- XC-12: new fuzz crate with the `cid_decode` target: it decodes
  arbitrary bytes and re-encodes the value, expecting the same consumed
  bytes. The fuzz lockfile is committed, and a Fuzz workflow runs the
  single target on the nightly toolchain.
- X4: the CI toolchains are pinned explicitly. The MSRV job states
  `toolchain: 1.99.1` on the action snapshot, runs `cargo +1.99.1
  check`, and prints `rustc +1.99.1 --version`; the fuzz job states
  `toolchain: nightly`.
- XC-16: the audit workflow adds the license gate, running `cargo deny
  check advisories bans licenses sources` on the weekly cron; the
  `[licenses]` block carries the family allow list.
- XC-11: SECURITY.md documents the CI trust model: the self-hosted
  runners execute code from branches of this repository, forked pull
  requests do not run, and the maintainers accept this risk.

## [0.8.1] - 2026-12-27

### CI

- Updated the `dtolnay/rust-toolchain` action pin in `.github/workflows/rust.yml` to `e3de266d830a87de7ef0d2a8fd0427848d6e58f1` (PR #19).
- Bumped the `actions/checkout` action pin from `4.4.0` to `7.0.1` (PR #20).

### Dependencies

- Bumped the patch group with 21 updates (PR #21): `anstyle`, `autocfg`, `block-buffer`, `clap`, `clap_builder`, `cpufeatures`, `find-msvc-tools`, `getrandom`, `hashbrown`, `hybrid-array`, `keccak`, `libc`, `memchr`, `r-efi`, `rand`, `rustix`, `sha2`, `toml_edit`, `toml_parser`, `zerocopy`, and `zerocopy-derive`.
- Bumped the minor group with 5 updates (PR #22): `borsh`, `borsh-derive`, `cc`, `indexmap`, and `unicode-segmentation`.

## [0.8.0] - 2026-12-25

### Security

The hardening release of the security audit findings CID-01 through CID-06 (plan 0005, the findings of `docs/audit.md`). The version rules of the CID pair live in the shared `cid::validate_version`, which the `Builder::try_build`, the multiformats wire decode, the readable serde visitor, and the DAG-CBOR envelope decode call.

- CID-01. The CID v0 fallback of the multiformats decode pins the `sha2-256` multihash of exactly 32 octets. A bare multihash of another digest codec, or of another length, rejects with `CidError::UnknownCidVersion` instead of decoding as the v0 form.
- CID-02. `Builder::try_build` and the readable serde visitor validate the version pair of the build: `try_build` accepts only CID v0 and CID v1, and every other multicodec as the version sigil is no CID version at all, so the broken `raw - dag-cbor - multihash` pair rejects.
- CID-03. The DAG-CBOR tag 42 envelope consumes exactly the CID bytes inside the tagged byte string. The bytes behind the multihash reject instead of dropping.
- CID-04. The decode of an encoded CID is strict, and the `TryFrom<&[u8]>` conversion carries exactly one CID. Both string routes, the `EncodedCid` decode and the `LegacyEncodedCid` decode, pin the naked string to the v0 base58btc form, the 46 `Qm…` characters, and nothing else: the naked base58btc body of a modern CID (like the 48-character body of a CID v1), a naked string outside that shape (a 45- or 47-character body, a 46-character body that is not `Qm…`), a naked string that reads extra bytes (the zero-padding of Base58Btc, like the zero byte behind a leading `1`), and the trailing bytes of a wire input reject.
- CID-05. The non-standard `Cidv2` and `Cidv3` sigils reject on build and decode: no producer of the versions exists anywhere in the workspace, so they carry no CID.
- CID-06. The crate lints `unsafe_code = "forbid"` in `Cargo.toml`, the `SECURITY.md` security policy reports the supported versions and the private reporting channel, and the CI workflow runs the tests of the build without the `dag_cbor` feature.

### Changed

- BREAKING. `Cid::try_build` and every decode path reject a CID that violates the version rules, `Cid::try_from(&[u8])` rejects trailing bytes, and the non-standard versions reject. `CidError` carries the new `UnknownCidVersion` variant for the rejections, and the `Multiutil` variant transparent over the `BaseEncodedError` of the construction of an encoded CID.
- BREAKING. The crate requires the released family majors: `multi-base` 2.0, `multi-cbor` 0.3 (with `tags`), `multi-codec` 5, `multi-hash` 6 (also in the dev-deps, with the `sha2` and `sha3` test families), `multi-trait` 2.0, and `multi-util` 4. The `BaseEncoded::new` of `multi-util` 4 is fallible, so `try_build_encoded` and `try_build_legacy_encoded` surface the unrepresentable base pairings through `CidError::Multiutil`, and the encoded-CID reads use the `from_preferred` wrap and the `to_inner` conversion of `BaseEncoded`. The `Cargo.lock` of the crate is in the repo.
- BREAKING. The `LegacyEncodedCid` alias carries the crate's `LegacyCidEncoder` instead of `multi_util::Base58Encoder`, whose string parse takes only the naked v0 base58btc form of 46 `Qm…` characters and rejects every other string, so the legacy string route enforces the same naked-strings rule as the `EncodedCid` route.
- The readable serde form rejects a `version` value that is not a CID version with one message, `Unknown Cid version`, where the former message over a version outside the codec table was `invalid cid version`.

## [0.7.0] - 2026-12-22

### Added

- The `pqc` feature, which forwards to `multi-hash/pqc`. Under the profile, the digests a CID carries build only with the 384-bit and 512-bit digest codecs of `multi_hash::Builder::new`, and a Blake3 or Shake256 digest carries 48 or 64 octets. A CID stores the multihash that the caller computes, so the crate adds no digest gate of its own: the rejection happens where the multihash is built, and the decode of a CID whose multihash carries a sub-384-bit codec stays permissive. Without the feature, nothing changes.
- The `pqc` profile job of the CI workflow, which runs the lint and the tests of the default build with the `pqc` feature added.

## [0.6.0] - 2026-12-21

### Removed

- BREAKING. The sealed VBARE wire form. The crate carries only the multiformats serialization.
- BREAKING. The `vbare` feature, the optional `vbare` and `anyhow` dependencies, and the optional `vbare-compiler` build dependency.
- BREAKING. The `schemas/vbare` schema directory and the `build.rs` that compiled it.
- BREAKING. The `serde::vbare` module. It held the sealed serde impls, `Cid::seal`, and `Cid::open`. The prelude no longer re-exports `cid_v1`, `CidVersioned`, `Versioned`, `SCHEMA_VERSION`, `WireError`, or `VbareValue`.
- The three integration test targets of the sealed form: `serde_vbare`, `vbare_tests`, and `cross_form_tests`.
- The one-form `compile_error!` gate. The `serde` feature now implies `multiformats`.

### Changed

- BREAKING. The `serde` feature now enables the `multiformats` feature. A build with `serde` always carries the multiformats wire form. The binary serde bytes of a CID are its multiformats bytes. Under the `dag_cbor` feature, the binary serde bytes carry the IPLD DAG-CBOR tag 42 envelope.

### CI

- The workflow drops the `VBARE` and `BOTH_FORMS` feature sets and every step that used them. The check, lint, and build steps return to `--all-features`, which one wire form makes valid again.

## [0.5.0] - 2026-12-21

### Added

- The sealed VBARE wire form. The `vbare` feature gives the `Cid::seal` and `Cid::open` methods of the `multi-util` `VbareValue` trait, the `CidVersioned` envelope of the `cid/v1.bare` schema, the `SCHEMA_VERSION` constant, the error type `serde::vbare::WireError` (`#[non_exhaustive]`, with `Decode` and `Encode` kinds), and the `serde::vbare::cid_v1` module of the compiled schema. `seal` writes the schema version as a little-endian `u16` and then the BARE body: the `uint` varint of the version codec, the `uint` varint of the target codec, and the `data` of the sealed message of the nested multihash, with its own version header. `open` rejects a truncated input, an unknown version, a non-shortest varint, a varint above 64 bits, trailing bytes behind the body, a well-formed body whose codec code the codec table does not know, and a nested multihash that does not open. Sealed pins: the CID v1 of the sha2-256 multihash of `multihash`, targeting dag-cbor, seals as `01 00 01 71 24 01 00 12 20 9c bc 07 c3 ... 3e 2c be 47`, which carries its multiformats bytes behind the two-byte schema header, the two codec varints, and the length varuint of the hash, and the null CID seals as `01 00 01 00 04 01 00 00 00`.
- The `schemas/vbare/cid/v1.bare` schema document and the `build.rs` that compiles the `schemas/vbare` directory into the `serde::vbare::generated` module at build time.
- With `serde` and `vbare`, binary formats carry the sealed bytes of a CID, and human-readable formats keep the struct of the version, the codec name, and the multihash. One serialized value is exactly one sealed message, so an input with trailing bytes behind the body rejects.
- The `std` feature. The default build carries it as before in effect, and `vbare` turns it on, because the `vbare` runtime needs `std`.
- Five integration test targets, `serde_multiformats_binary`, `serde_multiformats_readable`, `serde_vbare`, `vbare_tests`, and `cross_form_tests`, which carry the pins and the edge cases of the two wire forms. The compact binary pins and the readable tokens of the 0.4 inline `src/serde` test module carry verbatim, so the default binary and readable serde bytes match the 0.4 ones. The cross-form tests run in a build with `multiformats` and `vbare` and without `serde`: the BARE body of a CID v1 carries the same two codec varints as its multiformats bytes, the `data` of the body is the sealed message of the nested multihash, and each form keeps one framing.

### Changed

- BREAKING. The crate requires exactly one wire form behind `serde`, as multi-util 3.0, multi-codec 4.1, and multi-hash 5.0 already do. The `serde` feature no longer implies one form by itself: `serde` with neither or both of `multiformats` and `vbare` is a compile error. A default build carries `std`, `serde`, `multiformats`, and `dag_cbor`, so the default binary serde bytes keep the 0.4 tag 42 envelope form. To use serde over the sealed VBARE form, disable the defaults:

  ```toml
  multi-cid = { version = "0.5.0", default-features = false, features = ["std", "serde", "vbare", "dag_cbor"] }
  ```

- BREAKING. The byte conversions of `Cid` (`From<Cid>` for `Vec<u8>`, and `TryFrom<&[u8]>` with `TryDecodeFrom`) no longer stay unconditional: they live in the `multiformats` feature. A build with `default-features = false` and no wire form carries no byte conversions, because the two forms have different bytes. A build with the `multiformats` feature keeps them, as 0.4 did. In a `vbare`-only build, `Cid::seal` and `Cid::open` carry the byte conversions of that form.
- A binary `Deserialize` of a `Cid` now rejects an input that carries trailing bytes behind the multihash, because one serialized value is one CID. The public `TryFrom<&[u8]>` and `TryDecodeFrom` conversions keep their tolerant stream-decode semantics, and `TryDecodeFrom` returns the remaining bytes. In a `dag_cbor` build, the IPLD DAG-CBOR tag 42 envelope decode keeps the 0.4 rules inside the envelope.
- The readable serde form takes an owned codec name string, so `toml` and other string-map formats decode a `Cid` without a borrow violation. No public signature changes; the `Deserialize` impl accepts both.
- The `dag_cbor` feature carries `multi-cbor` with `default-features = false` and the `tags` feature.

### CI

- The crate no longer builds with `--all-features`, which now carries both wire forms. The MSRV check, lint, build, and test steps run once per valid feature set: the multiformats build (the default), the vbare build, and both forms without serde.
- Added a macOS build job covering aarch64-apple-darwin and x86_64-apple-darwin on the self-hosted macOS runner pool.

## [0.4.0] - 2026-10-29

### Changed

- Raised the dependency requirements to the released family majors: `multi-codec` 1.6 → 2, `multi-hash` 2.0 → 4, and `multi-util` 1.2 → 2. The commit changed the manifest only.

## [0.3.0] - 2026-10-08

### Changed

- Raised the `multi-hash` requirement 1.1.2 → 2.0 and migrated the tests, benchmarks, and doc examples from the removed `Builder::new_from_bytes` API to the streaming builder shape (`Builder::new(codec)?` + `update(bytes)` + `try_build()`). The crate requires multi-hash 2.0.0, which declares `rust-version = "1.99"`. No public API changes.
- Raised the MSRV from 1.85 to 1.99 and applied clippy 0.1.99 fixes.

## [0.2.0] - 2026-08-18

### Changed

- Migrated from the `bs-*` workspace path dependencies to the published crates.io `multi-*` crates. `multi-codec` is now `1.2`, `multi-hash` is now `1.1.2`, and the `multi-base`/`multi-trait`/`multi-util`/`multi-cbor` deps now resolve from crates.io. The `bs-multibase`/`bs-multicodec`/`bs-multihash`/`bs-multitrait`/`bs-multiutil` `package` aliases and `path` overrides are removed.
- `EncodedCid` is now `BaseEncoded<Cid, CidEncoder>` instead of `BaseEncoded<Cid, DetectedEncoder>`. This is a breaking change to the public type identity of `EncodedCid`.
- `From<Cid> for Vec<u8>` and the `serde` serialization path no longer delegate to `EncodeIntoBuffer` on `Codec`, `Multihash`, or `Cid`. They build the byte representation via `From<Codec> for Vec<u8>` and `From<Multihash> for Vec<u8>` plus `extend_from_slice`, because the published `multi-codec` and `multi-hash` types impl `From<*> for Vec<u8>` and `TryDecodeFrom` but not `EncodeIntoBuffer`.

### Added

- `CidEncoder`, a `multi_util::BaseEncoder` for CIDs. It tries multibase first, then `Base58Btc` explicitly for unprefixed v0 CIDs, then falls back to `multi_util::DetectedEncoder`. The published `DetectedEncoder` tries `Base58Flickr` before `Base58Btc` (alphabet iteration order) and bails on the first strict decode success; both base58 alphabets accept the same characters, so a naked base58btc v0 CID decoded under `Base58Flickr` first and produced wrong bytes. `CidEncoder` fixes v0 CID decoding.

### Fixed

- Unprefixed (naked) base58btc v0 CID strings now decode to the correct bytes. Previously they decoded as `Base58Flickr`, producing wrong bytes.

### Removed

- Removed the `ensure_no_std` job from `.github/workflows/rust.yml`. The crate is not `no_std`-compatible: `multi-hash` (a required dependency) hard-codes `unsigned-varint` with the `std` feature and has no `std` cargo feature or `#![no_std]` attribute, so a `thumbv6m-none-eabi` build fails with `E0463` in `subtle`, `constant_time_eq`, `data-encoding`, and `unsigned-varint`. This mirrors the fix applied upstream in `multi-hash`, which also has no `ensure_no_std` job.

## [0.1.0] - 2026-08-12

### Added

- Initial standalone release of `multi-cid` on crates.io.
- `Cid`, `EncodedCid`, `LegacyEncodedCid`, `CidVersion`, `ContentType`, the `Cid` builder, and `CidError`. Re-exported from the crate root.
- `serde` cargo feature (default). Human-readable formats give a struct (`version`, `encoding`, `hash`); binary formats give the raw bytes.
- `dag_cbor` cargo feature (default). Enables CBOR tag 42 support for DAG-CBOR links via `multi-cbor`. When the feature is on, `Cid` serializes as a CBOR tag 42 byte string with the leading `Identity` codec per the [DAG-CBOR spec](https://github.com/ipld/specs/blob/master/block-layer/codecs/dag-cbor.md#links). When the feature is off, `Cid` serializes as plain bytes.
- `[lints.clippy]` config in `Cargo.toml` with `pedantic`, `nursery`, and `cargo` groups.

### Changed

- Extracted from the `bs-multicid` workspace crate (`bettersign/crates/multicid/`). The crate is renamed from `bs-multicid` to `multi-cid`. All `use bs_multicid::...` references now use `use multi_cid::...`.
- The `Vlad` type and its dependencies (`multi-key`, `multi-sig`) are removed. `Vlad` now lives in the standalone `multi-vlad` crate. The `Error` enum no longer has `Multikey`, `Multisig`, or `Vlad` variants. The `VladError` enum is removed.
- The `Error::kind()` method no longer returns `"Multikey"`, `"Multisig"`, or `"Vlad"`.
- The `serde` module no longer has `Serialize`/`Deserialize` impls for `Vlad`. The `serde` tests for `Vlad` are removed.
- The `prelude` module re-exports `multi_base::Base`, `multi_codec::Codec`, and `multi_util::BaseEncoded` (renamed from `bs_multibase`, `bs_multicodec`, `bs_multiutil`).
- The `dag_cbor` feature now uses `multi-cbor` (the standalone fork of `serde_cbor`) instead of the workspace `serde_cbor`. The serde impls reference `multi_cbor::tags::Tagged` and `multi_cbor::value::Value`.
- The bench file no longer benchmarks `Vlad` encoding. Only `Cid` encoding and decoding are benchmarked.
- The `repository` field points at `https://github.com/cryptidtech/multi-cid.git`.
- The MSRV is declared as 1.85.

### Fixed

- Adapted to the published crates.io APIs of `multi-codec`, `multi-hash`, and `multi-trait`. The published `Codec` and `Multihash` types impl `From<*> for Vec<u8>` and `TryDecodeFrom` but not `EncodeIntoBuffer`. The `From<Cid> for Vec<u8>` impl now builds the byte representation via `extend_from_slice` on `Vec<u8>` obtained from `From<Codec>` and `From<Multihash>`, instead of delegating to `EncodeIntoBuffer` on `Codec` and `Multihash`.
- Added a `CidEncoder` base encoder for `EncodedCid`. The published `multi-util` `DetectedEncoder` tries `Base58Flickr` before `Base58Btc` (alphabet iteration order) and bails on the first strict decode success. Both base58 alphabets accept the same characters, so a naked base58btc v0 CID string decoded under `Base58Flickr` first and produced wrong bytes. `CidEncoder` tries multibase first, then `Base58Btc` explicitly, then falls back to `DetectedEncoder` so v0 CIDs decode correctly. `EncodedCid` is now `BaseEncoded<Cid, CidEncoder>` instead of `BaseEncoded<Cid, DetectedEncoder>`.

### Notes

- The `multi-base`, `multi-codec`, `multi-hash`, `multi-trait`, and `multi-util` dependencies use the published crates.io versions.

[0.8.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.8.0

[0.7.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.7.0

[0.6.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.6.0

[0.5.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.5.0

[0.3.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.3.0

[0.2.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.2.0

[0.1.0]: https://github.com/cryptidtech/multi-cid/releases/tag/v0.1.0
