// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Fuzzes configurable hexadecimal encoding and decoding.

#![no_main]

use libfuzzer_sys::fuzz_target;
use qubit_codec_misc::HexCodec;

const MAX_INPUT_LEN: usize = 4 * 1024;

fuzz_target!(|data: &[u8]| {
    let data = &data[..data.len().min(MAX_INPUT_LEN)];
    let (flags, bytes) = data
        .split_first()
        .map_or((0_u8, &[][..]), |(flags, bytes)| (*flags, bytes));
    let mut codec = HexCodec::new()
        .with_uppercase(flags & 1 != 0)
        .with_ignored_ascii_whitespace(flags & 16 != 0)
        .with_ignore_prefix_case(flags & 32 != 0);
    // Bits 2/4/8 select whole prefix, byte prefix, and separator; bit 64
    // enables whitespace-bearing structures, while bit 128 selects a tabbed
    // byte prefix. Structure flags may be combined.
    if flags & 2 != 0 {
        codec = codec.with_prefix(if flags & 64 != 0 { " 0x" } else { "0x" });
    }
    if flags & 4 != 0 {
        codec = codec.with_byte_prefix(if flags & 128 != 0 { "\t0x" } else { "0x" });
    }
    if flags & 8 != 0 {
        codec = codec.with_separator(if flags & 64 != 0 { " : " } else { " " });
    }

    let encoded = codec.encode(bytes);
    assert_eq!(bytes, codec.decode(&encoded).expect("hex roundtrip"));
    if flags & 16 != 0 {
        let decorated = format!("\t{}", encoded.replace(" : ", "\t : "));
        assert_eq!(bytes, codec.decode(&decorated).expect("hex structural whitespace"));
    }

    let mut rollback_payload = bytes.to_vec();
    if rollback_payload.is_empty() {
        rollback_payload.push(0);
    }
    rollback_payload.push(0x5a);
    let mut malformed = codec.encode(&rollback_payload);
    malformed.pop();
    malformed.push('g');
    let mut output = vec![0xa5, 0x3c];
    let original = output.clone();
    assert!(codec.decode_into(&malformed, &mut output).is_err());
    assert_eq!(original, output);

    // This fixed payload decodes one byte before the malformed final digit.
    let fixed_codec = HexCodec::new();
    let mut fixed_malformed = fixed_codec.encode(&[0x12, 0x34]);
    fixed_malformed.pop();
    fixed_malformed.push('g');
    let mut fixed_output = vec![0xa5];
    let fixed_original = fixed_output.clone();
    assert!(fixed_codec
        .decode_into(&fixed_malformed, &mut fixed_output)
        .is_err());
    assert_eq!(fixed_original, fixed_output);
    if let Ok(text) = std::str::from_utf8(bytes) {
        let _ = codec.decode(text);
    }
});
