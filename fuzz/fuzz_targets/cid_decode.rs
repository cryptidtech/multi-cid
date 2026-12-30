#![no_main]

use libfuzzer_sys::fuzz_target;
use multi_trait::TryDecodeFrom;

// The multiformats wire form of a CID: `TryDecodeFrom` decodes the value
// at the start of the bytes and hands back the rest. A decoded CID
// encodes to exactly the bytes its decode consumed — the form carries one
// framing — and the encode re-decodes to the same value.
fuzz_target!(|data: &[u8]| {
    if let Ok((cid, remaining)) = multi_cid::Cid::try_decode_from(data) {
        // the bytes the decode consumed are the whole input behind the
        // remainder
        let consumed = &data[..data.len() - remaining.len()];

        // when the decode succeeds, the encode of the value is the
        // consumed bytes (the round-trip assert pattern of the family
        // targets)
        let encoded: Vec<u8> = cid.clone().into();
        assert_eq!(encoded.as_slice(), consumed, "encode != consumed bytes");

        // the encoded form re-decodes to the same CID
        let (again, rest) =
            multi_cid::Cid::try_decode_from(encoded.as_slice()).expect("encode re-decodes");
        assert_eq!(again, cid);
        assert_eq!(rest, b"");
    }

    // The goal is to verify the round-trip consistency of the multiformats
    // decode and to catch any logic errors
});
