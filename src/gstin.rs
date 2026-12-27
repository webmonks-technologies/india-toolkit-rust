use std::{fmt, str::FromStr};

use crate::{Error, State};

const CHARACTERS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The 15-character GST number of a regular taxpayer: state code, PAN, entity
/// character, `Z` and check character.
///
/// Parsing trims and upper-cases the text, then checks its layout, state code
/// and check character. UIN, TDS and TCS registrations use other layouts and are
/// not accepted. A valid check character does not prove that the registration is
/// active.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Gstin {
    text: String,
    state: State,
}

impl Gstin {
    /// The whole number, in upper case.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The state of registration.
    pub fn state(&self) -> State {
        self.state
    }

    /// The holder's PAN.
    pub fn pan(&self) -> &str {
        &self.text[2..12]
    }
}

impl FromStr for Gstin {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let text = text.trim().to_ascii_uppercase();
        let bytes: &[u8; 15] = text
            .as_bytes()
            .try_into()
            .map_err(|_| Error::InvalidGstin)?;

        let layout = bytes.iter().enumerate().all(|(i, b)| match i {
            0 | 1 | 7..=10 => b.is_ascii_digit(),
            2..=6 | 11 => b.is_ascii_uppercase(),
            12 => matches!(b, b'1'..=b'9' | b'A'..=b'Z'),
            13 => *b == b'Z',
            _ => b.is_ascii_digit() || b.is_ascii_uppercase(),
        });
        if !layout || check_character(&bytes[..14]) != bytes[14] {
            return Err(Error::InvalidGstin);
        }
        let state = text[..2].parse().map_err(|_| Error::InvalidGstin)?;

        Ok(Self { text, state })
    }
}

impl fmt::Display for Gstin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.text)
    }
}

/// Multiplies each character's value by 1 and 2 in turn, adds both base-36
/// digits of every product, and completes the sum to a multiple of 36.
fn check_character(first14: &[u8]) -> u8 {
    let sum: usize = first14
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let value = CHARACTERS.iter().position(|c| c == b).unwrap_or(0);
            let product = value * (i % 2 + 1);
            product / 36 + product % 36
        })
        .sum();

    CHARACTERS[(36 - sum % 36) % 36]
}
