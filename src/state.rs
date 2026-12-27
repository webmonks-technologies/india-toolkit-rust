use std::{fmt, str::FromStr};

use crate::Error;

/// Every state code in order. 25 and 28 are retired codes that older GSTINs
/// still carry.
const STATES: [(&str, &str); 39] = [
    ("01", "Jammu and Kashmir"),
    ("02", "Himachal Pradesh"),
    ("03", "Punjab"),
    ("04", "Chandigarh"),
    ("05", "Uttarakhand"),
    ("06", "Haryana"),
    ("07", "Delhi"),
    ("08", "Rajasthan"),
    ("09", "Uttar Pradesh"),
    ("10", "Bihar"),
    ("11", "Sikkim"),
    ("12", "Arunachal Pradesh"),
    ("13", "Nagaland"),
    ("14", "Manipur"),
    ("15", "Mizoram"),
    ("16", "Tripura"),
    ("17", "Meghalaya"),
    ("18", "Assam"),
    ("19", "West Bengal"),
    ("20", "Jharkhand"),
    ("21", "Odisha"),
    ("22", "Chhattisgarh"),
    ("23", "Madhya Pradesh"),
    ("24", "Gujarat"),
    ("25", "Daman and Diu"),
    ("26", "Dadra and Nagar Haveli and Daman and Diu"),
    ("27", "Maharashtra"),
    ("28", "Andhra Pradesh (before division)"),
    ("29", "Karnataka"),
    ("30", "Goa"),
    ("31", "Lakshadweep"),
    ("32", "Kerala"),
    ("33", "Tamil Nadu"),
    ("34", "Puducherry"),
    ("35", "Andaman and Nicobar Islands"),
    ("36", "Telangana"),
    ("37", "Andhra Pradesh"),
    ("38", "Ladakh"),
    ("97", "Other Territory"),
];

/// A two-digit GST state code, such as `27` for Maharashtra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct State(u8);

impl State {
    /// Every state in order of its code, ready for a dropdown.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..STATES.len() as u8).map(Self)
    }

    /// The two digits, such as `27`.
    pub fn code(self) -> &'static str {
        STATES[usize::from(self.0)].0
    }

    /// The state's name, such as `Maharashtra`.
    pub fn name(self) -> &'static str {
        STATES[usize::from(self.0)].1
    }
}

impl FromStr for State {
    type Err = Error;

    fn from_str(code: &str) -> Result<Self, Error> {
        STATES
            .iter()
            .position(|(known, _)| *known == code)
            .map(|i| Self(i as u8))
            .ok_or(Error::InvalidState)
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.code())
    }
}
