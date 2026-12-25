//! 10^80 — a bijection between 80 decimal digits and 40 syllables.
//!
//! The v1 mapping is a permanent artistic convention. Its alphabet, digit
//! order, constants, and number of Feistel rounds are part of the work.

use std::{error::Error, fmt};

const SYLLABLES: usize = 40;
const HALF: usize = SYLLABLES / 2;
const ROUNDS: u8 = 8;
const ONSETS: [&str; 20] = [
    "b", "d", "f", "g", "k", "l", "m", "n", "p", "r",
    "s", "t", "v", "z", "sh", "ch", "zh", "th", "br", "tr",
];
const VOWELS: [&str; 5] = ["a", "e", "i", "o", "u"];

type Block = [u8; HALF];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    InvalidIndex,
    IndexOutOfRange,
    InvalidNameLength,
    InvalidSyllable(String),
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidIndex => write!(f, "index must be an unsigned decimal integer"),
            Self::IndexOutOfRange => write!(f, "index must be smaller than 10^80"),
            Self::InvalidNameLength => write!(f, "a canonical name has exactly 40 hyphen-separated syllables"),
            Self::InvalidSyllable(s) => write!(f, "invalid syllable: {s}"),
        }
    }
}

impl Error for NameError {}

/// Encode any integer in [0, 10^80) to one canonical, pronounceable name.
/// Leading decimal zeroes do not change the integer or its name.
pub fn name_atom(index: &str) -> Result<String, NameError> {
    let digits = parse_index(index)?;
    let permuted = permute(digits, false);
    let name = permuted
        .iter()
        .map(|&d| format!("{}{}", ONSETS[d as usize / 5], VOWELS[d as usize % 5]))
        .collect::<Vec<_>>()
        .join("-");
    Ok(name)
}

/// Recover the original decimal index from its canonical name.
pub fn atom_index(name: &str) -> Result<String, NameError> {
    let tokens: Vec<&str> = name.split('-').collect();
    if tokens.len() != SYLLABLES {
        return Err(NameError::InvalidNameLength);
    }
    let mut digits = [0; SYLLABLES];
    for (pos, token) in tokens.into_iter().enumerate() {
        let digit = ONSETS.iter().enumerate().find_map(|(i, onset)| {
            token.strip_prefix(*onset).and_then(|vowel| {
                VOWELS.iter().position(|v| *v == vowel).map(|j| (5 * i + j) as u8)
            })
        });
        digits[pos] = digit.ok_or_else(|| NameError::InvalidSyllable(token.to_owned()))?;
    }
    let original = permute(digits, true);
    let decimal = original.iter().map(|d| format!("{d:02}")).collect::<Vec<_>>().join("");
    let trimmed = decimal.trim_start_matches('0');
    Ok(if trimmed.is_empty() { "0".to_owned() } else { trimmed.to_owned() })
}

fn parse_index(index: &str) -> Result<[u8; SYLLABLES], NameError> {
    if index.is_empty() || !index.bytes().all(|b| b.is_ascii_digit()) {
        return Err(NameError::InvalidIndex);
    }
    let trimmed = index.trim_start_matches('0');
    if trimmed.len() > SYLLABLES * 2 {
        return Err(NameError::IndexOutOfRange);
    }
    let mut digits = [0u8; SYLLABLES];
    // Pad to exactly 80 decimal digits, without floating-point or truncation.
    let offset = SYLLABLES * 2 - trimmed.len();
    for (i, b) in trimmed.bytes().enumerate() {
        let place = offset + i;
        let value = b - b'0';
        digits[place / 2] += if place % 2 == 0 { value * 10 } else { value };
    }
    Ok(digits)
}

/// One Feistel round mixes two 20-digit base-100 blocks:
/// (L, R) -> (R, L + F(R) mod 100), digit by digit.
/// Its exact inverse is (L', R') -> (R' - F(L') mod 100, L').
/// F need not itself be injective: the other half retains all information.
fn permute(input: [u8; SYLLABLES], inverse: bool) -> [u8; SYLLABLES] {
    let mut left = [0u8; HALF];
    let mut right = [0u8; HALF];
    left.copy_from_slice(&input[..HALF]);
    right.copy_from_slice(&input[HALF..]);

    if inverse {
        for round in (0..ROUNDS).rev() {
            let f = mix(&left, round);
            let mut previous_left = [0u8; HALF];
            for i in 0..HALF {
                previous_left[i] = (right[i] + 100 - f[i]) % 100;
            }
            right = left;
            left = previous_left;
        }
    } else {
        for round in 0..ROUNDS {
            let f = mix(&right, round);
            let mut next_right = [0u8; HALF];
            for i in 0..HALF {
                next_right[i] = (left[i] + f[i]) % 100;
            }
            left = right;
            right = next_right;
        }
    }
    let mut result = [0u8; SYLLABLES];
    result[..HALF].copy_from_slice(&left);
    result[HALF..].copy_from_slice(&right);
    result
}

/// Deterministic, platform-independent diffusion, not cryptographic security.
/// Hash the entire half-block using FNV-1a, then expand with SplitMix64.
/// Wrapping operations have specified u64 semantics; no randomness or floats.
fn mix(block: &Block, round: u8) -> Block {
    let mut state = 0xcbf29ce484222325u64;
    for byte in std::iter::once(round).chain(block.iter().copied()) {
        state = (state ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    let mut result = [0u8; HALF];
    for digit in &mut result {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        *digit = (z % 100) as u8;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn alphabet_has_exactly_100_distinct_syllables() {
        let alphabet: HashSet<_> = ONSETS.iter().flat_map(|o| {
            VOWELS.iter().map(move |v| format!("{o}{v}"))
        }).collect();
        assert_eq!(alphabet.len(), 100);
    }

    #[test]
    fn round_trips_full_domain_boundaries_and_old_collision() {
        let values = [
            "0".to_owned(),
            "1".to_owned(),
            "42".to_owned(),
            "9007199254740992".to_owned(), // 2^53: formerly the same seed as zero.
            "9007199254741034".to_owned(), // 2^53 + 42.
            format!("1{}", "0".repeat(50)),
            format!("1{}", "0".repeat(79)),
            "9".repeat(80),
        ];
        let mut seen = HashSet::new();
        for index in values {
            let name = name_atom(&index).unwrap();
            assert_eq!(name.split('-').count(), SYLLABLES);
            assert_eq!(atom_index(&name).unwrap(), index);
            assert!(seen.insert(name));
        }
    }

    #[test]
    fn rejects_invalid_inputs_and_preserves_leading_zero_equivalence() {
        assert_eq!(name_atom("0042"), name_atom("42"));
        assert_eq!(name_atom("000"), name_atom("0"));
        for invalid in ["", "-1", "+1", "1.5", " 42", "٤٢"] {
            assert_eq!(name_atom(invalid), Err(NameError::InvalidIndex));
        }
        assert_eq!(name_atom(&format!("1{}", "0".repeat(80))), Err(NameError::IndexOutOfRange));
        assert_eq!(atom_index("ka"), Err(NameError::InvalidNameLength));
        assert!(matches!(atom_index(&("xyz-".repeat(39) + "xyz")), Err(NameError::InvalidSyllable(_))));
    }

    #[test]
    fn v1_golden_vectors_are_stable() {
        let vectors = [
            ("0", "se-di-cho-va-ra-zu-lu-di-zhe-pe-shu-vo-cho-so-zho-bi-shu-the-ra-si-she-se-zho-pa-ni-tra-vu-bu-gu-si-gi-tha-pe-vo-ko-tra-mo-no-fi-fe"),
            ("42", "shi-ma-bi-bra-fe-the-lo-zo-pi-sa-ru-zu-fe-thi-zhe-le-gi-di-shi-lu-tru-zhi-pi-zu-thi-be-na-chu-sho-le-zi-ga-la-zu-pu-su-gu-tho-no-ko"),
            ("9007199254741034", "bu-ge-tha-to-di-lu-che-ku-zo-che-de-ta-tra-be-bi-su-bu-vu-to-zhi-ri-vo-sha-tri-tu-zi-le-li-vu-vo-pe-na-tri-se-ze-ro-chi-shi-bi-nu"),
        ];
        for (index, expected) in vectors {
            assert_eq!(name_atom(index).unwrap(), expected);
            assert_eq!(atom_index(expected).unwrap(), index);
        }
    }

    #[test]
    fn distinct_and_reversible_in_sample_of_10_000() {
        let mut seen = HashSet::new();
        for index in 0..10_000u32 {
            let decimal = index.to_string();
            let name = name_atom(&decimal).unwrap();
            assert_eq!(atom_index(&name).unwrap(), decimal);
            assert!(seen.insert(name));
        }
    }
}
