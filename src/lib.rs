#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod amount;
mod financial_year;
mod gst;
mod gstin;
mod state;

use std::fmt;

pub use amount::Paise;
pub use financial_year::FinancialYear;
pub use gst::{Gst, Rate};
pub use gstin::Gstin;
pub use state::State;

/// Why a text could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The text is not the GSTIN of a regular taxpayer.
    InvalidGstin,
    /// The text is not a known two-digit state code.
    InvalidState,
    /// The text is not a plain decimal number.
    InvalidAmount,
    /// The text is not a GST rate from 0 to 100 with at most two decimals.
    InvalidRate,
    /// The text is not a financial year such as `2025-26`.
    InvalidFinancialYear,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidGstin => "invalid GSTIN",
            Self::InvalidState => "invalid state code",
            Self::InvalidAmount => "invalid amount",
            Self::InvalidRate => "invalid GST rate",
            Self::InvalidFinancialYear => "invalid financial year",
        })
    }
}

impl std::error::Error for Error {}

/// Reads ASCII digits only. `str::parse` would also take a leading `+`.
fn digits(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}
