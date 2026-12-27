use std::str::FromStr;

use crate::{digits, Error, Paise, State};

/// A GST rate in hundredths of a percent, so `Rate(1800)` is 18%.
///
/// Parsing reads a rate in percent, such as `18` or `0.25`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rate(pub u32);

impl Rate {
    /// A whole-number rate: `Rate::percent(18)` is 18%.
    pub const fn percent(percent: u32) -> Self {
        Self(percent * 100)
    }
}

impl FromStr for Rate {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let (whole, decimals) = text.split_once('.').unwrap_or((text, "00"));
        if whole.len() > 3 || !(1..=2).contains(&decimals.len()) {
            return Err(Error::InvalidRate);
        }
        let read = |text: &str| digits(text).ok_or(Error::InvalidRate);
        let rate = read(whole)? * 100 + read(&format!("{decimals:0<2}"))?;
        if rate > 10_000 {
            return Err(Error::InvalidRate);
        }

        Ok(Self(rate as u32))
    }
}

/// The GST on one taxable value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Gst {
    /// Central GST, for a supply inside one state.
    pub cgst: Paise,
    /// State GST, for a supply inside one state.
    pub sgst: Paise,
    /// Integrated GST, for a supply to another state.
    pub igst: Paise,
}

impl Gst {
    /// Works out the tax on a taxable value. When the supplier's state is also
    /// the place of supply, CGST and SGST are half the rate each. Otherwise the
    /// full rate is IGST. Each part is rounded to the nearest paisa.
    ///
    /// SEZ supplies, exports, cess and UTGST need rules of your own.
    pub fn split(taxable: Paise, rate: Rate, supplier: State, place_of_supply: State) -> Self {
        if supplier != place_of_supply {
            return Self {
                igst: share(taxable, rate, 10_000),
                ..Self::default()
            };
        }
        let half = share(taxable, rate, 20_000);

        Self {
            cgst: half,
            sgst: half,
            ..Self::default()
        }
    }

    /// The whole tax. It is the sum of the rounded parts, so the lines on an
    /// invoice always add up.
    pub fn total(self) -> Paise {
        self.cgst + self.sgst + self.igst
    }
}

/// Rounds half away from zero. The product can pass the limit of an i64.
fn share(taxable: Paise, rate: Rate, divisor: i128) -> Paise {
    let product = i128::from(taxable.0) * i128::from(rate.0);
    let half = divisor / 2 * product.signum();

    Paise(((product + half) / divisor) as i64)
}
