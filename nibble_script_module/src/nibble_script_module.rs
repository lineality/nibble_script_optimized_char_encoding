// nibble_script_module.rs
//! nibble_script_module
//!
//! // =============================================================================
//! // ERROR LOGGING SYSTEM
//! // =============================================================================
//! ## Project Context: Production-Safe Error Logging
//!
//! The `append_to_error_log()` function provides terse error logging for
//! recoverable failures during batch operations (e.g., one bad file in a
//! directory shouldn't stop processing of all other files).
//!
//! ## Design Requirements
//!
//! ### Security First
//! Production error logs must NEVER contain:
//! - File paths (reveals system structure)
//! - File contents (data leak)
//! - Filenames (reveals user data)
//! - Environment variables
//! - Internal implementation details
//!
//! This prevents the common security vulnerability where "developers
//! accidentally left development code in the software" - debug information
//! must not appear in production builds.
//!
//! ### What Gets Logged
//! Only terse error enum strings are written:
//! ```
//! err no read file
//! err no write file
//! err not file
//! ```
//! Each line is one error. No context. No data. Just the error type.
//!
//! ### Zero Heap Requirement
//! - No `format!()` macro (uses heap)
//! - No `String` allocation
//! - Static string slices written directly to file
//! - Satisfies project requirement: zero dynamic memory allocation
//!
//! ### Test Isolation
//! The function is disabled during test runs via `#[cfg(not(test))]`.
//! This prevents:
//! - Test pollution of `nibble_error_log.txt` in working directory
//! - Parallel test conflicts (tests run concurrently)
//! - False test failures from filesystem side effects
//!
//! ## Verifying Error Logging Works
//!
//! To manually test in production build:
//! ```bash
//! # Build release binary
//! cargo build --release
//!
//! # Run batch operation with intentional errors
//! # (e.g., directory with unreadable files, wrong permissions)
//! ./target/release/nibble_script_module
//!
//! # Check log was created and contains terse errors
//! cat nibble_error_log.txt
//! ```
//!
//! Expected log format (one error per line):
//! ```
//! err no read file
//! err invalid path
//! err not file
//! ```
//!
//! ## Implementation Note
//! Error logging is non-critical - if the log file cannot be written
//! (permissions, disk full, etc.), the error is silently ignored and
//! batch processing continues. This prevents cascading failures.
#![forbid(unsafe_code)]

/// All error conditions in Nibble Script operations
///
/// ## Error Categories
/// - **I/O Errors**: File/directory access failures
/// - **Format Errors**: Invalid input or encoding issues
/// - **Validation Errors**: Argument or path validation failures
///
/// ## Memory Safety
/// All variants use static string slices - no heap allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NibbleError {
    /// Cannot read specified file
    NoReadFile,

    /// Cannot write to file
    NoWriteFile,

    /// Path is not a file
    NotFile,

    /// Path is not a directory
    NotDir,

    /// Invalid path provided
    InvalidPath,

    /// Buffer too small for operation
    BufferTooSmall,

    /// Invalid encoding mode
    InvalidMode,
    // Generic error with context
    OtherErr(&'static str),
}

/// Result type alias for Nibble Script operations
pub type NibbleResult<T> = Result<T, NibbleError>;

// =============================================================================
// DEBUG FILE LOGGING (Debug builds only)
// =============================================================================

/// Encoding mode selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingMode {
    /// Alpha mode: no numbers, letter-focused (d,i,t,k,a,f,g,l,b,p,n,r,c,v,h,')
    Alpha,
    /// Alphanumeric mode: preserves 0-9 digits (0-9,n,r,c,v,h,')
    Alphanumeric,
}

// =============================================================================
// ALPHA MODE ENCODING TABLES (Mode 1)
// =============================================================================

/// Alpha mode: Nibble to character mapping
///
/// Memory: Const array in program binary (no allocation)
const ALPHA_NIBBLE_TO_CHAR: [char; 16] = [
    'd',  // 0x0
    'i',  // 0x1
    't',  // 0x2
    'k',  // 0x3
    'a',  // 0x4
    'f',  // 0x5
    'g',  // 0x6
    'l',  // 0x7
    'b',  // 0x8
    'p',  // 0x9
    'n',  // 0xA
    'r',  // 0xB
    'c',  // 0xC
    'v',  // 0xD
    'h',  // 0xE
    '\'', // 0xF
];

/// Alpha mode: Character to nibble mapping
///
/// Returns nibble value (0x0-0xF) for valid characters, None for invalid.
///
/// Memory: Stack-only operation (no allocation)
const fn alpha_char_to_nibble(c: char) -> Option<u8> {
    match c {
        'd' => Some(0x0),
        'i' => Some(0x1),
        't' => Some(0x2),
        'k' => Some(0x3),
        'a' => Some(0x4),
        'f' => Some(0x5),
        'g' => Some(0x6),
        'l' => Some(0x7),
        'b' => Some(0x8),
        'p' => Some(0x9),
        'n' => Some(0xA),
        'r' => Some(0xB),
        'c' => Some(0xC),
        'v' => Some(0xD),
        'h' => Some(0xE),
        '\'' => Some(0xF),
        _ => None,
    }
}

// =============================================================================
// ALPHANUMERIC MODE ENCODING TABLES (Mode 2)
// =============================================================================

/// Alphanumeric mode: Nibble to character mapping
///
/// Memory: Const array in program binary (no allocation)
const ALPHANUM_NIBBLE_TO_CHAR: [char; 16] = [
    '0',  // 0x0
    '1',  // 0x1
    '2',  // 0x2
    '3',  // 0x3
    '4',  // 0x4
    '5',  // 0x5
    '6',  // 0x6
    '7',  // 0x7
    '8',  // 0x8
    '9',  // 0x9
    'n',  // 0xA
    'r',  // 0xB
    'c',  // 0xC
    'v',  // 0xD
    'h',  // 0xE
    '\'', // 0xF
];

/// Alphanumeric mode: Character to nibble mapping
///
/// Returns nibble value (0x0-0xF) for valid characters, None for invalid.
///
/// Memory: Stack-only operation (no allocation)
const fn alphanum_char_to_nibble(c: char) -> Option<u8> {
    match c {
        '0' => Some(0x0),
        '1' => Some(0x1),
        '2' => Some(0x2),
        '3' => Some(0x3),
        '4' => Some(0x4),
        '5' => Some(0x5),
        '6' => Some(0x6),
        '7' => Some(0x7),
        '8' => Some(0x8),
        '9' => Some(0x9),
        'n' => Some(0xA),
        'r' => Some(0xB),
        'c' => Some(0xC),
        'v' => Some(0xD),
        'h' => Some(0xE),
        '\'' => Some(0xF),
        _ => None,
    }
}

// =============================================================================
// TEXT PREPROCESSING
// =============================================================================

/// Converts single digit character to word
///
/// ## Project Context
/// Part of Alpha mode preprocessing. Numbers must be spelled out since
/// Alpha mode doesn't preserve digit characters.
///
/// Memory: Returns static string slice (no allocation)
///
/// ## Examples
/// - '0' → "zero"
/// - '5' → "five"
/// - 'a' → None (not a digit)
fn digit_to_word(c: char) -> Option<&'static str> {
    match c {
        '0' => Some("zero"),
        '1' => Some("one"),
        '2' => Some("two"),
        '3' => Some("three"),
        '4' => Some("four"),
        '5' => Some("five"),
        '6' => Some("six"),
        '7' => Some("seven"),
        '8' => Some("eight"),
        '9' => Some("nine"),
        _ => None,
    }
}

/// Applies letter compression rules for both modes
///
/// ## Project Context
/// Stage 1 of preprocessing: Reduce character set by substituting similar letters.
/// These rules apply to both Alpha and Alphanumeric modes.
///
/// ## Compression Rules
/// - e → a
/// - o, u → v
/// - w → vv (handled by caller as two 'v' characters)
/// - j, y → i
/// - z, s → f
/// - q → c
/// - m → nn (handled by caller as two 'n' characters)
/// - x → k
///
/// Memory: Stack-only operation (no allocation)
///
/// ## Examples
/// - 'e' → 'a'
/// - 'o' → 'v'
/// - 'w' → 'w' (caller must handle double-output)
/// - 'm' → 'm' (caller must handle double-output)
/// - 'a' → 'a' (no change)
fn compress_letter(c: char) -> char {
    match c {
        'e' => 'a',
        'o' | 'u' => 'v',
        'j' | 'y' => 'i',
        'z' | 's' => 'f',
        'q' => 'c',
        'x' => 'k',
        // Note: 'w' and 'm' handled specially by caller (double output)
        _ => c,
    }
}

/// Applies number compression rules for Alphanumeric mode
///
/// ## Project Context
/// Stage 2 of Alphanumeric mode preprocessing: Map remaining letters to digits
/// to maximize numeric character preservation.
///
/// ## Compression Rules (Alphanumeric Mode Only)
/// - d → 0
/// - p → 9
/// - b → 8
/// - l → 7
/// - g → 6
/// - f → 5
/// - a → 4
/// - k → 3
/// - t → 2
/// - i → 1
///
/// Memory: Stack-only operation (no allocation)
fn compress_to_digit(c: char) -> char {
    match c {
        'd' => '0',
        'p' => '9',
        'b' => '8',
        'l' => '7',
        'g' => '6',
        'f' => '5',
        'a' => '4',
        'k' => '3',
        't' => '2',
        'i' => '1',
        _ => c,
    }
}

/// Preprocesses text for encoding (Alpha mode)
///
/// ## Project Context
/// Implements the 4-step Alpha mode preprocessing pipeline:
/// 1. Lowercase
/// 2. Convert digits to words (e.g., "3" → "three ")
/// 3. Replace non-alphabetic with '
/// 4. Apply letter compression rules
///
/// ## Process Flow
/// "Hello World 303!" →
/// "hello world 303!" →
/// "hello world three zero three " →
/// "hello'world'three'zero'three'" →
/// "hallv'vvvrld'thraa'farv'thraa'"
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - input: Source text (any UTF-8)
/// - output: Pre-allocated buffer for result
///
/// ## Returns
/// - Ok(written_len): Number of bytes written to output
/// - Err(BufferTooSmall): Output buffer insufficient
///
/// ## Safety
/// - Bounded: Output may be longer than input (digit expansion)
/// - Defensive: Checks buffer space before each write
pub fn preprocess_alpha(input: &str, output: &mut [u8]) -> NibbleResult<usize> {
    let mut pos = 0;

    for c in input.chars() {
        // Step 1: Lowercase (handled by char iteration)
        let c_lower = c.to_ascii_lowercase();

        // Step 2: Convert digits to words
        if let Some(word) = digit_to_word(c_lower) {
            // Process each character of the word through compression
            for word_char in word.chars() {
                let compressed = compress_letter(word_char);

                // Handle double-output cases: w→vv, m→nn
                if word_char == 'w' {
                    if pos + 2 > output.len() {
                        return Err(NibbleError::BufferTooSmall);
                    }
                    output[pos] = b'v';
                    output[pos + 1] = b'v';
                    pos += 2;
                } else if word_char == 'm' {
                    if pos + 2 > output.len() {
                        return Err(NibbleError::BufferTooSmall);
                    }
                    output[pos] = b'n';
                    output[pos + 1] = b'n';
                    pos += 2;
                } else {
                    if pos >= output.len() {
                        return Err(NibbleError::BufferTooSmall);
                    }
                    output[pos] = compressed as u8;
                    pos += 1;
                }
            }

            // Add space after word
            if pos >= output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'\'';
            pos += 1;
            continue;
        }

        // Step 3: Replace non-alphabetic with '
        if !c_lower.is_ascii_alphabetic() {
            if pos >= output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'\'';
            pos += 1;
            continue;
        }

        // Step 4: Apply letter compression
        let compressed = compress_letter(c_lower);

        // Handle double-output cases: w→vv, m→nn
        if c_lower == 'w' {
            if pos + 2 > output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'v';
            output[pos + 1] = b'v';
            pos += 2;
        } else if c_lower == 'm' {
            if pos + 2 > output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'n';
            output[pos + 1] = b'n';
            pos += 2;
        } else {
            if pos >= output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = compressed as u8;
            pos += 1;
        }
    }

    Ok(pos)
}

/// Preprocesses text for encoding (Alphanumeric mode)
///
/// ## Project Context
/// Implements the 4-step Alphanumeric mode preprocessing pipeline:
/// 1. Lowercase
/// 2. Replace non-alphanumeric with '
/// 3. Apply letter compression rules
/// 4. Apply number compression rules (letters → digits)
///
/// ## Process Flow
/// "Hello World 303!" →
/// "hello world 303!" →
/// "hello'world'303'" →
/// "hallv'vvvrld'303'" →
/// "h477v'vvvr70'303'"
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - input: Source text (any UTF-8)
/// - output: Pre-allocated buffer for result
///
/// ## Returns
/// - Ok(written_len): Number of bytes written to output
/// - Err(BufferTooSmall): Output buffer insufficient
pub fn preprocess_alphanum(input: &str, output: &mut [u8]) -> NibbleResult<usize> {
    let mut pos = 0;

    for c in input.chars() {
        // Step 1: Lowercase
        let c_lower = c.to_ascii_lowercase();

        // Step 2: Replace non-alphanumeric with '
        if !c_lower.is_ascii_alphanumeric() {
            if pos >= output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'\'';
            pos += 1;
            continue;
        }

        // Digits pass through unchanged
        if c_lower.is_ascii_digit() {
            if pos >= output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = c_lower as u8;
            pos += 1;
            continue;
        }

        // Step 3: Apply letter compression
        let compressed = compress_letter(c_lower);

        // Handle double-output cases: w→vv, m→nn
        if c_lower == 'w' {
            if pos + 2 > output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'v';
            output[pos + 1] = b'v';
            pos += 2;
            continue;
        } else if c_lower == 'm' {
            if pos + 2 > output.len() {
                return Err(NibbleError::BufferTooSmall);
            }
            output[pos] = b'n';
            output[pos + 1] = b'n';
            pos += 2;
            continue;
        }

        // Step 4: Apply number compression (letters → digits)
        let final_char = compress_to_digit(compressed);

        if pos >= output.len() {
            return Err(NibbleError::BufferTooSmall);
        }
        output[pos] = final_char as u8;
        pos += 1;
    }

    Ok(pos)
}

// /// Encodes preprocessed nibble-script text to nibble values
// ///
// /// ## Project Context
// /// Converts nibble-script characters to their 4-bit numeric representations.
// /// This is the final step before byte packing.
// ///
// /// Memory: Writes to user-provided buffer (no allocation)
// ///
// /// ## Parameters
// /// - input: Preprocessed nibble-script text (valid characters only)
// /// - output: Buffer for nibble values (0x0-0xF per byte)
// /// - mode: Encoding mode (selects character→nibble mapping)
// ///
// /// ## Returns
// /// - Ok(written_len): Number of nibbles written
// /// - Err(InvalidMode): Unrecognized character for selected mode
// ///
// /// ## Safety
// /// - Defensive: Returns error on invalid characters (doesn't panic)
// /// - Bounded: Output length = input length (1:1 mapping)
// pub fn encode_to_nibbles(
//     input: &[u8],
//     output: &mut [u8],
//     mode: EncodingMode,
// ) -> NibbleResult<usize> {
//     if output.len() < input.len() {
//         return Err(NibbleError::BufferTooSmall);
//     }

//     for (i, &byte) in input.iter().enumerate() {
//         let c = byte as char;

//         let nibble = match mode {
//             EncodingMode::Alpha => alpha_char_to_nibble(c),
//             EncodingMode::Alphanumeric => alphanum_char_to_nibble(c),
//         };

//         match nibble {
//             Some(n) => output[i] = n,
//             None => return Err(NibbleError::InvalidMode),
//         }
//     }

//     Ok(input.len())
// }

/// Encodes preprocessed nibble-script text to nibble values
///
/// ## Project Context
/// Converts nibble-script characters to their 4-bit numeric representations.
/// This is the final step before byte packing.
///
/// ## Zero-Heap Design Pattern
/// User provides both input AND output buffers. Function writes results into
/// the output buffer and returns the count of bytes written. This avoids
/// allocating a new Vec or String for results.
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - `input`: Preprocessed nibble-script text (valid characters only)
/// - `result_buffer`: Pre-allocated buffer where nibble values will be written
/// - `mode`: Encoding mode (selects character→nibble mapping)
///
/// ## Returns
/// - `Ok(written_count)`: Number of nibbles written into result_buffer
/// - `Err(InvalidMode)`: Unrecognized character for selected mode
///
/// ## Usage Example
/// ```
/// let input = b"hallv";
/// let mut result_buffer = [0u8; 8];
/// let count = encode_to_nibbles(input, &mut result_buffer, EncodingMode::Alpha)?;
/// // result_buffer now contains [0x4, 0xE, 0x7, 0x7, 0xD] (first 'count' bytes valid)
/// ```
///
/// ## Safety
/// - Defensive: Returns error on invalid characters (doesn't panic)
/// - Bounded: Output length = input length (1:1 mapping)
/// - Debug: Assertions show which character failed (not in production)
pub fn encode_to_nibbles(
    input: &[u8],
    result_buffer: &mut [u8],
    mode: EncodingMode,
) -> NibbleResult<usize> {
    if result_buffer.len() < input.len() {
        return Err(NibbleError::BufferTooSmall);
    }

    for (i, &byte) in input.iter().enumerate() {
        let c = byte as char;

        let nibble = match mode {
            EncodingMode::Alpha => alpha_char_to_nibble(c),
            EncodingMode::Alphanumeric => alphanum_char_to_nibble(c),
        };

        match nibble {
            Some(n) => result_buffer[i] = n,
            None => {
                // Debug assertion: Show what failed (not in production)
                #[cfg(debug_assertions)]
                {
                    eprintln!(
                        "[DEBUG] encode_to_nibbles failed: char '{}' (byte 0x{:02X}) at position {} is invalid for {:?} mode",
                        if c.is_ascii_graphic() { c } else { '?' },
                        byte,
                        i,
                        mode
                    );
                }

                return Err(NibbleError::InvalidMode);
            }
        }
    }

    Ok(input.len())
}

/// Decodes nibble values back to characters
///
/// ## Project Context
/// Converts 4-bit nibble values back to readable nibble-script characters.
/// Used for unpacking binary .nibbletxt files to human-readable form.
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - input: Array of nibble values (0x0-0xF per byte)
/// - output: Buffer for character output
/// - mode: Encoding mode (selects nibble→character mapping)
/// - uppercase: true for uppercase output, false for lowercase
///
/// ## Returns
/// - Ok(written_len): Number of bytes written
/// - Err(BufferTooSmall): Output buffer insufficient
///
/// ## Safety
/// - Bounded: Output length = input length (1:1 mapping)
/// - Defensive: All nibbles are valid (0x0-0xF maps to defined characters)
pub fn decode_from_nibbles(
    input: &[u8],
    output: &mut [u8],
    mode: EncodingMode,
    uppercase: bool,
) -> NibbleResult<usize> {
    if output.len() < input.len() {
        return Err(NibbleError::BufferTooSmall);
    }

    let char_table = match mode {
        EncodingMode::Alpha => &ALPHA_NIBBLE_TO_CHAR,
        EncodingMode::Alphanumeric => &ALPHANUM_NIBBLE_TO_CHAR,
    };

    for (i, &nibble) in input.iter().enumerate() {
        // Defensive: Ensure nibble is in valid range
        if nibble > 0xF {
            return Err(NibbleError::InvalidMode);
        }

        let c = char_table[nibble as usize];
        let c_final = if uppercase && c.is_ascii_alphabetic() {
            c.to_ascii_uppercase()
        } else {
            c
        };

        output[i] = c_final as u8;
    }

    Ok(input.len())
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_digit_to_word() {
        assert_eq!(digit_to_word('0'), Some("zero"));
        assert_eq!(digit_to_word('5'), Some("five"));
        assert_eq!(digit_to_word('9'), Some("nine"));
        assert_eq!(digit_to_word('a'), None);
    }

    #[test]
    fn test_compress_letter() {
        assert_eq!(compress_letter('e'), 'a');
        assert_eq!(compress_letter('o'), 'v');
        assert_eq!(compress_letter('u'), 'v');
        assert_eq!(compress_letter('j'), 'i');
        assert_eq!(compress_letter('z'), 'f');
        assert_eq!(compress_letter('q'), 'c');
        assert_eq!(compress_letter('x'), 'k');
        assert_eq!(compress_letter('a'), 'a');
    }

    #[test]
    fn test_compress_to_digit() {
        assert_eq!(compress_to_digit('d'), '0');
        assert_eq!(compress_to_digit('i'), '1');
        assert_eq!(compress_to_digit('t'), '2');
        assert_eq!(compress_to_digit('a'), '4');
        assert_eq!(compress_to_digit('n'), 'n'); // Not in digit map
    }

    #[test]
    fn test_preprocess_alpha_basic() {
        let mut output = [0u8; 64];
        let len = preprocess_alpha("Hello", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "hallv");
    }

    #[test]
    fn test_preprocess_alpha_with_numbers() {
        let mut output = [0u8; 64];
        let len = preprocess_alpha("303", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "three zero three ");
    }

    #[test]
    fn test_preprocess_alpha_with_special_chars() {
        let mut output = [0u8; 64];
        let len = preprocess_alpha("Hello!", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "hallv'");
    }

    #[test]
    fn test_preprocess_alpha_double_chars() {
        let mut output = [0u8; 64];
        let len = preprocess_alpha("wow mom", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "vvvvv'nnvnn");
    }

    #[test]
    fn test_preprocess_alphanum_basic() {
        let mut output = [0u8; 64];
        let len = preprocess_alphanum("Hello", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "h477v");
    }

    #[test]
    fn test_preprocess_alphanum_with_numbers() {
        let mut output = [0u8; 64];
        let len = preprocess_alphanum("303", &mut output).unwrap();
        let result = std::str::from_utf8(&output[..len]).unwrap();
        assert_eq!(result, "303");
    }

    #[test]
    fn test_encode_decode_alpha_roundtrip() {
        let input = b"hallv";
        let mut nibbles = [0u8; 8];
        let mut decoded = [0u8; 8];

        let nib_len = encode_to_nibbles(input, &mut nibbles, EncodingMode::Alpha).unwrap();
        let dec_len = decode_from_nibbles(
            &nibbles[..nib_len],
            &mut decoded,
            EncodingMode::Alpha,
            false,
        )
        .unwrap();

        assert_eq!(&decoded[..dec_len], input);
    }

    #[test]
    fn test_encode_decode_alphanum_roundtrip() {
        let input = b"h477v";
        let mut nibbles = [0u8; 8];
        let mut decoded = [0u8; 8];

        let nib_len = encode_to_nibbles(input, &mut nibbles, EncodingMode::Alphanumeric).unwrap();
        let dec_len = decode_from_nibbles(
            &nibbles[..nib_len],
            &mut decoded,
            EncodingMode::Alphanumeric,
            false,
        )
        .unwrap();

        assert_eq!(&decoded[..dec_len], input);
    }

    #[test]
    fn test_decode_uppercase() {
        let nibbles = [0x4, 0xE]; // "ah" in alpha mode
        let mut output = [0u8; 4];

        let len = decode_from_nibbles(&nibbles, &mut output, EncodingMode::Alpha, true).unwrap();
        assert_eq!(&output[..len], b"AH");
    }
}

// packing.rs
// Nibble packing and unpacking operations
//
// ## Project Context
// Implements the 2:1 byte packing that gives Nibble Script its efficiency.
// Two 4-bit nibbles (characters) are packed into each 8-bit byte.
//
// ## Byte Layout
// ```text
// Byte:    [7 6 5 4 | 3 2 1 0]
//           \_____/   \_____/
//            Char1     Char2
//         (high nibble) (low nibble)
// ```
//
// ## Memory Safety
// All operations use stack buffers. No dynamic allocation.

// use crate::errors::{NibbleError, NibbleResult};

/// Packs nibble values into bytes (2 nibbles per byte)
///
/// ## Project Context
/// Core compression function. Takes preprocessed and encoded nibble values
/// and packs them 2:1 into bytes. This is what makes .nibbletxt files
/// half the size of the original encoded text.
///
/// ## Packing Format
/// - High nibble (bits 7-4) = first character
/// - Low nibble (bits 3-0) = second character
/// - Odd-length input: Low nibble of last byte = 0xF (apostrophe padding)
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - input: Array of nibble values (each byte is 0x0-0xF)
/// - output: Buffer for packed bytes
///
/// ## Returns
/// - Ok(written_len): Number of packed bytes written
/// - Err(BufferTooSmall): Output buffer too small
///
/// ## Examples
/// ```
/// // Input: [0x4, 0xE] (chars 'a', 'h')
/// // Output: [0x4E] (byte containing both)
/// //
/// // Input: [0x4, 0xE, 0x7] (3 nibbles, odd length)
/// // Output: [0x4E, 0x7F] (second byte padded with 0xF)
/// ```
///
/// ## Safety
/// - Bounded: Output size = (input_len + 1) / 2
/// - Defensive: Validates input nibbles are 0x0-0xF
/// - No panic: Returns error on invalid input
pub fn pack_nibbles(input: &[u8], output: &mut [u8]) -> NibbleResult<usize> {
    let output_len = (input.len() + 1) / 2;

    if output.len() < output_len {
        return Err(NibbleError::BufferTooSmall);
    }

    let mut out_pos = 0;
    let mut i = 0;

    while i < input.len() {
        let high_nibble = input[i];

        // Defensive: Validate nibble range
        if high_nibble > 0xF {
            return Err(NibbleError::InvalidMode);
        }

        let low_nibble = if i + 1 < input.len() {
            let nib = input[i + 1];
            // Defensive: Validate nibble range
            if nib > 0xF {
                return Err(NibbleError::InvalidMode);
            }
            nib
        } else {
            // Odd length: pad with 0xF (apostrophe)
            0xF
        };

        // Pack: high nibble in bits 7-4, low nibble in bits 3-0
        output[out_pos] = (high_nibble << 4) | low_nibble;
        out_pos += 1;
        i += 2;
    }

    Ok(out_pos)
}

/// Unpacks bytes into nibble values (1 byte becomes 2 nibbles)
///
/// ## Project Context
/// Decompression function for reading .nibbletxt files. Splits each byte
/// into its high and low nibbles for character decoding.
///
/// ## Unpacking Format
/// - Byte bits 7-4 → first nibble (first character)
/// - Byte bits 3-0 → second nibble (second character)
///
/// Memory: Writes to user-provided buffer (no allocation)
///
/// ## Parameters
/// - input: Packed bytes from .nibbletxt file
/// - output: Buffer for unpacked nibbles (2x input length)
///
/// ## Returns
/// - Ok(written_len): Number of nibbles written (always 2 * input.len())
/// - Err(BufferTooSmall): Output buffer too small
///
/// ## Examples
/// ```
/// // Input: [0x4E] (packed byte)
/// // Output: [0x4, 0xE] (two nibbles: 'a', 'h')
/// //
/// // Input: [0x4E, 0x7F] (two packed bytes)
/// // Output: [0x4, 0xE, 0x7, 0xF] (four nibbles: 'a','h','l','\'')
/// ```
///
/// ## Safety
/// - Bounded: Output size = input_len * 2
/// - Defensive: All input bytes produce valid nibbles (mask ensures 0x0-0xF)
/// - No panic: Returns error only on buffer size
pub fn unpack_nibbles(input: &[u8], output: &mut [u8]) -> NibbleResult<usize> {
    let output_len = input.len() * 2;

    if output.len() < output_len {
        return Err(NibbleError::BufferTooSmall);
    }

    let mut out_pos = 0;

    for &byte in input.iter() {
        // Extract high nibble (bits 7-4)
        let high_nibble = (byte >> 4) & 0x0F;

        // Extract low nibble (bits 3-0)
        let low_nibble = byte & 0x0F;

        output[out_pos] = high_nibble;
        output[out_pos + 1] = low_nibble;
        out_pos += 2;
    }

    Ok(out_pos)
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests2 {
    use super::*;

    #[test]
    fn test_pack_even_length() {
        let input = [0x4, 0xE]; // 'a', 'h'
        let mut output = [0u8; 4];

        let len = pack_nibbles(&input, &mut output).unwrap();
        assert_eq!(len, 1);
        assert_eq!(output[0], 0x4E);
    }

    #[test]
    fn test_pack_odd_length() {
        let input = [0x4, 0xE, 0x7]; // 'a', 'h', 'l'
        let mut output = [0u8; 4];

        let len = pack_nibbles(&input, &mut output).unwrap();
        assert_eq!(len, 2);
        assert_eq!(output[0], 0x4E);
        assert_eq!(output[1], 0x7F); // Padded with 0xF
    }

    #[test]
    fn test_pack_single_nibble() {
        let input = [0xA]; // 'n'
        let mut output = [0u8; 4];

        let len = pack_nibbles(&input, &mut output).unwrap();
        assert_eq!(len, 1);
        assert_eq!(output[0], 0xAF); // Padded with 0xF
    }

    #[test]
    fn test_unpack_basic() {
        let input = [0x4E]; // Packed 'ah'
        let mut output = [0u8; 4];

        let len = unpack_nibbles(&input, &mut output).unwrap();
        assert_eq!(len, 2);
        assert_eq!(output[0], 0x4); // 'a'
        assert_eq!(output[1], 0xE); // 'h'
    }

    #[test]
    fn test_unpack_multiple_bytes() {
        let input = [0x4E, 0x7F]; // Packed 'ahl\''
        let mut output = [0u8; 8];

        let len = unpack_nibbles(&input, &mut output).unwrap();
        assert_eq!(len, 4);
        assert_eq!(output[0], 0x4); // 'a'
        assert_eq!(output[1], 0xE); // 'h'
        assert_eq!(output[2], 0x7); // 'l'
        assert_eq!(output[3], 0xF); // '\''
    }

    #[test]
    fn test_pack_unpack_roundtrip() {
        let original = [0x4, 0xE, 0x7, 0xB, 0xC]; // 'ahlrc'
        let mut packed = [0u8; 8];
        let mut unpacked = [0u8; 16];

        let pack_len = pack_nibbles(&original, &mut packed).unwrap();
        let unpack_len = unpack_nibbles(&packed[..pack_len], &mut unpacked).unwrap();

        // Verify unpack length is correct (5 nibbles packed = 3 bytes, unpacked = 6 nibbles)
        assert_eq!(unpack_len, 6);

        // Note: Odd-length packing adds padding, so roundtrip adds 0xF
        assert_eq!(unpacked[0], 0x4); // 'a'
        assert_eq!(unpacked[1], 0xE); // 'h'
        assert_eq!(unpacked[2], 0x7); // 'l'
        assert_eq!(unpacked[3], 0xB); // 'r'
        assert_eq!(unpacked[4], 0xC); // 'c'
        assert_eq!(unpacked[5], 0xF); // padding '\''
    }

    #[test]
    fn test_pack_buffer_too_small() {
        let input = [0x4, 0xE, 0x7, 0xB];
        let mut output = [0u8; 1]; // Too small

        let result = pack_nibbles(&input, &mut output);
        assert_eq!(result, Err(NibbleError::BufferTooSmall));
    }

    #[test]
    fn test_unpack_buffer_too_small() {
        let input = [0x4E, 0x7B];
        let mut output = [0u8; 2]; // Too small (needs 4)

        let result = unpack_nibbles(&input, &mut output);
        assert_eq!(result, Err(NibbleError::BufferTooSmall));
    }

    #[test]
    fn test_pack_invalid_nibble() {
        let input = [0x4, 0xFF]; // 0xFF is invalid (> 0xF)
        let mut output = [0u8; 4];

        let result = pack_nibbles(&input, &mut output);
        assert_eq!(result, Err(NibbleError::InvalidMode));
    }
}

// =============================================================================
// FILE I/O + TERMINAL OUTPUT
// =============================================================================

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

/// Size of bucket brigade buffer for file processing
///
/// ## Project Context
/// 64-byte chunks balance memory efficiency with I/O performance.
/// Small enough for stack allocation, large enough to minimize syscalls.
const FILE_BUCKET_BUFFER_SIZE: usize = 64;

/// Reads .nibbletxt file and displays as nibble-script text to terminal
///
/// ## Project Context
/// Unpacks binary .nibbletxt format and displays human-readable nibble-script.
/// Demonstrates bucket brigade file reading: processes file in 64-byte chunks
/// without ever loading entire file into memory.
///
/// ## Process Flow
/// 1. Open .nibbletxt file (binary mode)
/// 2. Read 64-byte chunks in loop
/// 3. Unpack bytes → nibbles (2x expansion)
/// 4. Decode nibbles → characters
/// 5. Write characters directly to stdout
/// 6. Repeat until EOF
///
/// Memory: Uses only stack buffers (3x 64-byte + 1x 128-byte = 320 bytes stack)
///
/// ## Parameters
/// - `nibbletxt_path`: Path to .nibbletxt binary file
/// - `lowercase`: true for lowercase, false for uppercase output
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok(())`: Successfully displayed file
/// - `Err(NibbleError)`: File not found, not readable, or invalid format
///
/// ## Safety
/// - Bounded: Maximum iterations prevented by file size
/// - Defensive: Validates file exists before opening
/// - No panic: All errors returned via Result
///
/// ## Example
/// ```no_run
/// # use std::path::Path;
/// # use nibble_script::*;
/// let path = Path::new("test.nibbletxt");
/// read_nibble_script_to_terminal(path, true, false)?;
/// # Ok::<(), NibbleError>(())
/// ```
pub fn read_nibble_script_to_terminal(
    nibbletxt_path: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<()> {
    // Defensive: Check file exists
    if !nibbletxt_path.exists() {
        return Err(NibbleError::NoReadFile);
    }

    // Defensive: Check it's a file, not a directory
    if !nibbletxt_path.is_file() {
        return Err(NibbleError::NotFile);
    }

    // Open file in read-only mode
    let mut file = File::open(nibbletxt_path).map_err(|_| NibbleError::NoReadFile)?;

    let mode = if alphanumeric_mode {
        EncodingMode::Alphanumeric
    } else {
        EncodingMode::Alpha
    };

    // Stack buffers for bucket brigade processing
    let mut read_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE]; // Read packed bytes
    let mut nibble_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // Unpacked nibbles (2x)
    let mut char_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // Decoded characters

    let mut stdout = io::stdout();

    // Bucket brigade loop
    loop {
        // Clear read buffer (defensive: prevent data leakage)
        for i in 0..FILE_BUCKET_BUFFER_SIZE {
            read_buffer[i] = 0;
        }

        // Read next chunk from file
        let bytes_read = file
            .read(&mut read_buffer)
            .map_err(|_| NibbleError::NoReadFile)?;

        // EOF detection
        if bytes_read == 0 {
            break;
        }

        // Unpack bytes → nibbles (1 byte becomes 2 nibbles)
        let nibbles_unpacked = unpack_nibbles(&read_buffer[..bytes_read], &mut nibble_buffer)?;

        // Decode nibbles → characters
        let chars_decoded = decode_from_nibbles(
            &nibble_buffer[..nibbles_unpacked],
            &mut char_buffer,
            mode,
            !lowercase, // uppercase flag is inverse of lowercase
        )?;

        // Write characters directly to stdout
        stdout
            .write_all(&char_buffer[..chars_decoded])
            .map_err(|_| NibbleError::NoWriteFile)?;
    }

    // Flush to ensure all output is displayed
    stdout.flush().map_err(|_| NibbleError::NoWriteFile)?;

    Ok(())
}

/// Reads plaintext file, converts to nibble-script, and displays to terminal
///
/// ## Project Context
/// Demonstrates full encoding pipeline: plaintext → preprocessed → encoded → displayed.
/// Uses bucket brigade processing to handle files of any size with fixed memory.
///
/// ## Process Flow
/// 1. Open plaintext file (UTF-8 mode)
/// 2. Read 64-byte chunks in loop
/// 3. Preprocess text (apply compression rules)
/// 4. Encode to nibbles
/// 5. Decode nibbles to characters (for display)
/// 6. Write characters to stdout
/// 7. Repeat until EOF
///
/// Memory: Uses only stack buffers (4x 128-byte = 512 bytes stack)
///
/// ## Parameters
/// - `plaintxt_path`: Path to plaintext .txt file
/// - `lowercase`: true for lowercase, false for uppercase output
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok(())`: Successfully processed and displayed file
/// - `Err(NibbleError)`: File not found, not readable, or processing error
///
/// ## Safety
/// - Bounded: Maximum iterations limited by file size
/// - Defensive: Validates file exists and is readable
/// - No panic: All errors returned via Result
/// - UTF-8 handling: Multi-byte characters replaced with ' per spec
///
/// ## Example
/// ```no_run
/// # use std::path::Path;
/// # use nibble_script::*;
/// let path = Path::new("hello.txt");
/// txt_file_to_nibble_script_to_terminal(path, true, false)?;
/// # Ok::<(), NibbleError>(())
/// ```
pub fn txt_file_to_nibble_script_to_terminal(
    plaintxt_path: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<()> {
    // Defensive: Check file exists
    if !plaintxt_path.exists() {
        return Err(NibbleError::NoReadFile);
    }

    // Defensive: Check it's a file, not a directory
    if !plaintxt_path.is_file() {
        return Err(NibbleError::NotFile);
    }

    // Open file in read-only mode
    let mut file = File::open(plaintxt_path).map_err(|_| NibbleError::NoReadFile)?;

    let mode = if alphanumeric_mode {
        EncodingMode::Alphanumeric
    } else {
        EncodingMode::Alpha
    };

    // Stack buffers for bucket brigade processing
    // Note: Preprocessing may expand text (digits → words), so buffers sized larger
    let mut read_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE];
    let mut preprocess_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // 2x for expansion
    let mut nibble_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2];
    let mut char_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2];

    let mut stdout = io::stdout();

    // Bucket brigade loop
    loop {
        // Clear read buffer (defensive: prevent data leakage)
        for i in 0..FILE_BUCKET_BUFFER_SIZE {
            read_buffer[i] = 0;
        }

        // Read next chunk from file
        let bytes_read = file
            .read(&mut read_buffer)
            .map_err(|_| NibbleError::NoReadFile)?;

        // EOF detection
        if bytes_read == 0 {
            break;
        }

        // Convert bytes to UTF-8 string (handle multi-byte chars)
        // Invalid UTF-8 sequences are replaced per spec (becomes ')
        let text = std::str::from_utf8(&read_buffer[..bytes_read]).unwrap_or("");

        // Skip empty chunks (can happen with invalid UTF-8)
        if text.is_empty() && bytes_read > 0 {
            // Write apostrophe for invalid UTF-8 chunk
            stdout
                .write_all(b"'")
                .map_err(|_| NibbleError::NoWriteFile)?;
            continue;
        }

        // // Preprocess text (apply compression rules)
        // let preprocessed_len = if alphanumeric_mode {
        //     preprocess_alphanum(text, &mut preprocess_buffer)?
        // } else {
        //     preprocess_alpha(text, &mut preprocess_buffer)?
        // };

        // // Skip if preprocessing produced nothing
        // if preprocessed_len == 0 {
        //     continue;
        // }

        // Preprocess text (apply compression rules)
        let preprocessed_len = if alphanumeric_mode {
            preprocess_alphanum(text, &mut preprocess_buffer)?
        } else {
            preprocess_alpha(text, &mut preprocess_buffer)?
        };

        // Debug: Show preprocessing results
        #[cfg(debug_assertions)]
        {
            eprintln!(
                "txt_file_to_nibble_script_to_terminal [DEBUG PREPROCESS] Input chunk ({} bytes): {:?}",
                bytes_read,
                std::str::from_utf8(&read_buffer[..bytes_read]).unwrap_or("INVALID UTF-8")
            );
            eprintln!(
                "txt_file_to_nibble_script_to_terminal [DEBUG PREPROCESS] Preprocessed ({} bytes): {:?}",
                preprocessed_len,
                std::str::from_utf8(&preprocess_buffer[..preprocessed_len])
                    .unwrap_or("INVALID UTF-8")
            );
        }

        // Skip if preprocessing produced nothing
        if preprocessed_len == 0 {
            #[cfg(debug_assertions)]
            eprintln!(
                "txt_file_to_nibble_script_to_terminal [DEBUG PREPROCESS] Skipping chunk - preprocessing produced nothing"
            );
            continue;
        }

        // Encode to nibbles
        let nibbles_encoded = encode_to_nibbles(
            &preprocess_buffer[..preprocessed_len],
            &mut nibble_buffer,
            mode,
        )?;

        // Decode nibbles to characters (for display)
        let chars_decoded = decode_from_nibbles(
            &nibble_buffer[..nibbles_encoded],
            &mut char_buffer,
            mode,
            !lowercase, // uppercase flag is inverse of lowercase
        )?;

        // Write characters directly to stdout
        stdout
            .write_all(&char_buffer[..chars_decoded])
            .map_err(|_| NibbleError::NoWriteFile)?;
    }

    // Flush to ensure all output is displayed
    stdout.flush().map_err(|_| NibbleError::NoWriteFile)?;

    Ok(())
}

// =============================================================================
// FILE I/O TESTS
// =============================================================================

#[cfg(test)]
mod file_io_tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    /// Helper: Creates temporary test file
    fn create_test_file(filename: &str, content: &[u8]) -> std::path::PathBuf {
        let path = std::path::PathBuf::from(filename);
        let mut file = File::create(&path).unwrap();
        file.write_all(content).unwrap();
        path
    }

    /// Helper: Cleanup test file
    fn cleanup_test_file(path: &std::path::PathBuf) {
        let _ = fs::remove_file(path);
    }

    #[test]
    fn test_read_nibble_script_to_terminal_basic() {
        // Create test .nibbletxt file with packed nibbles for "ah" (0x4, 0xE)
        let packed = [0x4E]; // 'a' 'h' in alpha mode
        let path = create_test_file("test_basic.nibbletxt", &packed);

        // This will print to stdout - we just verify it doesn't error
        let result = read_nibble_script_to_terminal(&path, true, false);
        assert!(result.is_ok());

        cleanup_test_file(&path);
    }

    #[test]
    fn test_read_nibble_script_file_not_found() {
        let path = Path::new("nonexistent.nibbletxt");
        let result = read_nibble_script_to_terminal(path, true, false);
        assert_eq!(result, Err(NibbleError::NoReadFile));
    }

    #[test]
    fn test_txt_file_to_nibble_script_basic() {
        // Create test plaintext file
        let content = b"Hello";
        let path = create_test_file("test_hello.txt", content);

        // This will print to stdout - we just verify it doesn't error
        let result = txt_file_to_nibble_script_to_terminal(&path, true, false);
        assert!(result.is_ok());

        cleanup_test_file(&path);
    }

    #[test]
    fn test_txt_file_not_found() {
        let path = Path::new("nonexistent.txt");
        let result = txt_file_to_nibble_script_to_terminal(path, true, false);
        assert_eq!(result, Err(NibbleError::NoReadFile));
    }

    #[test]
    fn test_empty_file_handling() {
        // Create empty file
        let path = create_test_file("test_empty.txt", b"");

        // Should handle gracefully (no output, no error)
        let result = txt_file_to_nibble_script_to_terminal(&path, true, false);
        assert!(result.is_ok());

        cleanup_test_file(&path);
    }
}

// =============================================================================
// FILE WRITING FUNCTIONS
// =============================================================================

/// Converts plaintext file to binary .nibbletxt file
///
/// ## Project Context
/// Core encoding function: reads plaintext, applies full compression pipeline,
/// and writes packed binary .nibbletxt format. Uses bucket brigade processing
/// to handle files of any size with fixed memory.
///
/// ## Process Flow
/// 1. Open plaintext file for reading
/// 2. Create output .nibbletxt file (handle collisions with prefix numbering)
/// 3. Read 64-byte chunks in loop
/// 4. Preprocess text (apply compression rules)
/// 5. Encode to nibbles
/// 6. Pack nibbles to bytes (2:1 compression)
/// 7. Write packed bytes to .nibbletxt file
/// 8. Repeat until EOF
///
/// ## Output File Naming
/// - Input: "hello.txt" → Output: "hello.nibbletxt"
/// - Collision: "hello.nibbletxt" exists → "1_hello.nibbletxt"
/// - Collision: "1_hello.nibbletxt" exists → "2_hello.nibbletxt"
/// - And so on...
///
/// Memory: Uses only stack buffers (4x 128-byte = 512 bytes stack)
///
/// ## Parameters
/// - `plaintxt_path`: Path to input plaintext file
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok(PathBuf)`: Path to created .nibbletxt file
/// - `Err(NibbleError)`: File not found, not readable, or write error
///
/// ## Safety
/// - Bounded: Maximum iterations limited by file size
/// - Defensive: Validates input file, handles output collisions
/// - No panic: All errors returned via Result
pub fn txt_file_to_nibbletxt_file(
    plaintxt_path: &Path,
    alphanumeric_mode: bool,
) -> NibbleResult<std::path::PathBuf> {
    // Defensive: Check input file exists
    if !plaintxt_path.exists() {
        return Err(NibbleError::NoReadFile);
    }

    // Defensive: Check it's a file, not a directory
    if !plaintxt_path.is_file() {
        return Err(NibbleError::NotFile);
    }

    // Open input file
    let mut input_file = File::open(plaintxt_path).map_err(|_| NibbleError::NoReadFile)?;

    // Generate output filename (replace extension with .nibbletxt)
    let output_path = generate_output_path(plaintxt_path, "nibbletxt")?;

    // Create output file
    let mut output_file = File::create(&output_path).map_err(|_| NibbleError::NoWriteFile)?;

    let mode = if alphanumeric_mode {
        EncodingMode::Alphanumeric
    } else {
        EncodingMode::Alpha
    };

    // Stack buffers for bucket brigade processing
    let mut read_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE];
    let mut preprocess_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // 2x for expansion
    let mut nibble_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2];
    let mut packed_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE]; // Packed back to ~original size

    // Bucket brigade loop
    loop {
        // Clear read buffer (defensive: prevent data leakage)
        for i in 0..FILE_BUCKET_BUFFER_SIZE {
            read_buffer[i] = 0;
        }

        // Read next chunk from input file
        let bytes_read = input_file
            .read(&mut read_buffer)
            .map_err(|_| NibbleError::NoReadFile)?;

        // EOF detection
        if bytes_read == 0 {
            break;
        }

        // Convert bytes to UTF-8 string (handle multi-byte chars)
        let text = std::str::from_utf8(&read_buffer[..bytes_read]).unwrap_or("");

        // Skip empty chunks (invalid UTF-8)
        if text.is_empty() && bytes_read > 0 {
            // Write single packed apostrophe (0xFF) for invalid UTF-8 chunk
            let apostrophe_nibble = [0xF];
            let packed_len = pack_nibbles(&apostrophe_nibble, &mut packed_buffer)?;
            output_file
                .write_all(&packed_buffer[..packed_len])
                .map_err(|_| NibbleError::NoWriteFile)?;
            continue;
        }

        // // Preprocess text (apply compression rules)
        // let preprocessed_len = if alphanumeric_mode {
        //     preprocess_alphanum(text, &mut preprocess_buffer)?
        // } else {
        //     preprocess_alpha(text, &mut preprocess_buffer)?
        // };

        // // Skip if preprocessing produced nothing
        // if preprocessed_len == 0 {
        //     continue;
        // }

        // Preprocess text (apply compression rules)
        let preprocessed_len = if alphanumeric_mode {
            preprocess_alphanum(text, &mut preprocess_buffer)?
        } else {
            preprocess_alpha(text, &mut preprocess_buffer)?
        };

        // Debug: Show preprocessing results
        #[cfg(debug_assertions)]
        {
            eprintln!(
                "txt_file_to_nibbletxt_file [DEBUG PREPROCESS FILE] Input chunk ({} bytes): {:?}",
                bytes_read,
                std::str::from_utf8(&read_buffer[..bytes_read]).unwrap_or("INVALID UTF-8")
            );
            eprintln!(
                "txt_file_to_nibbletxt_file [DEBUG PREPROCESS FILE] Preprocessed ({} bytes): {:?}",
                preprocessed_len,
                std::str::from_utf8(&preprocess_buffer[..preprocessed_len])
                    .unwrap_or("INVALID UTF-8")
            );
        }

        // Skip if preprocessing produced nothing
        if preprocessed_len == 0 {
            #[cfg(debug_assertions)]
            eprintln!(
                "txt_file_to_nibbletxt_file [DEBUG PREPROCESS FILE] Skipping chunk - preprocessing produced nothing"
            );
            continue;
        }

        // Encode to nibbles
        let nibbles_encoded = encode_to_nibbles(
            &preprocess_buffer[..preprocessed_len],
            &mut nibble_buffer,
            mode,
        )?;

        // Pack nibbles to bytes (2:1 compression)
        let packed_len = pack_nibbles(&nibble_buffer[..nibbles_encoded], &mut packed_buffer)?;

        // Write packed bytes to output file
        output_file
            .write_all(&packed_buffer[..packed_len])
            .map_err(|_| NibbleError::NoWriteFile)?;
    }

    // Flush to ensure all data written
    output_file.flush().map_err(|_| NibbleError::NoWriteFile)?;

    Ok(output_path)
}

/// Generates output file path with collision handling
///
/// ## Project Context
/// Creates output filename by replacing extension. If file exists, adds
/// numeric prefix (1_, 2_, etc.) until unique name found.
///
/// ## Parameters
/// - `input_path`: Original file path
/// - `new_extension`: Extension for output file (without dot)
///
/// ## Returns
/// - `Ok(PathBuf)`: Unique output path
/// - `Err(InvalidPath)`: Cannot determine filename
///
/// ## Examples
/// - "hello.txt" → "hello.nibbletxt"
/// - "hello.nibbletxt" exists → "1_hello.nibbletxt"
/// - "1_hello.nibbletxt" exists → "2_hello.nibbletxt"
fn generate_output_path(
    input_path: &Path,
    new_extension: &str,
) -> NibbleResult<std::path::PathBuf> {
    let parent = input_path.parent().unwrap_or_else(|| Path::new(""));

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or(NibbleError::InvalidPath)?;

    // Try base name first
    let base_output = parent.join(format!("{}.{}", stem, new_extension));

    if !base_output.exists() {
        return Ok(base_output);
    }

    // Handle collision: add numeric prefix
    for i in 1..10000 {
        let numbered_output = parent.join(format!("{}_{}.{}", i, stem, new_extension));
        if !numbered_output.exists() {
            return Ok(numbered_output);
        }
    }

    // If we somehow hit 10000 collisions, give up
    Err(NibbleError::NoWriteFile)
}

// =============================================================================
// FILE WRITING TESTS
// =============================================================================

#[cfg(test)]
mod file_writing_tests {
    use super::*;

    #[test]
    fn test_txt_to_nibbletxt_basic() {
        // Create test file
        let content = b"Hello";
        let input_path = std::path::PathBuf::from("test_write.txt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(content).unwrap();

        // Convert to .nibbletxt
        let result = txt_file_to_nibbletxt_file(&input_path, false);
        assert!(result.is_ok());

        let output_path = result.unwrap();
        assert!(output_path.exists());

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&output_path);
    }

    #[test]
    fn test_collision_handling() {
        // Create test file
        let content = b"test";
        let input_path = std::path::PathBuf::from("test_collision.txt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(content).unwrap();

        // Create first .nibbletxt
        let first_output = txt_file_to_nibbletxt_file(&input_path, false).unwrap();
        assert_eq!(
            first_output.file_name().unwrap(),
            "test_collision.nibbletxt"
        );

        // Create second (should get prefix)
        let second_output = txt_file_to_nibbletxt_file(&input_path, false).unwrap();
        assert_eq!(
            second_output.file_name().unwrap(),
            "1_test_collision.nibbletxt"
        );

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&first_output);
        let _ = std::fs::remove_file(&second_output);
    }
}

// =============================================================================
// UTF-8 TEXT FILE OUTPUT FUNCTIONS
// =============================================================================

/// Converts binary .nibbletxt file to human-readable UTF-8 nibble-script .txt file
///
/// ## Project Context
/// Unpacks binary .nibbletxt format and writes human-readable nibble-script text.
/// Output is a standard .txt file that can be viewed in any text editor.
/// Uses bucket brigade processing to handle files of any size with fixed memory.
///
/// ## Process Flow
/// 1. Open binary .nibbletxt file for reading
/// 2. Create output .txt file (handle collisions with prefix numbering)
/// 3. Read 64-byte chunks in loop
/// 4. Unpack bytes → nibbles (2x expansion)
/// 5. Decode nibbles → characters
/// 6. Write characters to .txt file
/// 7. Repeat until EOF
///
/// ## Output File Naming
/// - Input: "hello.nibbletxt" → Output: "hello_decoded.txt"
/// - Collision handling: "1_hello_decoded.txt", "2_hello_decoded.txt", etc.
///
/// Memory: Uses only stack buffers (3x 128-byte = 384 bytes stack)
///
/// ## Parameters
/// - `nibbletxt_path`: Path to input binary .nibbletxt file
/// - `lowercase`: true for lowercase output, false for uppercase
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok(PathBuf)`: Path to created .txt file
/// - `Err(NibbleError)`: File not found, not readable, or write error
///
/// ## Safety
/// - Bounded: Maximum iterations limited by file size
/// - Defensive: Validates input file, handles output collisions
/// - No panic: All errors returned via Result
///
/// ## Example
/// ```no_run
/// # use std::path::Path;
/// # use nibble_script::*;
/// let input = Path::new("hello.nibbletxt");
/// let output = nibbletxt_to_nibble_script_utf8txt_file(input, true, false)?;
/// // Creates "hello_decoded.txt" containing lowercase nibble-script
/// # Ok::<(), NibbleError>(())
/// ```
pub fn nibbletxt_to_nibble_script_utf8txt_file(
    nibbletxt_path: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<std::path::PathBuf> {
    // Defensive: Check input file exists
    if !nibbletxt_path.exists() {
        return Err(NibbleError::NoReadFile);
    }

    // Defensive: Check it's a file, not a directory
    if !nibbletxt_path.is_file() {
        return Err(NibbleError::NotFile);
    }

    // Open input file
    let mut input_file = File::open(nibbletxt_path).map_err(|_| NibbleError::NoReadFile)?;

    // Generate output filename (add _decoded suffix, change to .txt)
    let output_path = generate_decoded_output_path(nibbletxt_path)?;

    // Create output file
    let mut output_file = File::create(&output_path).map_err(|_| NibbleError::NoWriteFile)?;

    let mode = if alphanumeric_mode {
        EncodingMode::Alphanumeric
    } else {
        EncodingMode::Alpha
    };

    // Stack buffers for bucket brigade processing
    let mut read_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE]; // Read packed bytes
    let mut nibble_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // Unpacked nibbles (2x)
    let mut char_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // Decoded characters

    // Bucket brigade loop
    loop {
        // Clear read buffer (defensive: prevent data leakage)
        for i in 0..FILE_BUCKET_BUFFER_SIZE {
            read_buffer[i] = 0;
        }

        // Read next chunk from input file
        let bytes_read = input_file
            .read(&mut read_buffer)
            .map_err(|_| NibbleError::NoReadFile)?;

        // EOF detection
        if bytes_read == 0 {
            break;
        }

        // Unpack bytes → nibbles (1 byte becomes 2 nibbles)
        let nibbles_unpacked = unpack_nibbles(&read_buffer[..bytes_read], &mut nibble_buffer)?;

        // Decode nibbles → characters
        let chars_decoded = decode_from_nibbles(
            &nibble_buffer[..nibbles_unpacked],
            &mut char_buffer,
            mode,
            !lowercase, // uppercase flag is inverse of lowercase
        )?;

        // Write characters to output file
        output_file
            .write_all(&char_buffer[..chars_decoded])
            .map_err(|_| NibbleError::NoWriteFile)?;
    }

    // Flush to ensure all data written
    output_file.flush().map_err(|_| NibbleError::NoWriteFile)?;

    Ok(output_path)
}

/// Converts plaintext file to human-readable UTF-8 nibble-script .txt file
///
/// ## Project Context
/// Applies full preprocessing and encoding pipeline, but outputs human-readable
/// nibble-script text instead of binary .nibbletxt format. Useful for debugging
/// or inspecting the encoding process.
/// Uses bucket brigade processing to handle files of any size with fixed memory.
///
/// ## Process Flow
/// 1. Open plaintext file for reading
/// 2. Create output .txt file (handle collisions with prefix numbering)
/// 3. Read 64-byte chunks in loop
/// 4. Preprocess text (apply compression rules)
/// 5. Encode to nibbles
/// 6. Decode nibbles to characters (for human-readable output)
/// 7. Write characters to .txt file
/// 8. Repeat until EOF
///
/// ## Output File Naming
/// - Input: "hello.txt" → Output: "hello_nibblescript.txt"
/// - Collision handling: "1_hello_nibblescript.txt", "2_hello_nibblescript.txt", etc.
///
/// Memory: Uses only stack buffers (4x 128-byte = 512 bytes stack)
///
/// ## Parameters
/// - `plaintxt_path`: Path to input plaintext file
/// - `lowercase`: true for lowercase output, false for uppercase
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok(PathBuf)`: Path to created nibble-script .txt file
/// - `Err(NibbleError)`: File not found, not readable, or write error
///
/// ## Safety
/// - Bounded: Maximum iterations limited by file size
/// - Defensive: Validates input file, handles output collisions
/// - No panic: All errors returned via Result
///
/// ## Example
/// ```no_run
/// # use std::path::Path;
/// # use nibble_script::*;
/// let input = Path::new("hello.txt");
/// let output = txt_file_to_utf8_nibblescript_file(input, true, false)?;
/// // Creates "hello_nibblescript.txt" containing "hallv'vvvrld'"
/// # Ok::<(), NibbleError>(())
/// ```
pub fn txt_file_to_utf8_nibblescript_file(
    plaintxt_path: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<std::path::PathBuf> {
    // Defensive: Check input file exists
    if !plaintxt_path.exists() {
        return Err(NibbleError::NoReadFile);
    }

    // Defensive: Check it's a file, not a directory
    if !plaintxt_path.is_file() {
        return Err(NibbleError::NotFile);
    }

    // Open input file
    let mut input_file = File::open(plaintxt_path).map_err(|_| NibbleError::NoReadFile)?;

    // Generate output filename (add _nibblescript suffix)
    let output_path = generate_nibblescript_output_path(plaintxt_path)?;

    // Create output file
    let mut output_file = File::create(&output_path).map_err(|_| NibbleError::NoWriteFile)?;

    let mode = if alphanumeric_mode {
        EncodingMode::Alphanumeric
    } else {
        EncodingMode::Alpha
    };

    // Stack buffers for bucket brigade processing
    let mut read_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE];
    let mut preprocess_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2]; // 2x for expansion
    let mut nibble_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2];
    let mut char_buffer = [0u8; FILE_BUCKET_BUFFER_SIZE * 2];

    // Bucket brigade loop
    loop {
        // Clear read buffer (defensive: prevent data leakage)
        for i in 0..FILE_BUCKET_BUFFER_SIZE {
            read_buffer[i] = 0;
        }

        // Read next chunk from input file
        let bytes_read = input_file
            .read(&mut read_buffer)
            .map_err(|_| NibbleError::NoReadFile)?;

        // EOF detection
        if bytes_read == 0 {
            break;
        }

        // Convert bytes to UTF-8 string (handle multi-byte chars)
        let text = std::str::from_utf8(&read_buffer[..bytes_read]).unwrap_or("");

        // Skip empty chunks (invalid UTF-8)
        if text.is_empty() && bytes_read > 0 {
            // Write apostrophe for invalid UTF-8 chunk
            output_file
                .write_all(b"'")
                .map_err(|_| NibbleError::NoWriteFile)?;
            continue;
        }

        // Preprocess text (apply compression rules)
        let preprocessed_len = if alphanumeric_mode {
            preprocess_alphanum(text, &mut preprocess_buffer)?
        } else {
            preprocess_alpha(text, &mut preprocess_buffer)?
        };

        // Skip if preprocessing produced nothing
        if preprocessed_len == 0 {
            continue;
        }

        // Encode to nibbles
        let nibbles_encoded = encode_to_nibbles(
            &preprocess_buffer[..preprocessed_len],
            &mut nibble_buffer,
            mode,
        )?;

        // Decode nibbles to characters (for human-readable output)
        let chars_decoded = decode_from_nibbles(
            &nibble_buffer[..nibbles_encoded],
            &mut char_buffer,
            mode,
            !lowercase, // uppercase flag is inverse of lowercase
        )?;

        // Write characters to output file
        output_file
            .write_all(&char_buffer[..chars_decoded])
            .map_err(|_| NibbleError::NoWriteFile)?;
    }

    // Flush to ensure all data written
    output_file.flush().map_err(|_| NibbleError::NoWriteFile)?;

    Ok(output_path)
}

/// Generates output path for decoded nibble-script files
///
/// ## Project Context
/// Creates filename by removing .nibbletxt extension and adding _decoded.txt suffix.
/// Handles collisions with numeric prefixes.
///
/// ## Parameters
/// - `input_path`: Original .nibbletxt file path
///
/// ## Returns
/// - `Ok(PathBuf)`: Unique output path ending in _decoded.txt
/// - `Err(InvalidPath)`: Cannot determine filename
///
/// ## Examples
/// - "hello.nibbletxt" → "hello_decoded.txt"
/// - Collision → "1_hello_decoded.txt"
fn generate_decoded_output_path(input_path: &Path) -> NibbleResult<std::path::PathBuf> {
    let parent = input_path.parent().unwrap_or_else(|| Path::new(""));

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or(NibbleError::InvalidPath)?;

    // Try base name first
    let base_output = parent.join(format!("{}_decoded.txt", stem));

    if !base_output.exists() {
        return Ok(base_output);
    }

    // Handle collision: add numeric prefix
    for i in 1..10000 {
        let numbered_output = parent.join(format!("{}_{}_decoded.txt", i, stem));
        if !numbered_output.exists() {
            return Ok(numbered_output);
        }
    }

    // If we somehow hit 10000 collisions, give up
    Err(NibbleError::NoWriteFile)
}

/// Generates output path for nibble-script text files
///
/// ## Project Context
/// Creates filename by removing .txt extension and adding _nibblescript.txt suffix.
/// Handles collisions with numeric prefixes.
///
/// ## Parameters
/// - `input_path`: Original plaintext file path
///
/// ## Returns
/// - `Ok(PathBuf)`: Unique output path ending in _nibblescript.txt
/// - `Err(InvalidPath)`: Cannot determine filename
///
/// ## Examples
/// - "hello.txt" → "hello_nibblescript.txt"
/// - Collision → "1_hello_nibblescript.txt"
fn generate_nibblescript_output_path(input_path: &Path) -> NibbleResult<std::path::PathBuf> {
    let parent = input_path.parent().unwrap_or_else(|| Path::new(""));

    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or(NibbleError::InvalidPath)?;

    // Try base name first
    let base_output = parent.join(format!("{}_nibblescript.txt", stem));

    if !base_output.exists() {
        return Ok(base_output);
    }

    // Handle collision: add numeric prefix
    for i in 1..10000 {
        let numbered_output = parent.join(format!("{}_{}_nibblescript.txt", i, stem));
        if !numbered_output.exists() {
            return Ok(numbered_output);
        }
    }

    // If we somehow hit 10000 collisions, give up
    Err(NibbleError::NoWriteFile)
}

// =============================================================================
// UTF-8 OUTPUT TESTS
// =============================================================================

#[cfg(test)]
mod utf8_output_tests {
    use super::*;

    #[test]
    fn test_nibbletxt_to_utf8_basic() {
        // Create test .nibbletxt file with packed nibbles for "ah" (0x4, 0xE)
        let packed = [0x4E]; // 'a' 'h' in alpha mode
        let input_path = std::path::PathBuf::from("test_to_utf8.nibbletxt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(&packed).unwrap();

        // Convert to UTF-8 .txt
        let result = nibbletxt_to_nibble_script_utf8txt_file(&input_path, true, false);
        assert!(result.is_ok());

        let output_path = result.unwrap();
        assert!(output_path.exists());

        // Verify content
        let content = std::fs::read_to_string(&output_path).unwrap();
        assert_eq!(content, "ah");

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&output_path);
    }

    #[test]
    fn test_txt_to_nibblescript_utf8_basic() {
        // Create test plaintext file
        let content = b"Hello";
        let input_path = std::path::PathBuf::from("test_to_nibblescript.txt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(content).unwrap();

        // Convert to nibble-script UTF-8 .txt
        let result = txt_file_to_utf8_nibblescript_file(&input_path, true, false);
        assert!(result.is_ok());

        let output_path = result.unwrap();
        assert!(output_path.exists());

        // Verify content (Hello → hallv)
        let output_content = std::fs::read_to_string(&output_path).unwrap();
        assert_eq!(output_content, "hallv");

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&output_path);
    }

    #[test]
    fn test_uppercase_output() {
        // Create test .nibbletxt file
        let packed = [0x4E]; // 'a' 'h' in alpha mode
        let input_path = std::path::PathBuf::from("test_uppercase.nibbletxt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(&packed).unwrap();

        // Convert to UTF-8 with uppercase
        let output_path =
            nibbletxt_to_nibble_script_utf8txt_file(&input_path, false, false).unwrap();

        // Verify uppercase content
        let content = std::fs::read_to_string(&output_path).unwrap();
        assert_eq!(content, "AH");

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&output_path);
    }

    #[test]
    fn test_collision_handling_decoded() {
        // Create test file
        let packed = [0x4E];
        let input_path = std::path::PathBuf::from("test_collision_decode.nibbletxt");
        let mut file = File::create(&input_path).unwrap();
        file.write_all(&packed).unwrap();

        // Create first output
        let first_output =
            nibbletxt_to_nibble_script_utf8txt_file(&input_path, true, false).unwrap();
        assert_eq!(
            first_output.file_name().unwrap(),
            "test_collision_decode_decoded.txt"
        );

        // Create second (should get prefix)
        let second_output =
            nibbletxt_to_nibble_script_utf8txt_file(&input_path, true, false).unwrap();
        assert_eq!(
            second_output.file_name().unwrap(),
            "1_test_collision_decode_decoded.txt"
        );

        // Cleanup
        let _ = std::fs::remove_file(&input_path);
        let _ = std::fs::remove_file(&first_output);
        let _ = std::fs::remove_file(&second_output);
    }
}

// =============================================================================
// ERROR LOGGING
// =============================================================================
/// Appends terse error to nibble_error_log.txt in current working directory
///
/// ## Project Context
/// Production error logging for recoverable errors during batch processing.
/// One bad file shouldn't stop entire directory operation - log it and continue.
/// This function is disabled during test runs to avoid test interference.
///
/// ## Log Format
/// Each line contains ONLY the terse error enum string.
/// Example: "err no read file"
/// NO filenames, NO paths, NO data - security requirement.
///
/// Memory: Zero heap - writes static strings directly
///
/// ## Parameters
/// - `error`: NibbleError enum variant
///
/// ## Returns
/// - `Ok(())`: Successfully appended to log
/// - `Err(io::Error)`: Could not write to log (non-critical)
///
/// ## Safety
/// - Non-critical: Logging failure doesn't stop operations
/// - Defensive: Creates log file if doesn't exist
/// - Production only: Disabled in test builds
/// - Zero heap: No format!, no String allocation
#[cfg(not(test))]
fn append_to_error_log(error: NibbleError) -> io::Result<()> {
    use std::env;
    use std::fs::OpenOptions;
    let current_dir = env::current_dir()?;
    let log_path = current_dir.join("nibble_error_log.txt");

    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;

    // Get terse error string (NO filenames, NO data, NO paths)
    let error_str = match error {
        NibbleError::NoReadFile => "err no read file",
        NibbleError::NoWriteFile => "err no write file",
        NibbleError::NotFile => "err not file",
        NibbleError::NotDir => "err not dir",
        NibbleError::InvalidPath => "err invalid path",
        NibbleError::BufferTooSmall => "err buffer too small",
        NibbleError::InvalidMode => "err invalid mode",
        NibbleError::OtherErr(msg) => msg,
    };

    // Write terse error only
    log_file.write_all(error_str.as_bytes())?;
    log_file.write_all(b"\n")?;
    log_file.flush()?;

    Ok(())
}

/// No-op error logging for test builds
///
/// ## Project Context
/// Tests should not create log files in CWD. This no-op version
/// prevents test pollution while maintaining same function signature.
#[cfg(test)]
fn append_to_error_log(_error: NibbleError) -> io::Result<()> {
    // No-op in tests
    Ok(())
}
// =============================================================================
// DIRECTORY BATCH OPERATIONS
// =============================================================================

/// Batch converts all .txt files in directory to .nibbletxt binary files
///
/// ## Project Context
/// Processes multiple plaintext files in one operation. Uses bucket brigade
/// processing for each file. Recoverable errors (one bad file) are logged
/// and processing continues. Unrecoverable errors (bad directory path) return immediately.
///
/// ## Process Flow
/// 1. Validate directory path
/// 2. List all .txt files in directory (non-recursive)
/// 3. For each .txt file:
///    - Convert to .nibbletxt using txt_file_to_nibbletxt_file()
///    - On success: increment success counter
///    - On error: log to nibble_error_log.txt, continue with next file
/// 4. Return summary
///
/// ## Error Handling
/// - **Recoverable** (logged, continue): Individual file read/write failures
/// - **Unrecoverable** (return error): Invalid directory, not a directory, no read access
///
/// Memory: Stack only (no batch loading - processes files one at a time)
///
/// ## Parameters
/// - `dir_input_path`: Path to directory containing .txt files
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok((success_count, total_count))`: Number of files successfully processed / total attempted
/// - `Err(NibbleError)`: Directory validation failed (unrecoverable)
///
/// ## Safety
/// - Bounded: Limited by number of files in directory
/// - Defensive: Validates directory before processing
/// - Isolated: Each file processed independently
/// - No panic: All errors handled gracefully
///
/// ## Example
/// ```no_run
/// # use std::path::Path;
/// # use nibble_script::*;
/// let dir = Path::new("./documents");
/// let (success, total) = txt_files_dir_to_nibbletxt_files_dir(dir, false)?;
/// println!("Processed {} of {} files", success, total);
/// # Ok::<(), NibbleError>(())
/// ```
pub fn txt_files_dir_to_nibbletxt_files_dir(
    dir_input_path: &Path,
    alphanumeric_mode: bool,
) -> NibbleResult<(usize, usize)> {
    // Defensive: Validate directory path
    if !dir_input_path.exists() {
        return Err(NibbleError::InvalidPath);
    }

    if !dir_input_path.is_dir() {
        return Err(NibbleError::NotDir);
    }

    // List directory entries
    let entries = std::fs::read_dir(dir_input_path).map_err(|_| NibbleError::NotDir)?;

    let mut total_count = 0;
    let mut success_count = 0;

    // Process each entry
    for entry_result in entries {
        // Handle entry read error
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => {
                let _ = append_to_error_log(NibbleError::OtherErr("dir entry err"));
                continue;
            }
        };

        let path = entry.path();

        // Skip non-files (directories, symlinks, etc.)
        if !path.is_file() {
            continue;
        }

        // Check if it's a .txt file
        let is_txt = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("txt"))
            .unwrap_or(false);

        if !is_txt {
            continue;
        }

        total_count += 1;

        // Process file
        match txt_file_to_nibbletxt_file(&path, alphanumeric_mode) {
            Ok(_) => {
                success_count += 1;
            }
            Err(e) => {
                // Debug build only: Show which file failed
                #[cfg(debug_assertions)]
                {
                    let error_str = match e {
                        NibbleError::NoReadFile => "err no read file",
                        NibbleError::NoWriteFile => "err no write file",
                        NibbleError::NotFile => "err not file",
                        NibbleError::NotDir => "err not dir",
                        NibbleError::InvalidPath => "err invalid path",
                        NibbleError::BufferTooSmall => "err buffer too small",
                        NibbleError::InvalidMode => "err invalid mode",
                        NibbleError::OtherErr(msg) => msg,
                    };
                    eprintln!("[DEBUG] File failed: {} - {}", path.display(), error_str);
                }

                // Production: Log terse error only (no file info)
                let _ = append_to_error_log(e);
            }
        }

        // // Process file
        // match txt_file_to_nibbletxt_file(&path, alphanumeric_mode) {
        //     Ok(_) => {
        //         success_count += 1;
        //     }
        //     Err(e) => {
        //         #[cfg(not(debug_assertions))]
        //         log_debug_file_error(&path, e);

        //         let _ = append_to_error_log(e);
        //     }
        // }
    }

    Ok((success_count, total_count))
}

/// Batch converts all .txt files in directory to nibble-script UTF-8 .txt files
///
/// ## Project Context
/// Processes multiple plaintext files, outputting human-readable nibble-script.
/// Useful for debugging or inspection. Recoverable errors are logged and
/// processing continues.
///
/// ## Process Flow
/// 1. Validate directory path
/// 2. List all .txt files in directory (non-recursive)
/// 3. For each .txt file:
///    - Convert to nibble-script .txt using txt_file_to_utf8_nibblescript_file()
///    - On success: increment success counter
///    - On error: log to nibble_error_log.txt, continue with next file
/// 4. Return summary
///
/// Memory: Stack only (processes files one at a time)
///
/// ## Parameters
/// - `dir_input_path`: Path to directory containing .txt files
/// - `lowercase`: true for lowercase output, false for uppercase
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok((success_count, total_count))`: Number of files successfully processed / total attempted
/// - `Err(NibbleError)`: Directory validation failed (unrecoverable)
///
/// ## Safety
/// - Bounded: Limited by number of files in directory
/// - Defensive: Validates directory before processing
/// - Isolated: Each file processed independently
/// - No panic: All errors handled gracefully
pub fn txt_files_dir_to_utf8_nibblescript_files_dir(
    dir_input_path: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<(usize, usize)> {
    // Defensive: Validate directory path
    if !dir_input_path.exists() {
        return Err(NibbleError::InvalidPath);
    }

    if !dir_input_path.is_dir() {
        return Err(NibbleError::NotDir);
    }

    // List directory entries
    let entries = std::fs::read_dir(dir_input_path).map_err(|_| NibbleError::NotDir)?;

    let mut total_count = 0;
    let mut success_count = 0;

    // Process each entry
    for entry_result in entries {
        // Handle entry read error
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => {
                let _ = append_to_error_log(NibbleError::OtherErr("dir entry err"));
                continue;
            }
        };

        let path = entry.path();

        // Skip non-files
        if !path.is_file() {
            continue;
        }

        // Check if it's a .txt file
        let is_txt = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("txt"))
            .unwrap_or(false);

        if !is_txt {
            continue;
        }

        total_count += 1;

        // Process file
        match txt_file_to_utf8_nibblescript_file(&path, lowercase, alphanumeric_mode) {
            Ok(_) => {
                success_count += 1;
            }
            Err(e) => {
                // Debug build only: Show which file failed
                #[cfg(debug_assertions)]
                {
                    let error_str = match e {
                        NibbleError::NoReadFile => "err no read file",
                        NibbleError::NoWriteFile => "err no write file",
                        NibbleError::NotFile => "err not file",
                        NibbleError::NotDir => "err not dir",
                        NibbleError::InvalidPath => "err invalid path",
                        NibbleError::BufferTooSmall => "err buffer too small",
                        NibbleError::InvalidMode => "err invalid mode",
                        NibbleError::OtherErr(msg) => msg,
                    };
                    eprintln!("[DEBUG] File failed: {} - {}", path.display(), error_str);
                }

                // Production: Log terse error only (no file info)
                let _ = append_to_error_log(e);
            }
        }
    }

    Ok((success_count, total_count))
}

/// Batch converts all .nibbletxt files in directory to decoded UTF-8 .txt files
///
/// ## Project Context
/// Processes multiple binary .nibbletxt files, outputting human-readable decoded text.
/// Useful for batch decoding operations. Recoverable errors are logged and
/// processing continues.
///
/// ## Process Flow
/// 1. Validate directory path
/// 2. List all .nibbletxt files in directory (non-recursive)
/// 3. For each .nibbletxt file:
///    - Convert to decoded .txt using nibbletxt_to_nibble_script_utf8txt_file()
///    - On success: increment success counter
///    - On error: log to nibble_error_log.txt, continue with next file
/// 4. Return summary
///
/// Memory: Stack only (processes files one at a time)
///
/// ## Parameters
/// - `nibbletxt_path_dir`: Path to directory containing .nibbletxt files
/// - `lowercase`: true for lowercase output, false for uppercase
/// - `alphanumeric_mode`: true for alphanumeric encoding, false for alpha
///
/// ## Returns
/// - `Ok((success_count, total_count))`: Number of files successfully processed / total attempted
/// - `Err(NibbleError)`: Directory validation failed (unrecoverable)
///
/// ## Safety
/// - Bounded: Limited by number of files in directory
/// - Defensive: Validates directory before processing
/// - Isolated: Each file processed independently
/// - No panic: All errors handled gracefully
pub fn nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir(
    nibbletxt_path_dir: &Path,
    lowercase: bool,
    alphanumeric_mode: bool,
) -> NibbleResult<(usize, usize)> {
    // Defensive: Validate directory path
    if !nibbletxt_path_dir.exists() {
        return Err(NibbleError::InvalidPath);
    }

    if !nibbletxt_path_dir.is_dir() {
        return Err(NibbleError::NotDir);
    }

    // List directory entries
    let entries = std::fs::read_dir(nibbletxt_path_dir).map_err(|_| NibbleError::NotDir)?;

    let mut total_count = 0;
    let mut success_count = 0;

    // Process each entry
    for entry_result in entries {
        // Handle entry read error
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => {
                let _ = append_to_error_log(NibbleError::OtherErr("dir entry err"));
                continue;
            }
        };

        let path = entry.path();

        // Skip non-files
        if !path.is_file() {
            continue;
        }

        // Check if it's a .nibbletxt file
        let is_nibbletxt = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("nibbletxt"))
            .unwrap_or(false);

        if !is_nibbletxt {
            continue;
        }

        total_count += 1;

        // Process file
        match nibbletxt_to_nibble_script_utf8txt_file(&path, lowercase, alphanumeric_mode) {
            Ok(_) => {
                success_count += 1;
            }
            Err(e) => {
                // Debug build only: Show which file failed
                #[cfg(debug_assertions)]
                {
                    let error_str = match e {
                        NibbleError::NoReadFile => "err no read file",
                        NibbleError::NoWriteFile => "err no write file",
                        NibbleError::NotFile => "err not file",
                        NibbleError::NotDir => "err not dir",
                        NibbleError::InvalidPath => "err invalid path",
                        NibbleError::BufferTooSmall => "err buffer too small",
                        NibbleError::InvalidMode => "err invalid mode",
                        NibbleError::OtherErr(msg) => msg,
                    };
                    eprintln!("[DEBUG] File failed: {} - {}", path.display(), error_str);
                }

                // Production: Log terse error only (no file info)
                let _ = append_to_error_log(e);
            }
        }
    }

    Ok((success_count, total_count))
}

// =============================================================================
// DIRECTORY OPERATIONS TESTS
// =============================================================================

#[cfg(test)]
mod directory_tests {
    use super::*;
    use std::fs;

    /// Helper: Creates test directory with .txt files
    fn create_test_dir_with_files(dir_name: &str, file_count: usize) -> std::path::PathBuf {
        let dir_path = std::path::PathBuf::from(dir_name);
        let _ = fs::create_dir(&dir_path);

        for i in 0..file_count {
            let file_path = dir_path.join(format!("test{}.txt", i));
            let mut file = File::create(&file_path).unwrap();
            file.write_all(b"Hello").unwrap();
        }

        dir_path
    }

    /// Helper: Cleanup test directory
    fn cleanup_test_dir(dir_path: &std::path::PathBuf) {
        let _ = fs::remove_dir_all(dir_path);
    }

    #[test]
    fn test_txt_dir_to_nibbletxt_dir_basic() {
        let dir = create_test_dir_with_files("test_batch_dir", 3);

        let result = txt_files_dir_to_nibbletxt_files_dir(&dir, false);
        assert!(result.is_ok());

        let (success, total) = result.unwrap();
        assert_eq!(total, 3);
        assert_eq!(success, 3);

        // Verify .nibbletxt files created
        assert!(dir.join("test0.nibbletxt").exists());
        assert!(dir.join("test1.nibbletxt").exists());
        assert!(dir.join("test2.nibbletxt").exists());

        cleanup_test_dir(&dir);
    }

    #[test]
    fn test_txt_dir_to_utf8_nibblescript_dir_basic() {
        let dir = create_test_dir_with_files("test_batch_utf8_dir", 2);

        let result = txt_files_dir_to_utf8_nibblescript_files_dir(&dir, true, false);
        assert!(result.is_ok());

        let (success, total) = result.unwrap();
        assert_eq!(total, 2);
        assert_eq!(success, 2);

        // Verify nibblescript files created
        assert!(dir.join("test0_nibblescript.txt").exists());
        assert!(dir.join("test1_nibblescript.txt").exists());

        cleanup_test_dir(&dir);
    }

    #[test]
    fn test_nibbletxt_dir_to_decoded_dir_basic() {
        // Create directory with .nibbletxt files
        let dir = std::path::PathBuf::from("test_decode_dir");
        let _ = fs::create_dir(&dir);

        // Create test .nibbletxt files
        let packed = [0x4E]; // 'ah' in alpha mode
        for i in 0..2 {
            let file_path = dir.join(format!("test{}.nibbletxt", i));
            let mut file = File::create(&file_path).unwrap();
            file.write_all(&packed).unwrap();
        }

        let result = nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir(&dir, true, false);
        assert!(result.is_ok());

        let (success, total) = result.unwrap();
        assert_eq!(total, 2);
        assert_eq!(success, 2);

        // Verify decoded files created
        assert!(dir.join("test0_decoded.txt").exists());
        assert!(dir.join("test1_decoded.txt").exists());

        cleanup_test_dir(&dir);
    }

    #[test]
    fn test_invalid_directory_path() {
        let invalid_path = Path::new("nonexistent_directory");

        let result = txt_files_dir_to_nibbletxt_files_dir(invalid_path, false);
        assert_eq!(result, Err(NibbleError::InvalidPath));
    }

    #[test]
    fn test_not_a_directory() {
        // Create a file (not a directory)
        let file_path = std::path::PathBuf::from("test_not_dir.txt");
        let mut file = File::create(&file_path).unwrap();
        file.write_all(b"test").unwrap();

        let result = txt_files_dir_to_nibbletxt_files_dir(&file_path, false);
        assert_eq!(result, Err(NibbleError::NotDir));

        let _ = fs::remove_file(&file_path);
    }

    #[test]
    fn test_empty_directory() {
        let dir = std::path::PathBuf::from("test_empty_dir");
        let _ = fs::create_dir(&dir);

        let result = txt_files_dir_to_nibbletxt_files_dir(&dir, false);
        assert!(result.is_ok());

        let (success, total) = result.unwrap();
        assert_eq!(total, 0);
        assert_eq!(success, 0);

        cleanup_test_dir(&dir);
    }
}

/*
// Sample main

mod nibble_script_module;

use nibble_script_module::{
    NibbleError, NibbleResult, nibbletxt_to_nibble_script_utf8txt_file,
    nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir, read_nibble_script_to_terminal,
    txt_file_to_nibble_script_to_terminal, txt_file_to_nibbletxt_file,
    txt_file_to_utf8_nibblescript_file, txt_files_dir_to_nibbletxt_files_dir,
    txt_files_dir_to_utf8_nibblescript_files_dir,
};

use std::env;
use std::fs::File;
use std::io::Write;
// =============================================================================
// DEMO MAIN
// =============================================================================

// fn main() -> NibbleResult<()> {
//     println!("\n{}", "=".repeat(70));
//     println!("NIBBLE SCRIPT DEMONSTRATION");
//     println!("{}\n", "=".repeat(70));

//     // Get current directory
//     let current_dir = env::current_dir().map_err(|_| NibbleError::InvalidPath)?;

//     // Step 1: Create hello.txt with sample content
//     println!("Step 1: Creating hello.txt with sample content...");
//     let hello_path = current_dir.join("hello.txt");
//     let mut hello_file = File::create(&hello_path).map_err(|_| NibbleError::NoWriteFile)?;
//     hello_file
//         .write_all(b"Hello World!")
//         .map_err(|_| NibbleError::NoWriteFile)?;
//     hello_file.flush().map_err(|_| NibbleError::NoWriteFile)?;
//     println!("  Created: {}", hello_path.display());
//     println!("  Content: \"Hello World!\"\n");

//     // Step 2: Convert to .nibbletxt (alpha mode)
//     println!("Step 2: Converting to binary .nibbletxt (alpha mode)...");
//     let nibbletxt_path = txt_file_to_nibbletxt_file(&hello_path, false)?;
//     println!("  Created: {}\n", nibbletxt_path.display());

//     // Step 3: Display original processed to terminal (alpha mode, lowercase)
//     println!("{}", "=".repeat(70));
//     println!("ALPHA MODE - LOWERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, true, false)?;
//     println!("\n");

//     // Step 4: Display from binary .nibbletxt (alpha mode, lowercase)
//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_path, true, false)?;
//     println!("\n");

//     // Step 5: Display alpha mode uppercase
//     println!("{}", "=".repeat(70));
//     println!("ALPHA MODE - UPPERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, false, false)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_path, false, false)?;
//     println!("\n");

//     // Step 6: Create alphanumeric version
//     println!("{}", "=".repeat(70));
//     println!("ALPHANUMERIC MODE - LOWERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Creating alphanumeric .nibbletxt...");
//     let nibbletxt_alphanum_path = txt_file_to_nibbletxt_file(&hello_path, true)?;
//     println!("  Created: {}\n", nibbletxt_alphanum_path.display());

//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, true, true)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_alphanum_path, true, true)?;
//     println!("\n");

//     // Step 7: Display alphanumeric mode uppercase
//     println!("{}", "=".repeat(70));
//     println!("ALPHANUMERIC MODE - UPPERCASE");
//     println!("{}", "=".repeat(70));
//     println!("Original text processed to nibble-script:");
//     print!("  ");
//     txt_file_to_nibble_script_to_terminal(&hello_path, false, true)?;
//     println!("\n");

//     println!("Binary .nibbletxt file decoded:");
//     print!("  ");
//     read_nibble_script_to_terminal(&nibbletxt_alphanum_path, false, true)?;
//     println!("\n");

//     // Step 8: Show file sizes
//     println!("{}", "=".repeat(70));
//     println!("FILE SIZE COMPARISON");
//     println!("{}", "=".repeat(70));

//     let original_size = std::fs::metadata(&hello_path).map(|m| m.len()).unwrap_or(0);
//     let alpha_size = std::fs::metadata(&nibbletxt_path)
//         .map(|m| m.len())
//         .unwrap_or(0);
//     let alphanum_size = std::fs::metadata(&nibbletxt_alphanum_path)
//         .map(|m| m.len())
//         .unwrap_or(0);

//     println!("Original hello.txt:           {} bytes", original_size);
//     println!("Alpha mode .nibbletxt:        {} bytes", alpha_size);
//     println!("Alphanumeric mode .nibbletxt: {} bytes", alphanum_size);
//     println!();

//     println!("{}", "=".repeat(70));
//     println!("DEMONSTRATION COMPLETE");
//     println!("{}", "=".repeat(70));
//     println!("Files created in current directory:");
//     println!("  - hello.txt");
//     println!("  - hello.nibbletxt (alpha mode)");
//     println!("  - 1_hello.nibbletxt (alphanumeric mode)");
//     println!();

//     Ok(())
// }

// =============================================================================
// DEMO MAIN - COMPREHENSIVE DEMONSTRATION
// =============================================================================

fn main() -> NibbleResult<()> {
    println!("\n{}", "=".repeat(70));
    println!("NIBBLE SCRIPT COMPREHENSIVE DEMONSTRATION");
    println!("{}\n", "=".repeat(70));

    // Get current directory
    let current_dir = env::current_dir().map_err(|_| NibbleError::InvalidPath)?;

    // ==========================================================================
    // PART 1: SINGLE FILE OPERATIONS
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 1: SINGLE FILE OPERATIONS");
    println!("{}\n", "=".repeat(70));

    // Step 1: Create hello.txt with sample content
    println!("Step 1: Creating hello.txt with sample content...");
    let hello_path = current_dir.join("hello.txt");
    let mut hello_file = File::create(&hello_path).map_err(|_| NibbleError::NoWriteFile)?;
    hello_file
        .write_all(b"Hello World!")
        .map_err(|_| NibbleError::NoWriteFile)?;
    hello_file.flush().map_err(|_| NibbleError::NoWriteFile)?;
    println!("  Created: {}", hello_path.display());
    println!("  Content: \"Hello World!\"\n");

    // Step 2: Convert to .nibbletxt (alpha mode)
    println!("Step 2: Converting to binary .nibbletxt (alpha mode)...");
    let nibbletxt_path = txt_file_to_nibbletxt_file(&hello_path, false)?;
    println!("  Created: {}\n", nibbletxt_path.display());

    // Step 3: Display original processed to terminal (alpha mode, lowercase)
    println!("{}", "-".repeat(70));
    println!("ALPHA MODE - LOWERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, true, false)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_path, true, false)?;
    println!("\n");

    // Step 4: Display alpha mode uppercase
    println!("{}", "-".repeat(70));
    println!("ALPHA MODE - UPPERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, false, false)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_path, false, false)?;
    println!("\n");

    // Step 5: Create alphanumeric version
    println!("{}", "-".repeat(70));
    println!("ALPHANUMERIC MODE - LOWERCASE");
    println!("{}", "-".repeat(70));
    println!("Creating alphanumeric .nibbletxt...");
    let nibbletxt_alphanum_path = txt_file_to_nibbletxt_file(&hello_path, true)?;
    println!("  Created: {}\n", nibbletxt_alphanum_path.display());

    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, true, true)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_alphanum_path, true, true)?;
    println!("\n");

    // Step 6: Display alphanumeric mode uppercase
    println!("{}", "-".repeat(70));
    println!("ALPHANUMERIC MODE - UPPERCASE");
    println!("{}", "-".repeat(70));
    println!("Original text processed to nibble-script:");
    print!("  ");
    txt_file_to_nibble_script_to_terminal(&hello_path, false, true)?;
    println!("\n");

    println!("Binary .nibbletxt file decoded:");
    print!("  ");
    read_nibble_script_to_terminal(&nibbletxt_alphanum_path, false, true)?;
    println!("\n");

    // ==========================================================================
    // PART 2: UTF-8 TEXT FILE OUTPUT
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 2: UTF-8 TEXT FILE OUTPUT (HUMAN-READABLE)");
    println!("{}\n", "=".repeat(70));

    // Step 7: Create human-readable nibble-script file from plaintext
    println!("Step 7: Creating nibble-script .txt file from plaintext...");
    let nibblescript_txt_path = txt_file_to_utf8_nibblescript_file(&hello_path, true, false)?;
    println!("  Created: {}", nibblescript_txt_path.display());

    let content =
        std::fs::read_to_string(&nibblescript_txt_path).map_err(|_| NibbleError::NoReadFile)?;
    println!("  Content: {:?}\n", content);

    // Step 8: Create decoded .txt file from binary .nibbletxt
    println!("Step 8: Creating decoded .txt file from binary .nibbletxt...");
    let decoded_txt_path = nibbletxt_to_nibble_script_utf8txt_file(&nibbletxt_path, false, false)?;
    println!("  Created: {}", decoded_txt_path.display());

    let content =
        std::fs::read_to_string(&decoded_txt_path).map_err(|_| NibbleError::NoReadFile)?;
    println!("  Content: {:?}\n", content);

    // ==========================================================================
    // PART 3: DIRECTORY BATCH OPERATIONS
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 3: DIRECTORY BATCH OPERATIONS");
    println!("{}\n", "=".repeat(70));

    // Step 9: Create test directory with multiple files
    println!("Step 9: Creating test directory with sample files...");
    let test_dir = current_dir.join("demo_batch_test");
    std::fs::create_dir_all(&test_dir).map_err(|_| NibbleError::NoWriteFile)?;

    // Create 3 test files
    for i in 1..=3 {
        let file_path = test_dir.join(format!("sample{}.txt", i));
        let mut file = File::create(&file_path).map_err(|_| NibbleError::NoWriteFile)?;
        let content = format!("Sample text number {}!", i);
        file.write_all(content.as_bytes())
            .map_err(|_| NibbleError::NoWriteFile)?;
    }
    println!("  Created directory: {}", test_dir.display());
    println!("  Created 3 sample .txt files\n");

    // Step 10a: Batch convert to .nibbletxt
    println!("Step 10a: Batch converting .txt files to .nibbletxt...Alphabetics");
    let (success, total) = txt_files_dir_to_nibbletxt_files_dir(&test_dir, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created .nibbletxt files in {}\n", test_dir.display());

    // Step 10b: Batch convert to .nibbletxt
    println!("Step 10b: Batch converting .txt files to .nibbletxt...Numbers");
    let (success, total) = txt_files_dir_to_nibbletxt_files_dir(&test_dir, true)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created .nibbletxt files in {}\n", test_dir.display());

    // Step 11: Batch convert to nibble-script .txt
    println!("Step 11: Batch converting .txt files to nibble-script .txt...");
    let (success, total) = txt_files_dir_to_utf8_nibblescript_files_dir(&test_dir, true, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!(
        "  Created _nibblescript.txt files in {}\n",
        test_dir.display()
    );

    // Step 12: Batch decode .nibbletxt to .txt
    println!("Step 12: Batch decoding .nibbletxt files to .txt...");
    let (success, total) =
        nibbletxts_dir_to_utf8txt_nibble_script_file_txtfiles_dir(&test_dir, false, false)?;
    println!("  Processed {} of {} files successfully", success, total);
    println!("  Created _decoded.txt files in {}\n", test_dir.display());

    // ==========================================================================
    // PART 4: FILE SIZE COMPARISON
    // ==========================================================================

    println!("\n{}", "=".repeat(70));
    println!("PART 4: FILE SIZE COMPARISON");
    println!("{}\n", "=".repeat(70));

    let original_size = std::fs::metadata(&hello_path).map(|m| m.len()).unwrap_or(0);
    let alpha_size = std::fs::metadata(&nibbletxt_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let alphanum_size = std::fs::metadata(&nibbletxt_alphanum_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let nibblescript_size = std::fs::metadata(&nibblescript_txt_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let decoded_size = std::fs::metadata(&decoded_txt_path)
        .map(|m| m.len())
        .unwrap_or(0);

    println!("Original hello.txt:                {} bytes", original_size);
    println!("Alpha mode .nibbletxt (binary):    {} bytes", alpha_size);
    println!("Alphanumeric .nibbletxt (binary):  {} bytes", alphanum_size);
    println!(
        "Nibble-script .txt (readable):     {} bytes",
        nibblescript_size
    );
    println!("Decoded .txt (readable):           {} bytes", decoded_size);
    println!();

    // ==========================================================================
    // SUMMARY
    // ==========================================================================

    println!("{}", "=".repeat(70));
    println!("DEMONSTRATION COMPLETE");
    println!("{}", "=".repeat(70));
    println!("Files created in current directory:");
    println!("  - hello.txt (original)");
    println!("  - hello.nibbletxt (alpha mode binary)");
    println!("  - 1_hello.nibbletxt (alphanumeric mode binary)");
    println!("  - hello_nibblescript.txt (human-readable)");
    println!("  - hello_decoded.txt (decoded from binary)");
    println!();
    println!("Directory created with batch operations:");
    println!("  - demo_batch_test/");
    println!("    - sample1.txt, sample2.txt, sample3.txt (originals)");
    println!("    - sample1.nibbletxt, sample2.nibbletxt, sample3.nibbletxt (binaries)");
    println!("    - sample1_nibblescript.txt, etc. (human-readable)");
    println!("    - sample1_decoded.txt, etc. (decoded)");
    println!();

    Ok(())
}

*/
