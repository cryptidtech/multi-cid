[![](https://img.shields.io/badge/made%20by-Cryptid%20Technologies-gold.svg?style=flat-square)](https://cryptid.tech/)
[![](https://img.shields.io/badge/project-provenance-purple.svg?style=flat-square)](https://github.com/cryptidtech/provenance-specifications/)
[![](https://img.shields.io/badge/project-multiformats-blue.svg?style=flat-square)](https://github.com/multiformats/multiformats/)

[![Build Status](https://github.com/cryptidtech/multi-cid/actions/workflows/rust.yml/badge.svg)](https://github.com/cryptidtech/multi-cid/actions)
[![License](https://img.shields.io/crates/l/multi-cid?style=flat-square)](LICENSE)
[![Crates.io](https://img.shields.io/crates/v/multi-cid?style=flat-square)](https://crates.io/crates/multi-cid)
[![Documentation](https://docs.rs/multi-cid/badge.svg?style=flat-square)](https://docs.rs/multi-cid)

# multi-cid

Rust implementation of the [multiformats](https://github.com/multiformats/multiformats/) [Content Identifier (CID)](https://docs.ipfs.tech/concepts/content-addressing/) specification for IPFS and IPLD.

A CID is a self-describing content address. It pairs a version, a target codec, and a multihash of the content. This crate supports CIDv0 (legacy, base58btc, implicit dag-pb) and CIDv1 (modern, multibase, explicit codec).

The `serde` module carries the two wire forms of a CID: `serde::multiformats` (the multiformats bytes: the varint of the version codec, the varint of the target codec, and the multiformats bytes of the multihash) and `serde::vbare` (the sealed, versioned VBARE message of the `cid/v1.bare` schema, whose body carries the same two codec values and the sealed message of the nested multihash). The serde traits need exactly one wire form, so a build with `serde` and neither or both of `multiformats` and `vbare` does not compile.

This crate contains only the `Cid` half of the former `bs-multicid` workspace crate. The `Vlad` half lives in the standalone `multi-vlad` crate. The split lets a downstream crate depend on only the type it needs: `multi-cid` depends on `multi-hash` but not on `multi-key` or `multi-sig`, which were only required by `Vlad`.

## Table of Contents

- [Features](#features)
- [Install](#install)
- [Upgrading from 0.4](#upgrading-from-04)
- [Usage](#usage)
- [Feature Flags](#feature-flags)
- [The Split from `bs-multicid`](#the-split-from-bs-multicid)
- [Testing](#testing)
- [Maintainers](#maintainers)
- [Contribute](#contribute)
- [License](#license)

## Features

- CIDv0 and CIDv1 support.
- Builder pattern for CIDs from a codec, target codec, and multihash.
- Multibase encoding via `multi-base` and `multi-util`. `EncodedCid` detects the encoding on decode, so base58btc v0 CIDs and multibase v1 CIDs both round-trip.
- `LegacyEncodedCid` for bare base58btc-encoded v0 CIDs.
- Two wire forms. The multiformats bytes of a CID behind the `multiformats` feature, and the sealed VBARE message behind the `vbare` feature. With serde, binary formats carry the bytes of the one wire form that the build enables.
- Byte round-trip. With `multiformats`, `From<Cid>` for `Vec<u8>`, and `TryFrom<&[u8]>` and `TryDecodeFrom`, for the raw wire format. With `vbare`, `Cid::seal` and `Cid::open` carry the sealed bytes.
- Serde integration under the `serde` feature. Human-readable formats give a struct (`version`, `encoding`, `hash`); binary formats give the bytes of the enabled wire form.
- DAG-CBOR tag 42 support under the `dag_cbor` feature, via `multi-cbor`.

## Install

Add this to your `Cargo.toml`:

```toml
[dependencies]
multi-cid = "0.5"
```

For DAG-CBOR tag 42 support:

```toml
[dependencies]
multi-cid = { version = "0.5", features = ["dag_cbor"] }
```

To use serde over the sealed VBARE form, turn off the defaults and carry the `vbare` form:

```toml
[dependencies]
multi-cid = { version = "0.5", default-features = false, features = ["std", "serde", "vbare", "dag_cbor"] }
```

MSRV: Rust 1.99 (Edition 2021).

## Upgrading from 0.4

0.5 carries the split of the serde wire forms into the `multiformats` and `vbare` features, as multi-util 3.0, multi-codec 4.1, and multi-hash 5.0 already did. The default build keeps `multiformats`, so the default serde bytes stay the 0.4 ones.

- The byte conversions of `Cid` (`From<Cid>` for `Vec<u8>`, and `TryFrom<&[u8]>` with `TryDecodeFrom`) moved behind the `multiformats` feature. A build with `default-features = false` and no wire form carries none, because the two forms have different bytes. A `vbare` build gives `Cid::seal` and `Cid::open` instead.
- To use serde over the sealed VBARE form, turn off the defaults and carry `vbare`:

  ```toml
  multi-cid = { version = "0.5", default-features = false, features = ["std", "serde", "vbare", "dag_cbor"] }
  ```

- A binary serde decode now rejects an input that carries bytes behind the multihash, because one serialized value is one CID. A `dag_cbor` build keeps the IPLD DAG-CBOR tag 42 envelope of 0.4, whose decode ignores bytes behind the nested multihash inside the envelope.

See [CHANGELOG.md](CHANGELOG.md) for the full list.

## Usage

```rust
use multi_cid::cid;
use multi_codec::Codec;
use multi_hash::Builder as MhBuilder;

// Create a multihash
let mut hasher = MhBuilder::new(Codec::Sha2256).unwrap();
hasher.update(b"hello world");
let hash = hasher.try_build().unwrap();

// Create a CID v1
let cid = cid::Builder::new(Codec::Sha2256)
    .with_target_codec(Codec::DagCbor)
    .with_hash(&hash)
    .try_build()
    .unwrap();

// Encode to bytes and round-trip (behind the `multiformats` feature)
let bytes: Vec<u8> = cid.clone().into();
let decoded = cid::Cid::try_from(&bytes[..]).unwrap();
assert_eq!(cid, decoded);
```

With the `vbare` feature, `Cid::seal` and `Cid::open` give the sealed bytes of the same CID: the schema version as a little-endian `u16`, then the BARE body of the `cid/v1.bare` schema. The body carries the varint of the version codec, the varint of the target codec, and the `data` of the sealed message of the nested multihash, with its own version header.

```rust,ignore
use multi_cid::prelude::*;

// the sealed bytes of the CID, and the round trip
let sealed = cid.seal();
assert_eq!(Cid::open(&sealed).unwrap(), cid);
```

With the `serde` feature on by default, `Cid` implements `Serialize` and `Deserialize`. Human-readable formats give a struct (`version`, `encoding`, `hash`). Binary formats give the bytes of the one wire form that the build enables: the multiformats bytes with the default features, and the sealed VBARE message with `vbare`. Under the `dag_cbor` feature of the multiformats form, binary formats carry the IPLD DAG-CBOR tag 42 envelope, as in 0.4.

## Feature Flags

| Feature | Default | Effect |
|---|---|---|
| `std` | yes | The `std` features of the `multi-*` dependencies. The `vbare` feature turns it on. |
| `serde` | yes | Enables serde serialization for `Cid`. Human-readable formats give a struct (`version`, `encoding`, `hash`); binary formats give the bytes of the one wire form that the build enables. The traits need exactly one wire form, so a build with `serde` and neither or both of `multiformats` and `vbare` does not compile. |
| `multiformats` | yes | The multiformats wire form in `serde::multiformats`: the varint of the version codec, the varint of the target codec, and the multiformats bytes of the multihash. It carries the byte conversions of `Cid` (`From<Cid>` for `Vec<u8>`, `TryFrom<&[u8]>`, and `TryDecodeFrom`), and with `serde` the binary serde bytes are these. |
| `vbare` | no | The sealed VBARE wire form in `serde::vbare`: `Cid::seal` and `Cid::open` through the `VbareValue` trait, the `CidVersioned` envelope of the `cid/v1.bare` schema, the `SCHEMA_VERSION` constant, and `WireError`. It turns on `std`. The schemas live in the crate's `schemas/vbare` directory. With `serde`, the binary serde bytes are the sealed message. |
| `dag_cbor` | yes | Enables CBOR tag 42 support for DAG-CBOR links via `multi-cbor`. Under the `multiformats` wire form, `Cid` serializes as a CBOR tag 42 byte string with the leading `Identity` codec per the [DAG-CBOR spec](https://github.com/ipld/specs/blob/master/block-layer/codecs/dag-cbor.md#links). |

## The Split from `bs-multicid`

The former `bs-multicid` workspace crate contained two types: `Cid` and `Vlad`. These types do not import from each other. They have disjoint dependency sets:

- `Cid` needs `multi-hash` for the `Multihash` field.
- `Vlad` needs `multi-key` and `multi-sig` for the inner `Multisig`.

Splitting the crate lets a downstream crate depend on only the type it needs. For example, `wacc` needs `Cid` but not `Vlad`, so `wacc` does not pull in `multi-key` or `multi-sig`.

The `multi-cid` crate is the `Cid` half. The `multi-vlad` crate is the `Vlad` half.

## Testing

The crate runs its test suite once per valid feature set, because the two wire forms cannot share a serde build:

```bash
# The default multiformats build, with the gates on
cargo test --features deprecated,legacy_chacha20_fallback,wasm

# The sealed vbare build (serde over the sealed bytes)
cargo test --no-default-features --features std,serde,vbare,dag_cbor,deprecated,legacy_chacha20_fallback,wasm

# Both wire forms in one build, without serde
cargo test --no-default-features --features std,multiformats,vbare,dag_cbor,deprecated,legacy_chacha20_fallback,wasm --test cross_form_tests

# Run specific test suites
cargo test --test serde_multiformats_binary --features deprecated,legacy_chacha20_fallback,wasm
cargo test --test serde_multiformats_readable --features deprecated,legacy_chacha20_fallback,wasm
cargo test --test serde_vbare --no-default-features --features std,serde,vbare,dag_cbor,deprecated,legacy_chacha20_fallback,wasm
cargo test --test vbare_tests --no-default-features --features std,vbare,dag_cbor,deprecated,legacy_chacha20_fallback,wasm
cargo test --test cross_form_tests --no-default-features --features std,multiformats,vbare,dag_cbor,deprecated,legacy_chacha20_fallback,wasm

# Run benchmarks
cargo bench
```

Linting and formatting:

```bash
cargo fmt --check
cargo clippy --all-targets --features deprecated,legacy_chacha20_fallback,wasm -- -D warnings
```

## Maintainers

- Dave Grantham <dwg@linuxprogrammer.org>

## Contribute

Pull requests go to the [`cryptidtech/multi-cid`](https://github.com/cryptidtech/multi-cid)
repository. Sign commits with GPG. Use Conventional Commits messages.

## License

Licensed under `Apache-2.0`.

See [`LICENSE`](LICENSE) for the full text.
