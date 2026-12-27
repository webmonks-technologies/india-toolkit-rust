# India Toolkit for Rust

[![CI](https://github.com/webmonks-technologies/india-toolkit-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/webmonks-technologies/india-toolkit-rust/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/tag/webmonks-technologies/india-toolkit-rust?label=release)](https://github.com/webmonks-technologies/india-toolkit-rust/releases)
[![Stars](https://img.shields.io/github/stars/webmonks-technologies/india-toolkit-rust?label=stars)](https://github.com/webmonks-technologies/india-toolkit-rust)

Helpers for Indian business software in Rust: check a GSTIN, split GST into CGST, SGST and IGST, print rupees with lakh and crore commas, write amounts in words, and work with financial years. It has no dependencies unless you turn on the `jiff` feature.

It works in any Rust program (Rust 1.70 or newer), including applications built with Laravel for Rust.

## Install

```toml
[dependencies]
india-toolkit = "0.1"
```

## An invoice, start to finish

```rust
use india_toolkit::{Gst, Gstin, Paise, Rate, State};

# fn main() -> Result<(), india_toolkit::Error> {
let supplier: Gstin = "24AAACC1206D1ZM".parse()?;
let gujarat: State = "24".parse()?;

let taxable = Paise::from_rupees(100_000);
let tax = Gst::split(taxable, Rate::percent(18), supplier.state(), gujarat);
let total = taxable + tax.total();

assert_eq!(tax.cgst.grouped(), "9,000.00");
assert_eq!(tax.sgst.grouped(), "9,000.00");
assert_eq!(total.grouped(), "1,18,000.00");
assert_eq!(total.words(), "One Lakh Eighteen Thousand Rupees Only");
# Ok(())
# }
```

Every type reads text with `parse()`, and a wrong text gives an `Error` that says what is wrong.

## GSTIN

```rust
use india_toolkit::Gstin;

let gstin: Gstin = " 24aaacc1206d1zm ".parse().unwrap(); // spaces and case are fixed
assert_eq!(gstin.state().code(), "24");
assert_eq!(gstin.state().name(), "Gujarat");
assert_eq!(gstin.pan(), "AAACC1206D");

assert!("24AAACC1206D1ZX".parse::<Gstin>().is_err());
```

The check covers the layout, the state code and the check character, so most typing mistakes are found. It does not tell you whether the registration is active: only the GST portal knows that.

`State::all()` gives every state in order, ready for a dropdown.

## GST split

```rust
use india_toolkit::{Gst, Paise, Rate, State};

let (gujarat, maharashtra): (State, State) = ("24".parse().unwrap(), "27".parse().unwrap());
let rate: Rate = "0.25".parse().unwrap(); // or Rate::percent(18)

let tax = Gst::split(Paise::from_rupees(1000), rate, gujarat, maharashtra);
assert_eq!(tax.igst, Paise(250)); // another state, so IGST
```

CGST and SGST are each rounded to the nearest paisa, and `total()` adds the rounded parts, so the lines on the invoice always add up.

SEZ supplies, exports, cess and UTGST have rules of their own that this function does not cover.

## Rupees

Amounts are `Paise`, a whole number of paise, so there are no floating-point errors.

```rust
use india_toolkit::Paise;

let amount: Paise = "1234567.50".parse().unwrap();
assert_eq!(amount.grouped(), "12,34,567.50");
assert_eq!(amount.to_string(), "1234567.50");
assert_eq!(Paise(150).words(), "One Rupee and Fifty Paise Only");
```

`Paise` holds an `i64` that you can store in a `bigint` column: `amount.0`.

## Financial years

```rust
use india_toolkit::FinancialYear;

let year = FinancialYear::containing(2026, 3); // March 2026
assert_eq!(year.to_string(), "2025-26");
assert_eq!(year.next().to_string(), "2026-27");

let same: FinancialYear = "2025-26".parse().unwrap();
assert_eq!(same, year);
```

With the `jiff` feature you can convert a `jiff::civil::Date` with `FinancialYear::from(date)`, and get `first_day()` and `last_day()`. Use the date in India, because 31 March at 20:00 UTC is already 1 April there.

## Questions and problems

Open an [issue](https://github.com/webmonks-technologies/india-toolkit-rust/issues). For a security problem, see [SECURITY.md](https://github.com/webmonks-technologies/india-toolkit-rust/blob/main/SECURITY.md). To help with the code, see [CONTRIBUTING.md](https://github.com/webmonks-technologies/india-toolkit-rust/blob/main/CONTRIBUTING.md).

[llms.txt](https://github.com/webmonks-technologies/india-toolkit-rust/blob/main/llms.txt) describes the whole package in one short file, for coding assistants and for anyone who wants the quick version.

## License

MIT. See [LICENSE.md](https://github.com/webmonks-technologies/india-toolkit-rust/blob/main/LICENSE.md).

## About WebMonks Technologies

<a href="https://webmonks.in"><img src="https://raw.githubusercontent.com/webmonks-technologies/india-toolkit-rust/main/docs/webmonks-technologies.png" alt="WebMonks Technologies" height="48"></a>

[WebMonks Technologies](https://webmonks.in) has built web apps, mobile apps and SaaS products since 2015, from Ahmedabad, India. Need help with a Laravel or Rust project? [Get in touch](https://webmonks.in) or email [info@webmonks.in](mailto:info@webmonks.in).

Our other Rust packages: [Document Numbers for Laravel Rust](https://github.com/webmonks-technologies/laravel-document-numbers-rust), [Exception Email for Laravel Rust](https://github.com/webmonks-technologies/laravel-exception-email-rust), [Encrypted API Logs for Laravel Rust](https://github.com/webmonks-technologies/laravel-encrypted-api-logs-rust). This package also exists for [PHP](https://github.com/webmonks-technologies/india-toolkit) and [Go](https://github.com/webmonks-technologies/india-toolkit-go).
