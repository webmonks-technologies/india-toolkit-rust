use std::{
    fmt,
    iter::Sum,
    ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign},
    str::FromStr,
};

use crate::{digits, Error};

const ONES: [&str; 20] = [
    "",
    "One",
    "Two",
    "Three",
    "Four",
    "Five",
    "Six",
    "Seven",
    "Eight",
    "Nine",
    "Ten",
    "Eleven",
    "Twelve",
    "Thirteen",
    "Fourteen",
    "Fifteen",
    "Sixteen",
    "Seventeen",
    "Eighteen",
    "Nineteen",
];
const TENS: [&str; 10] = [
    "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
];
const SCALES: [(u64, &str); 4] = [
    (10_000_000, "Crore"),
    (100_000, "Lakh"),
    (1_000, "Thousand"),
    (100, "Hundred"),
];

/// An amount of money in paise, so `Paise(100)` is one rupee.
///
/// `Display` writes it in rupees without grouping, such as `1234567.50`.
/// Parsing reads a decimal amount in rupees and rounds it to the nearest paisa.
/// Text with commas or a currency sign is refused.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Paise(pub i64);

impl Paise {
    /// Converts whole rupees.
    pub const fn from_rupees(rupees: i64) -> Self {
        Self(rupees * 100)
    }

    /// The amount in rupees with lakh and crore commas, such as `12,34,567.50`.
    pub fn grouped(self) -> String {
        let (sign, rupees, paise) = self.split();
        let digits = rupees.to_string();
        let mut out = String::from(sign);
        for (i, digit) in digits.chars().enumerate() {
            let left = digits.len() - i;
            if i > 0 && left >= 3 && left % 2 == 1 {
                out.push(',');
            }
            out.push(digit);
        }

        format!("{out}.{paise:02}")
    }

    /// The amount as printed on invoices and cheques, such as
    /// `One Lakh Twenty Thousand Rupees and Fifty Paise Only`.
    pub fn words(self) -> String {
        let (sign, rupees, paise) = self.split();
        let mut parts = Vec::new();
        if rupees > 0 || paise == 0 {
            let unit = if rupees == 1 { "Rupee" } else { "Rupees" };
            parts.push(format!("{} {unit}", number_words(rupees)));
        }
        if paise > 0 {
            let unit = if paise == 1 { "Paisa" } else { "Paise" };
            parts.push(format!("{} {unit}", number_words(paise)));
        }
        let minus = if sign.is_empty() { "" } else { "Minus " };

        format!("{minus}{} Only", parts.join(" and "))
    }

    fn split(self) -> (&'static str, u64, u64) {
        let total = self.0.unsigned_abs();
        let sign = if self.0 < 0 { "-" } else { "" };

        (sign, total / 100, total % 100)
    }
}

impl FromStr for Paise {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let text = text.trim();
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (rupees, decimals) = match text.split_once('.') {
            Some((_, "")) => return Err(Error::InvalidAmount),
            Some(parts) => parts,
            None => (text, "0"),
        };
        // At most 16 digits, so every amount fits in an i64 of paise.
        if rupees.len() > 16 || !decimals.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::InvalidAmount);
        }
        let rupees = digits(rupees).ok_or(Error::InvalidAmount)? as i64;

        let digit = |i: usize| {
            decimals
                .as_bytes()
                .get(i)
                .map_or(0, |b| i64::from(b - b'0'))
        };
        let paise = rupees * 100 + digit(0) * 10 + digit(1) + i64::from(digit(2) >= 5);

        Ok(Self(if negative { -paise } else { paise }))
    }
}

impl fmt::Display for Paise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (sign, rupees, paise) = self.split();
        f.pad(&format!("{sign}{rupees}.{paise:02}"))
    }
}

impl Add for Paise {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl AddAssign for Paise {
    fn add_assign(&mut self, other: Self) {
        self.0 += other.0;
    }
}

impl Sub for Paise {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl SubAssign for Paise {
    fn sub_assign(&mut self, other: Self) {
        self.0 -= other.0;
    }
}

impl Mul<i64> for Paise {
    type Output = Self;
    fn mul(self, times: i64) -> Self {
        Self(self.0 * times)
    }
}

impl Neg for Paise {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Sum for Paise {
    fn sum<I: Iterator<Item = Self>>(amounts: I) -> Self {
        Self(amounts.map(|amount| amount.0).sum())
    }
}

fn number_words(n: u64) -> String {
    if n == 0 {
        return "Zero".into();
    }
    let mut rest = n;
    let mut words = Vec::new();
    for (size, name) in SCALES {
        if rest >= size {
            words.push(format!("{} {name}", number_words(rest / size)));
            rest %= size;
        }
    }
    if rest >= 20 {
        words.push(TENS[(rest / 10) as usize].into());
        rest %= 10;
    }
    if rest > 0 {
        words.push(ONES[rest as usize].into());
    }

    words.join(" ")
}
