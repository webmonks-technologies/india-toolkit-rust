use std::{fmt, str::FromStr};

use crate::{digits, Error};

/// An Indian financial year, 1 April to 31 March, held as the calendar year it
/// starts in: `FinancialYear(2025)` is `2025-26`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FinancialYear(pub i16);

impl FinancialYear {
    /// The financial year of a calendar year and a month from 1 to 12, both read
    /// from the date in India.
    pub const fn containing(year: i16, month: u8) -> Self {
        Self(if month < 4 { year - 1 } else { year })
    }

    /// The following financial year.
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// The financial year before this one.
    pub const fn previous(self) -> Self {
        Self(self.0 - 1)
    }
}

#[cfg(feature = "jiff")]
impl FinancialYear {
    /// 1 April.
    pub fn first_day(self) -> jiff::civil::Date {
        jiff::civil::date(self.0, 4, 1)
    }

    /// 31 March.
    pub fn last_day(self) -> jiff::civil::Date {
        jiff::civil::date(self.0 + 1, 3, 31)
    }
}

#[cfg(feature = "jiff")]
impl From<jiff::civil::Date> for FinancialYear {
    fn from(date: jiff::civil::Date) -> Self {
        Self::containing(date.year(), date.month().unsigned_abs())
    }
}

impl FromStr for FinancialYear {
    type Err = Error;

    fn from_str(label: &str) -> Result<Self, Error> {
        label
            .split_once('-')
            .filter(|(start, _)| start.len() == 4)
            .and_then(|(start, _)| digits(start))
            .map(|start| Self(start as i16))
            .filter(|year| year.to_string() == label)
            .ok_or(Error::InvalidFinancialYear)
    }
}

impl fmt::Display for FinancialYear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = (i32::from(self.0) + 1).rem_euclid(100);
        f.pad(&format!("{:04}-{end:02}", self.0))
    }
}
