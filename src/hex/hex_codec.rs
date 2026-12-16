// =============================================================================
//    Copyright (c) 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================
//! Hexadecimal byte codec.

use qubit_codec::ValueDecoder;
use qubit_codec::ValueEncoder;

use crate::MiscCodecError;
use crate::MiscCodecResult;
use crate::hex_codec_config::HexCodecConfig;

const LOWER_HEX_DIGITS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

const UPPER_HEX_DIGITS: [char; 16] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F',
];

/// Encodes and decodes hexadecimal byte strings.
///
/// `HexCodec` is an owned facade for whole byte slices. Whole-string prefix,
/// per-byte prefix, separator, and whitespace handling are part of
/// [`encode`](Self::encode) and [`decode`](Self::decode). Use
/// [`crate::HexByteCodec`] when a low-level
/// [`qubit_codec::Codec<Value = u8, Unit = u8>`] is
/// required.
///
/// # Examples
///
/// ```
/// use qubit_codec_misc::HexCodec;
///
/// let codec = HexCodec::new();
/// let encoded = codec.encode(&[0x1f, 0x8b]);
/// assert_eq!(encoded, "1f8b");
/// assert_eq!(codec.decode(&encoded).unwrap(), [0x1f, 0x8b]);
/// ```
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HexCodec {
    /// Configuration shared by whole-slice encoding and decoding operations.
    config: HexCodecConfig,
}

impl HexCodec {
    /// Creates a lowercase codec without prefix or separators.
    ///
    /// # Returns
    /// A hexadecimal codec using lowercase digits.
    #[inline]
    pub fn new() -> Self {
        Self::from_config(HexCodecConfig::new())
    }

    /// Creates an uppercase codec without prefix or separators.
    ///
    /// # Returns
    /// A hexadecimal codec using uppercase digits.
    #[inline]
    pub fn upper() -> Self {
        Self::from_config(HexCodecConfig::new().with_uppercase(true))
    }

    /// Creates a codec from an explicit configuration.
    ///
    /// # Parameters
    /// - `config`: Configuration moved into the codec without cloning.
    ///
    /// # Returns
    /// A codec owning the supplied configuration.
    #[inline]
    pub fn from_config(config: HexCodecConfig) -> Self {
        Self { config }
    }

    /// Returns the configuration used by this codec.
    ///
    /// # Returns
    /// A shared reference to this codec's configuration, borrowed from `self`.
    #[must_use = "inspect the configuration or retain the reference for later use"]
    #[inline]
    pub fn config(&self) -> &HexCodecConfig {
        &self.config
    }

    /// Sets whether encoded digits should be uppercase.
    ///
    /// # Parameters
    /// - `uppercase`: Whether to use uppercase hexadecimal digits.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_uppercase(mut self, uppercase: bool) -> Self {
        self.config = self.config.with_uppercase(uppercase);
        self
    }

    /// Sets a whole-output prefix.
    ///
    /// The prefix is written once before the encoded bytes and required once
    /// before decoded input. For example, using prefix `0x` encodes bytes as
    /// `0x1f8b`.
    ///
    /// # Parameters
    /// - `prefix`: Whole-output prefix text such as `0x`.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.config = self.config.with_prefix(prefix);
        self
    }

    /// Sets a per-byte prefix.
    ///
    /// The prefix is written before every encoded byte and required before
    /// every decoded byte. For example, using byte prefix `0x` and separator
    /// ` ` encodes bytes as `0x1f 0x8b`.
    /// When ASCII whitespace is ignored, a complete per-byte prefix is matched
    /// before additional whitespace is skipped.
    ///
    /// # Parameters
    /// - `prefix`: Per-byte prefix text such as `0x`.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_byte_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.config = self.config.with_byte_prefix(prefix);
        self
    }

    /// Sets a separator written and accepted between encoded bytes.
    ///
    /// With a non-empty separator, the two hexadecimal digits of each byte
    /// must be contiguous. Ignored ASCII whitespace may surround complete
    /// byte tokens and configured separators, but does not replace a required
    /// prefix or separator. Without a non-empty separator, ignored whitespace
    /// may also occur between the two digits of a byte. A complete structural
    /// token is matched before skipping additional whitespace. Non-whitespace
    /// separators are matched exactly; a whitespace-only separator still
    /// requires whitespace between bytes, and ignored ASCII whitespace may
    /// consume additional adjacent whitespace. Prefix case folding does not
    /// apply to separators.
    ///
    /// # Parameters
    /// - `separator`: Separator text.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_separator(mut self, separator: impl Into<String>) -> Self {
        self.config = self.config.with_separator(separator);
        self
    }

    /// Sets whether ASCII whitespace is ignored while decoding.
    ///
    /// With a non-empty separator, the two hexadecimal digits of each byte
    /// must be contiguous. Ignored ASCII whitespace may surround complete
    /// byte tokens and configured separators, but does not replace a required
    /// prefix or separator. Without a non-empty separator, ignored whitespace
    /// may also occur between the two digits of a byte. A complete structural
    /// token is matched before skipping additional whitespace. Non-whitespace
    /// separators are matched exactly; a whitespace-only separator still
    /// requires whitespace between bytes, and ignored ASCII whitespace may
    /// consume additional adjacent whitespace. Prefix case folding does not
    /// apply to separators.
    ///
    /// # Parameters
    /// - `ignore`: Whether to ignore ASCII whitespace.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_ignored_ascii_whitespace(mut self, ignore: bool) -> Self {
        self.config = self.config.with_ignored_ascii_whitespace(ignore);
        self
    }

    /// Sets whether ASCII case is ignored when decoding configured prefixes.
    ///
    /// This option affects whole-output prefixes and per-byte prefixes during
    /// decoding only. Encoding writes prefixes exactly as configured.
    ///
    /// # Parameters
    /// - `ignore`: Whether to ignore ASCII case while matching prefixes.
    ///
    /// # Returns
    /// The updated codec.
    #[inline]
    pub fn with_ignore_prefix_case(mut self, ignore: bool) -> Self {
        self.config = self.config.with_ignore_prefix_case(ignore);
        self
    }

    /// Encodes bytes into a hexadecimal string.
    ///
    /// # Parameters
    /// - `bytes`: Bytes to encode.
    ///
    /// # Returns
    /// Hexadecimal text.
    #[inline]
    #[must_use]
    pub fn encode(&self, bytes: &[u8]) -> String {
        let separator_len = self.config.separator.as_ref().map_or(0, String::len);
        let prefix_len = self.config.prefix.as_ref().map_or(0, String::len);
        let byte_prefix_len = self.config.byte_prefix.as_ref().map_or(0, String::len);
        let capacity = prefix_len.saturating_add(
            bytes
                .len()
                .saturating_mul(byte_prefix_len.saturating_add(2))
                .saturating_add(bytes.len().saturating_sub(1).saturating_mul(separator_len)),
        );
        let mut output = String::with_capacity(capacity);
        self.encode_into(bytes, &mut output);
        output
    }

    /// Appends the hexadecimal encoding of bytes to an existing string.
    ///
    /// Existing contents are preserved. Call `output.clear()` first to
    /// replace them. Each call writes its own configured whole-output prefix;
    /// no separator is inserted between existing contents and this call's
    /// output.
    ///
    /// # Parameters
    /// - `bytes`: Bytes to encode.
    /// - `output`: Destination string to append to.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_codec_misc::HexCodec;
    /// let codec = HexCodec::new();
    /// let mut output = String::from("header:");
    /// codec.encode_into(&[0xab], &mut output);
    /// assert_eq!(output, "header:ab");
    /// output.clear();
    /// codec.encode_into(&[0xcd], &mut output);
    /// assert_eq!(output, "cd");
    /// ```
    #[inline]
    pub fn encode_into(&self, bytes: &[u8], output: &mut String) {
        if let Some(prefix) = &self.config.prefix {
            output.push_str(prefix);
        }
        for (index, byte) in bytes.iter().enumerate() {
            if index > 0
                && let Some(separator) = &self.config.separator
            {
                output.push_str(separator);
            }
            if let Some(byte_prefix) = &self.config.byte_prefix {
                output.push_str(byte_prefix);
            }
            push_hex_byte(*byte, self.config.uppercase, output);
        }
    }

    /// Decodes hexadecimal text into bytes.
    ///
    /// # Parameters
    /// - `text`: Hexadecimal text.
    ///
    /// # Returns
    /// Decoded bytes.
    ///
    /// # Errors
    /// Returns [`MiscCodecError`] when a configured whole or per-byte prefix is
    /// missing, when the normalized digit count is odd, or when a non-hex
    /// digit is found. Returns [`MiscCodecError::InvalidInput`] for missing or
    /// trailing separators and incomplete formatted bytes; an unformatted odd
    /// nibble returns [`MiscCodecError::InvalidLength`]. In ignore-whitespace
    /// mode, a single-space separator accepts `"1f "` and decodes it as
    /// `[0x1f]`; strict mode returns [`MiscCodecError::InvalidInput`] for that
    /// input. A colon separator still rejects `"1f:"` in ignore-whitespace
    /// mode.
    #[inline]
    pub fn decode(&self, text: &str) -> MiscCodecResult<Vec<u8>> {
        let mut output = Vec::new();
        self.decode_into(text, &mut output)?;
        Ok(output)
    }

    /// Appends decoded hexadecimal bytes to an existing vector.
    ///
    /// Successful calls append decoded bytes. Call `output.clear()` first to
    /// replace existing contents. If decoding fails, elements and length from
    /// before this call are restored, though capacity may change. Contents
    /// cleared by the caller before this call are not protected by rollback.
    ///
    /// # Parameters
    /// - `text`: Hexadecimal text.
    /// - `output`: Destination byte vector to append to.
    ///
    /// # Errors
    /// Returns [`MiscCodecError`] when the input is malformed. On such an
    /// error, the vector's elements and length remain unchanged; its capacity
    /// may have changed.
    ///
    /// # Examples
    ///
    /// ```
    /// use qubit_codec_misc::HexCodec;
    /// let codec = HexCodec::new();
    /// let mut output = vec![0xa5];
    /// codec.decode_into("ab", &mut output).unwrap();
    /// assert_eq!(output, [0xa5, 0xab]);
    /// assert!(codec.decode_into("cd0g", &mut output).is_err());
    /// assert_eq!(output, [0xa5, 0xab]);
    /// output.clear();
    /// codec.decode_into("cd", &mut output).unwrap();
    /// assert_eq!(output, [0xcd]);
    /// ```
    #[inline]
    pub fn decode_into(&self, text: &str, output: &mut Vec<u8>) -> MiscCodecResult<()> {
        let original_len = output.len();
        if let Err(error) = self.decode_append(text, output) {
            output.truncate(original_len);
            return Err(error);
        }
        Ok(())
    }

    /// Decodes text by appending bytes directly to `output`.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    /// - `output`: Destination byte vector, which may contain existing bytes.
    ///
    /// # Returns
    /// `Ok(())` when all bytes are decoded.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::MissingPrefix`] when a configured prefix is
    /// absent, [`MiscCodecError::InvalidLength`] for an odd digit count,
    /// [`MiscCodecError::InvalidDigit`] for unsupported characters, or
    /// [`MiscCodecError::InvalidInput`] for malformed separator syntax.
    #[inline]
    fn decode_append(&self, text: &str, output: &mut Vec<u8>) -> MiscCodecResult<()> {
        let mut whitespace_prefixes = Vec::new();
        let start_index = self.consume_prefix(text, &mut whitespace_prefixes)?;
        let is_plain = !self.config.ignore_ascii_whitespace
            && self.config.byte_prefix.as_deref().is_none_or(str::is_empty)
            && self.config.separator.as_deref().is_none_or(str::is_empty);
        if is_plain {
            output.reserve(text.len().saturating_sub(start_index) / 2);
        }
        if let Some(separator) = self
            .config
            .separator
            .as_deref()
            .filter(|separator| !separator.is_empty())
        {
            return self.decode_separated(
                text,
                start_index,
                separator,
                output,
                &mut whitespace_prefixes,
            );
        }
        if let Some(byte_prefix) = self.config.byte_prefix.as_deref().filter(|prefix| !prefix.is_empty()) {
            return self.decode_byte_prefixed(
                text,
                byte_prefix,
                start_index,
                output,
                &mut whitespace_prefixes,
            );
        }
        self.decode_unprefixed(text, start_index, output)
    }

    /// Consumes the configured whole-output prefix.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    ///
    /// # Returns
    /// Byte index where byte parsing should start.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::MissingPrefix`] when a non-empty whole-output
    /// prefix is configured but absent.
    ///
    /// A complete configured prefix is matched before ignored ASCII whitespace
    /// is skipped, so whitespace that belongs to the prefix is preserved.
    #[inline]
    fn consume_prefix(
        &self,
        text: &str,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> MiscCodecResult<usize> {
        let Some(prefix) = self.config.prefix.as_deref().filter(|prefix| !prefix.is_empty()) else {
            return Ok(0);
        };
        self.find_structural_token(text, 0, prefix, true, whitespace_prefixes)
            .map(|index| index + prefix.len())
            .ok_or_else(|| MiscCodecError::MissingPrefix {
                prefix: prefix.to_owned(),
            })
    }

    /// Decodes separator-delimited input into bytes.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    /// - `index`: Byte index where parsing should start.
    /// - `separator`: Required separator between complete bytes.
    /// - `output`: Existing buffer to which decoded bytes are appended; an
    ///   error may leave bytes appended before the failure.
    ///
    /// # Returns
    /// `Ok(())` when all bytes are decoded.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::MissingPrefix`] when a configured per-byte
    /// prefix is absent, or [`MiscCodecError::InvalidInput`] when a byte or
    /// separator syntax is malformed.
    fn decode_separated(
        &self,
        text: &str,
        mut index: usize,
        separator: &str,
        output: &mut Vec<u8>,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> MiscCodecResult<()> {
        index = self.next_byte_start(text, index, whitespace_prefixes);
        if index >= text.len() {
            return Ok(());
        }
        loop {
            index = self.consume_byte_prefix(text, index, whitespace_prefixes)?;
            let (_, high_char, next_index) = read_required_hex_digit(text, index)?;
            let (_, low_char, next_index) = read_required_hex_digit(text, next_index)?;
            output.push(decode_hex_pair(high_char, low_char));
            index = next_index;

            let separator_index =
                self.next_separator_index(text, index, separator, whitespace_prefixes);
            if separator_index >= text.len() {
                return Ok(());
            }
            let rest = &text[separator_index..];
            if !rest.starts_with(separator) {
                return Err(invalid_hex_input(&format!(
                    "missing separator '{separator}' between hex bytes"
                )));
            }
            index = self.next_byte_start(
                text,
                separator_index + separator.len(),
                whitespace_prefixes,
            );
            if index >= text.len() {
                return Err(invalid_hex_input("separator must be followed by a hex byte"));
            }
        }
    }

    /// Consumes the configured per-byte prefix.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    /// - `index`: Current byte index.
    ///
    /// # Returns
    /// Index after the per-byte prefix, or `index` when no non-empty per-byte
    /// prefix is configured.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::MissingPrefix`] when the configured per-byte
    /// prefix is absent.
    #[inline]
    fn consume_byte_prefix(
        &self,
        text: &str,
        index: usize,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> MiscCodecResult<usize> {
        let Some(prefix) = self.config.byte_prefix.as_deref().filter(|prefix| !prefix.is_empty()) else {
            return Ok(index);
        };
        self.find_structural_token(text, index, prefix, true, whitespace_prefixes)
            .map(|found| found + prefix.len())
            .ok_or_else(|| MiscCodecError::MissingPrefix {
                prefix: prefix.to_owned(),
            })
    }

    /// Finds the position where the next separator must appear.
    ///
    /// # Parameters
    /// - `text`: Text being decoded.
    /// - `index`: Current byte index after a complete hex byte.
    /// - `separator`: Configured separator.
    ///
    /// # Returns
    /// Index where the separator must start, or `text.len()` when only ignored
    /// trailing whitespace remains.
    #[must_use]
    #[inline]
    fn next_separator_index(
        &self,
        text: &str,
        index: usize,
        separator: &str,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> usize {
        if separator.chars().all(|ch| ch.is_ascii_whitespace()) {
            let whitespace_end = self.skip_ascii_whitespace(text, index);
            if whitespace_end >= text.len() {
                return whitespace_end;
            }
        }
        self.find_structural_token(text, index, separator, false, whitespace_prefixes)
            .unwrap_or_else(|| self.skip_ignored(text, index))
    }

    /// Finds the next byte start while preserving a matching per-byte prefix.
    ///
    /// # Parameters
    /// - `text`: Text being decoded.
    /// - `index`: Byte index where the next byte may begin.
    ///
    /// # Returns
    /// The current index when a configured per-byte prefix matches, otherwise
    /// the first non-ignored-whitespace index. A structural prefix takes
    /// precedence over whitespace skipping.
    #[must_use]
    #[inline]
    fn next_byte_start(
        &self,
        text: &str,
        index: usize,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> usize {
        let prefix = self.config.byte_prefix.as_deref().filter(|prefix| !prefix.is_empty());
        if let Some(prefix) = prefix
            && let Some(found) =
                self.find_structural_token(text, index, prefix, true, whitespace_prefixes)
        {
            return found;
        }
        self.skip_ignored(text, index)
    }

    /// Finds a structural token at the current position or after ignored
    /// whitespace while preserving its alignment. Mixed markers scan the
    /// input whitespace run once and compare the marker once. Including the
    /// marker's leading-whitespace count, that is at most `n + 2 * m` byte
    /// checks. Whitespace-only tokens use KMP, bounding overlap scans to at
    /// most `2 * (n + m)` byte comparisons.
    ///
    /// # Parameters
    /// - `text`: Input text containing the structural token.
    /// - `index`: Byte index where the token search begins.
    /// - `token`: Structural token to match.
    /// - `prefix`: Whether the token uses the configured prefix case policy.
    ///
    /// # Returns
    /// The token's byte index, or `None` when no match is found.
    fn find_structural_token(
        &self,
        text: &str,
        index: usize,
        token: &str,
        prefix: bool,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> Option<usize> {
        if self.token_matches(&text[index..], token, prefix) {
            return Some(index);
        }
        if !self.config.ignore_ascii_whitespace {
            return None;
        }
        let marker_whitespace_len = token.bytes().take_while(u8::is_ascii_whitespace).count();
        if marker_whitespace_len == token.len() {
            return find_whitespace_token(text, index, token.as_bytes(), whitespace_prefixes);
        }
        let input_run_end = self.skip_ascii_whitespace(text, index);
        let input_whitespace_len = input_run_end - index;
        if marker_whitespace_len > input_whitespace_len {
            return None;
        }
        let candidate = input_run_end - marker_whitespace_len;
        self.token_matches(&text[candidate..], token, prefix)
            .then_some(candidate)
    }

    /// Matches a structural token using the configured prefix case policy.
    ///
    /// # Parameters
    /// - `text`: Input text at the candidate token position.
    /// - `token`: Structural token to match.
    /// - `prefix`: Whether to apply the configured prefix case policy.
    ///
    /// # Returns
    /// `true` when the token matches at the start of `text`.
    fn token_matches(&self, text: &str, token: &str, prefix: bool) -> bool {
        if prefix {
            self.starts_with_prefix(text, token)
        } else {
            text.starts_with(token)
        }
    }

    /// Decodes unprefixed input characters into bytes.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    /// - `index`: Byte index where parsing should start.
    /// - `output`: Existing buffer to which decoded bytes are appended; an
    ///   error may leave bytes appended before the failure.
    ///
    /// # Returns
    /// `Ok(())` when all bytes are decoded.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::InvalidLength`] when the normalized digit
    /// count is odd, or [`MiscCodecError::InvalidDigit`] for unsupported
    /// characters.
    fn decode_unprefixed(&self, text: &str, mut index: usize, output: &mut Vec<u8>) -> MiscCodecResult<()> {
        let mut pending = None;
        let mut digit_count = 0usize;
        while index < text.len() {
            let rest = &text[index..];
            let ch = rest.chars().next().expect("index is below text length");
            if self.config.ignore_ascii_whitespace && ch.is_ascii_whitespace() {
                index += ch.len_utf8();
                continue;
            }
            if hex_value(ch).is_some() {
                digit_count += 1;
                if let Some(high_char) = pending.take() {
                    output.push(decode_hex_pair(high_char, ch));
                } else {
                    pending = Some(ch);
                }
                index += ch.len_utf8();
                continue;
            }
            return Err(invalid_hex_digit(index, ch));
        }
        if !digit_count.is_multiple_of(2) {
            return Err(invalid_hex_length(digit_count));
        }
        Ok(())
    }

    /// Decodes byte-prefixed input characters into bytes.
    ///
    /// # Parameters
    /// - `text`: Text to decode.
    /// - `prefix`: Required prefix before each byte.
    /// - `index`: Byte index where parsing should start.
    /// - `output`: Existing buffer to which decoded bytes are appended; an
    ///   error may leave bytes appended before the failure.
    ///
    /// # Returns
    /// `Ok(())` when all bytes are decoded.
    ///
    /// # Errors
    /// Returns [`MiscCodecError::MissingPrefix`] when a byte prefix is missing,
    /// [`MiscCodecError::InvalidInput`] when a prefix is not followed by a
    /// complete byte, or [`MiscCodecError::InvalidDigit`] for unsupported
    /// characters.
    fn decode_byte_prefixed(
        &self,
        text: &str,
        prefix: &str,
        mut index: usize,
        output: &mut Vec<u8>,
        whitespace_prefixes: &mut Vec<(*const u8, usize, Vec<usize>)>,
    ) -> MiscCodecResult<()> {
        let mut digit_count = 0usize;
        while index < text.len() {
            index = self.next_byte_start(text, index, whitespace_prefixes);
            if index >= text.len() {
                break;
            }
            let rest = &text[index..];
            if !self.starts_with_prefix(rest, prefix) {
                return Err(MiscCodecError::MissingPrefix {
                    prefix: prefix.to_owned(),
                });
            }
            index += prefix.len();

            let mut pair_count = 0;
            let mut pair = [(0usize, '\0'); 2];
            while pair_count < 2 && index < text.len() {
                let rest = &text[index..];
                let ch = rest.chars().next().expect("index is below text length");
                if self.config.ignore_ascii_whitespace && ch.is_ascii_whitespace() {
                    index += ch.len_utf8();
                    continue;
                }
                if hex_value(ch).is_some() {
                    pair[pair_count] = (index, ch);
                    index += ch.len_utf8();
                    pair_count += 1;
                    digit_count += 1;
                    continue;
                }
                return Err(invalid_hex_digit(index, ch));
            }
            if pair_count != 2 {
                return Err(invalid_hex_input("byte prefix must be followed by two hex digits"));
            }
            output.push(decode_hex_pair(pair[0].1, pair[1].1));
        }
        if !digit_count.is_multiple_of(2) {
            return Err(invalid_hex_length(digit_count));
        }
        Ok(())
    }

    /// Skips ignored ASCII whitespace.
    ///
    /// # Parameters
    /// - `text`: Text being decoded.
    /// - `index`: Current byte index.
    ///
    /// # Returns
    /// The next byte index that should be parsed.
    #[must_use]
    #[inline]
    fn skip_ignored(&self, text: &str, mut index: usize) -> usize {
        while index < text.len() {
            let byte = text.as_bytes()[index];
            if self.config.ignore_ascii_whitespace && byte.is_ascii_whitespace() {
                index += 1;
                continue;
            }
            return index;
        }
        index
    }

    /// Skips ignored leading ASCII whitespace.
    ///
    /// # Parameters
    /// - `text`: Text being decoded.
    /// - `index`: Current byte index.
    ///
    /// # Returns
    /// The next byte index after ignored ASCII whitespace.
    #[must_use]
    #[inline]
    fn skip_ascii_whitespace(&self, text: &str, mut index: usize) -> usize {
        while self.config.ignore_ascii_whitespace && index < text.len() {
            if !text.as_bytes()[index].is_ascii_whitespace() {
                return index;
            }
            index += 1;
        }
        index
    }

    /// Tests whether `text` starts with a configured prefix.
    ///
    /// # Parameters
    /// - `text`: Text slice to inspect.
    /// - `prefix`: Configured prefix.
    ///
    /// # Returns
    /// `true` when `text` starts with `prefix`, honoring the configured
    /// ASCII case sensitivity for decoding prefixes.
    #[must_use]
    #[inline]
    fn starts_with_prefix(&self, text: &str, prefix: &str) -> bool {
        if !self.config.ignore_prefix_case {
            return text.starts_with(prefix);
        }
        let Some(candidate) = text.get(..prefix.len()) else {
            return false;
        };
        candidate.eq_ignore_ascii_case(prefix)
    }
}

/// Searches a whitespace run for a whitespace-only marker with KMP.
///
/// Prefix-table construction and scanning are linear in marker and input
/// lengths, including overlapping candidates such as `aaaaab` in many `a`s.
/// Markers whose first byte does not occur in their suffix use a direct scan:
/// matched prefixes cannot overlap, so only a mismatch boundary can be checked
/// twice and the total scan remains linear without allocating a prefix table.
///
/// # Parameters
/// - `text`: Input containing the whitespace run to search.
/// - `start`: Byte index where the search begins.
/// - `token`: Whitespace-only marker to find.
///
/// # Returns
/// The marker's byte index, or `None` when no match is found.
fn find_whitespace_token(
    text: &str,
    start: usize,
    token: &[u8],
    prefix_tables: &mut Vec<(*const u8, usize, Vec<usize>)>,
) -> Option<usize> {
    let bytes = text.as_bytes();
    if token.len() == 1 || !token[1..].contains(&token[0]) {
        let mut index = start;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            let end = index.checked_add(token.len());
            if end.and_then(|end| bytes.get(index..end)) == Some(token) {
                return Some(index);
            }
            index += 1;
        }
        return None;
    }

    // The token is borrowed from immutable codec configuration throughout
    // one decode, so its address and length identify repeated searches
    // without comparing every marker byte again.
    let token_ptr = token.as_ptr();
    let table_index = prefix_tables
        .iter()
        .position(|(cached_ptr, cached_len, _)| *cached_ptr == token_ptr && *cached_len == token.len());
    let table_index = table_index.unwrap_or_else(|| {
        let mut prefix = vec![0; token.len()];
        let mut matched = 0;
        for index in 1..token.len() {
            while matched > 0 && token[index] != token[matched] {
                matched = prefix[matched - 1];
            }
            if token[index] == token[matched] {
                matched += 1;
            }
            prefix[index] = matched;
        }
        prefix_tables.push((token_ptr, token.len(), prefix));
        prefix_tables.len() - 1
    });
    let prefix = &prefix_tables[table_index].2;

    let mut matched = 0;
    let mut index = start;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        while matched > 0 && bytes[index] != token[matched] {
            matched = prefix[matched - 1];
        }
        if bytes[index] == token[matched] {
            matched += 1;
        }
        if matched == token.len() {
            return Some(index + 1 - token.len());
        }
        index += 1;
    }
    None
}

impl Default for HexCodec {
    /// Creates a lowercase codec without prefix or separators.
    ///
    /// # Returns
    /// A codec configured with lowercase digits and no formatting tokens.
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl ValueEncoder<[u8]> for HexCodec {
    /// Error type used by the encoder contract; hexadecimal encoding itself
    /// has no failure cases.
    type Error = MiscCodecError;
    /// Complete hexadecimal representation of the supplied byte slice.
    type Output = String;

    /// Encodes the supplied bytes as lowercase or configured-case hexadecimal
    /// text, including the codec's configured prefixes and separators.
    ///
    /// # Parameters
    /// - `input`: Byte slice to encode.
    ///
    /// # Returns
    /// The complete encoded hexadecimal string.
    ///
    /// # Errors
    /// This implementation always succeeds and returns `Ok`.
    #[inline]
    fn encode(&mut self, input: &[u8]) -> Result<Self::Output, Self::Error> {
        Ok(HexCodec::encode(self, input))
    }
}

impl ValueDecoder<str> for HexCodec {
    /// Error type returned when the input violates the configured hex syntax.
    type Error = MiscCodecError;
    /// Decoded bytes, in the order represented by the input text.
    type Output = Vec<u8>;

    /// Decodes hexadecimal text according to this codec's configured prefix,
    /// separator, and whitespace rules.
    ///
    /// # Parameters
    /// - `input`: Hexadecimal text to decode.
    ///
    /// # Returns
    /// The decoded bytes when the input is valid.
    ///
    /// # Errors
    /// Returns the parsing error when the input is malformed or violates the
    /// configured formatting rules.
    #[inline]
    fn decode(&mut self, input: &str) -> Result<Self::Output, Self::Error> {
        HexCodec::decode(self, input)
    }
}

/// Converts one hex digit to its value.
///
/// # Parameters
/// - `ch`: Character to inspect.
///
/// # Returns
/// Nibble value, or `None` when `ch` is not a hex digit.
#[must_use]
#[inline]
pub(crate) fn hex_value(ch: char) -> Option<u8> {
    match ch {
        '0'..='9' => Some(ch as u8 - b'0'),
        'a'..='f' => Some(ch as u8 - b'a' + 10),
        'A'..='F' => Some(ch as u8 - b'A' + 10),
        _ => None,
    }
}

/// Builds an invalid hexadecimal digit error.
///
/// # Parameters
/// - `index`: Byte index of the invalid character in the original input.
/// - `character`: Invalid character.
///
/// # Returns
/// A radix-16 digit error.
pub(crate) fn invalid_hex_digit(index: usize, character: char) -> MiscCodecError {
    MiscCodecError::InvalidDigit {
        radix: 16,
        index,
        character,
    }
}

/// Builds an invalid hexadecimal length error.
///
/// # Parameters
/// - `actual`: Number of normalized hexadecimal digits.
///
/// # Returns
/// An invalid length error describing the even-digit requirement.
fn invalid_hex_length(actual: usize) -> MiscCodecError {
    MiscCodecError::InvalidLength {
        context: "hex digits",
        expected: "an even number of digits".to_owned(),
        actual,
    }
}

/// Builds an invalid hexadecimal input error.
///
/// # Parameters
/// - `reason`: Human-readable reason the input was rejected.
///
/// # Returns
/// An invalid input error for the hexadecimal codec.
fn invalid_hex_input(reason: &str) -> MiscCodecError {
    MiscCodecError::InvalidInput {
        codec: "hex",
        reason: reason.to_owned(),
    }
}

/// Reads one required hexadecimal digit at a byte boundary.
///
/// # Parameters
/// - `text`: Text being decoded.
/// - `index`: Byte index where the digit is expected.
///
/// # Returns
/// Original digit index, digit character, and the next byte index.
///
/// # Errors
/// Returns [`MiscCodecError::InvalidInput`] when input ends before the digit,
/// or [`MiscCodecError::InvalidDigit`] when the next character is not hex.
#[inline]
fn read_required_hex_digit(text: &str, index: usize) -> MiscCodecResult<(usize, char, usize)> {
    let rest = &text[index..];
    let Some(character) = rest.chars().next() else {
        return Err(invalid_hex_input("expected a hexadecimal digit"));
    };
    if hex_value(character).is_none() {
        return Err(invalid_hex_digit(index, character));
    }
    Ok((index, character, index + character.len_utf8()))
}

/// Decodes two hexadecimal characters into one byte.
///
/// # Parameters
/// - `high_char`: High-nibble character.
/// - `low_char`: Low-nibble character.
///
/// # Returns
/// The decoded byte.
///
/// The callers validate both characters before constructing the pair.
#[must_use]
#[inline]
fn decode_hex_pair(high_char: char, low_char: char) -> u8 {
    let high = hex_value(high_char).expect("validated hexadecimal digit");
    let low = hex_value(low_char).expect("validated hexadecimal digit");
    (high << 4) | low
}

/// Appends one encoded byte to `output`.
///
/// # Parameters
/// - `byte`: Byte to encode.
/// - `uppercase`: Whether to use uppercase digits.
/// - `output`: Destination string.
#[inline]
fn push_hex_byte(byte: u8, uppercase: bool, output: &mut String) {
    output.push(hex_digit(byte >> 4, uppercase));
    output.push(hex_digit(byte & 0x0f, uppercase));
}

/// Converts one nibble to a hexadecimal digit.
///
/// # Parameters
/// - `value`: Nibble value.
/// - `uppercase`: Whether to use uppercase digits.
///
/// # Returns
/// Hexadecimal digit. Values above `0x0f` are masked to their low nibble.
#[must_use]
#[inline]
pub(crate) fn hex_digit(value: u8, uppercase: bool) -> char {
    let digits = if uppercase {
        &UPPER_HEX_DIGITS
    } else {
        &LOWER_HEX_DIGITS
    };
    digits[(value & 0x0f) as usize]
}
