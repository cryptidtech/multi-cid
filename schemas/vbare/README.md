# Schemas

The VBARE schemas of `multi-cid`, compiled with the `vbare` feature. The Rust side lives in `src/serde/vbare`.

The build script compiles each file `v<version>.bare` into one Rust module of `OUT_DIR`. The module of `cid/v1.bare` is `cid_v1`.

A sealed message is the schema version as a little-endian `u16` of two bytes, and then the BARE body. The versions of each type start at `v1.bare`. A released version file stays unchanged. A change of the type adds the next version file.

The schemas hold no nested type. No schema file holds a copy of a nested type. The `hash` field of `Cid` carries the sealed bytes of the nested multihash of `multi-hash`, so one sealed message of a CID carries the schema header of the CID and, inside the `data` of its hash field, the schema header of the nested multihash.

The repository commits the schemas and not the generated code.

## cid

The top-level type `Cid` is one self-describing content identifier. The `codec` field is the BARE `uint` of the CID version codec multicodec code. The `target_codec` field is the BARE `uint` of the target codec multicodec code. The `hash` field is the BARE `data` of the sealed message of the multihash.

| Item | Value |
| --- | --- |
| Folder | `cid` |
| Versions | `v1.bare` |
| Use | The sealed bytes feed the cross-form mapping of a CID: the multiformats bytes of the same CID are the two codec varints and the multiformats bytes of the multihash, and the BARE body carries the same two codec values with the sealed multihash behind the schema header. They are stored and sent. |
| Owner crate | `multi-cid` |
