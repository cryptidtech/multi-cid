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

The `serde` module carries the one wire form of a CID, `serde::multiformats`. Its bytes are the varint of the version codec, the varint of the target codec, and the multiformats bytes of the multihash.

This crate contains only the `Cid` half of the former `bs-multicid` workspace crate. The `Vlad` half lives in the standalone `multi-vlad` crate. The split lets a downstream crate depend on only the type it needs: `multi-cid` depends on `multi-hash` but not on `multi-key` or `multi-sig`, which were only required by `Vlad`.

## Table of Contents

- [Features](#features)
- [Install](#install)
- [Upgrading from 0.5](#upgrading-from-05)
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
- One wire form. The `multiformats` feature carries the multiformats bytes of a CID: the varint of the version codec, the varint of the target codec, and the multiformats bytes of the multihash. With serde, binary formats carry these bytes.
- Byte round-trip. Behind the `multiformats` feature, `From<Cid>` for `Vec<u8>`, `TryFrom<&[u8]>`, and `TryDecodeFrom` carry the raw wire format.
- Serde integration under the `serde` feature. Human-readable formats give a struct (`version`, `encoding`, `hash`). Binary formats give the multiformats bytes.
- DAG-CBOR tag 42 support under the `dag_cbor` feature, via `multi-cbor`.

## Install

Add this to your `Cargo.toml`:

```toml
[dependencies]
multi-cid = "0.7"
```

For DAG-CBOR tag 42 support:

```toml
[dependencies]
multi-cid = { version = "0.7", features = ["dag_cbor"] }
```

MSRV: Rust 1.99 (Edition 2021).

## Upgrading from 0.5

0.6 carries only the multiformats serialization. The `serde` feature now enables `multiformats`, so every serde build carries one wire form.

- The default build needs no code change. The binary serde bytes stay the multiformats bytes, and a `dag_cbor` build keeps the IPLD DAG-CBOR tag 42 envelope.
- A binary serde decode rejects an input that carries bytes behind the multihash, because one serialized value is one CID. A `dag_cbor` build keeps the tag 42 envelope decode rules of 0.4 inside the envelope.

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

With the `serde` feature on by default, `Cid` implements `Serialize` and `Deserialize`. Human-readable formats give a struct (`version`, `encoding`, `hash`). Binary formats give the multiformats bytes. Under the `dag_cbor` feature, binary formats carry the IPLD DAG-CBOR tag 42 envelope.

## Feature Flags

| Feature | Default | Effect |
|---|---|---|
| `std` | yes | The `std` features of the `multi-*` dependencies. |
| `serde` | yes | Enables serde serialization for `Cid`, and enables `multiformats`. Human-readable formats give a struct (`version`, `encoding`, `hash`). Binary formats give the multiformats bytes. |
| `multiformats` | yes | The multiformats wire form in `serde::multiformats`: the varint of the version codec, the varint of the target codec, and the multiformats bytes of the multihash. It carries the byte conversions of `Cid` (`From<Cid>` for `Vec<u8>`, `TryFrom<&[u8]>`, and `TryDecodeFrom`), and with `serde` the binary serde bytes are these. |
| `dag_cbor` | yes | Enables CBOR tag 42 support for DAG-CBOR links via `multi-cbor`. Under the `multiformats` wire form, `Cid` serializes as a CBOR tag 42 byte string with the leading `Identity` codec per the [DAG-CBOR spec](https://github.com/ipld/specs/blob/master/block-layer/codecs/dag-cbor.md#links). |
| `pqc` | no | The post-quantum build profile, via `multi-hash/pqc`. Under `pqc`, the digests a CID carries build only with the 384-bit and 512-bit digest codecs of `multi_hash::Builder::new` (a Blake3 or Shake256 digest carries 48 or 64 octets). The decode of a CID whose multihash carries another codec stays permissive, so old data keeps parsing. |

This crate stores the multihash that the caller computes and defines no digest building of its own, so under `pqc` the rejection happens in `multi_hash`, where the multihash is built.

## The Split from `bs-multicid`

The former `bs-multicid` workspace crate contained two types: `Cid` and `Vlad`. These types do not import from each other. They have disjoint dependency sets:

- `Cid` needs `multi-hash` for the `Multihash` field.
- `Vlad` needs `multi-key` and `multi-sig` for the inner `Multisig`.

Splitting the crate lets a downstream crate depend on only the type it needs. For example, `wacc` needs `Cid` but not `Vlad`, so `wacc` does not pull in `multi-key` or `multi-sig`.

The `multi-cid` crate is the `Cid` half. The `multi-vlad` crate is the `Vlad` half.

## Testing

The crate carries one wire form, so one test run covers it. The alias gate features carry no code of this crate. The shared CI workflow turns them on:

```bash
# The default build, with the alias gates on
cargo test --features deprecated,legacy_chacha20_fallback,wasm

# Run specific test suites
cargo test --test serde_multiformats_binary --features deprecated,legacy_chacha20_fallback,wasm
cargo test --test serde_multiformats_readable --features deprecated,legacy_chacha20_fallback,wasm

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
