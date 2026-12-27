use india_toolkit::{Error, FinancialYear, Gst, Gstin, Paise, Rate, State};

fn state(code: &str) -> State {
    code.parse().unwrap()
}

#[test]
fn reads_a_gstin() {
    let gstin: Gstin = " 27aapfu0939f1zv ".parse().unwrap();
    assert_eq!(gstin.as_str(), "27AAPFU0939F1ZV");
    assert_eq!(gstin.to_string(), "27AAPFU0939F1ZV");
    assert_eq!(gstin.pan(), "AAPFU0939F");
    assert_eq!(gstin.state().code(), "27");
    assert_eq!(gstin.state().name(), "Maharashtra");
}

#[test]
fn refuses_a_wrong_gstin() {
    for wrong in [
        "27AAPFU0939F1ZW",
        "27AAPFU0993F1ZV",
        "99AAPFU0939F1ZV",
        "",
        "27AAPFU0939F1ZV\n1",
        "२७AAPFU0939F1ZV",
        "२AAPFU0939F1",
    ] {
        assert_eq!(wrong.parse::<Gstin>(), Err(Error::InvalidGstin), "{wrong}");
    }
}

#[test]
fn lists_states_in_order() {
    let codes: Vec<_> = State::all().map(State::code).collect();
    assert_eq!(codes.len(), 39);
    assert!(codes.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!("40".parse::<State>(), Err(Error::InvalidState));
}

#[test]
fn reads_rupees() {
    for (text, paise) in [
        ("0", 0),
        ("1.00", 100),
        ("0.5", 50),
        ("1.995", 200),
        ("1.994", 199),
        ("-19.01", -1901),
        (" 7 ", 700),
        ("9999999999999999.99", 999_999_999_999_999_999),
    ] {
        assert_eq!(text.parse(), Ok(Paise(paise)), "{text}");
    }
    for wrong in [
        "",
        "12,000",
        "₹5",
        "1e3",
        ".5",
        "5.",
        "+5",
        "--5",
        "12345678901234567",
        "1.५",
    ] {
        assert_eq!(wrong.parse::<Paise>(), Err(Error::InvalidAmount), "{wrong}");
    }
}

#[test]
fn writes_rupees() {
    for (paise, text) in [
        (0, "0.00"),
        (99_900, "999.00"),
        (100_000, "1,000.00"),
        (123_456_750, "12,34,567.50"),
        (10_000_000, "1,00,000.00"),
        (-123_456_789_012, "-1,23,45,67,890.12"),
        (i64::MIN, "-92,23,37,20,36,85,47,758.08"),
    ] {
        assert_eq!(Paise(paise).grouped(), text);
    }
    assert_eq!(Paise(-123_456_705).to_string(), "-1234567.05");
    assert_eq!(format!("{:>8}", Paise(150)), "    1.50");
}

#[test]
fn writes_words() {
    for (paise, words) in [
        (0, "Zero Rupees Only"),
        (100, "One Rupee Only"),
        (50, "Fifty Paise Only"),
        (
            12_000_050,
            "One Lakh Twenty Thousand Rupees and Fifty Paise Only",
        ),
        (
            123_000_000_000,
            "One Hundred Twenty Three Crore Rupees Only",
        ),
        (-1901, "Minus Nineteen Rupees and One Paisa Only"),
        (10_000_000_000_000, "Ten Thousand Crore Rupees Only"),
    ] {
        assert_eq!(Paise(paise).words(), words);
    }
}

#[test]
fn adds_amounts() {
    let mut total: Paise = [Paise(150), Paise(250)].into_iter().sum();
    total += Paise::from_rupees(2) * 3;
    total -= Paise(100);
    assert_eq!(total - Paise(900), Paise::default());
    assert_eq!(-total, Paise(-900));
}

#[test]
fn splits_gst() {
    let (gujarat, maharashtra) = (state("24"), state("27"));
    let same = |cgst| Gst {
        cgst: Paise(cgst),
        sgst: Paise(cgst),
        igst: Paise(0),
    };
    let other = |igst| Gst {
        igst: Paise(igst),
        ..Gst::default()
    };
    let thousand = Paise::from_rupees(1000);

    assert_eq!(
        Gst::split(thousand, Rate::percent(18), gujarat, gujarat),
        same(9000)
    );
    assert_eq!(
        Gst::split(Paise(105), Rate::percent(18), gujarat, gujarat),
        same(9)
    );
    for (taxable, rate, igst) in [
        (thousand, "18", 18_000),
        (thousand, "0.25", 250),
        (Paise(50), "1", 1),
        (Paise(-50), "1", -1),
        (
            Paise(999_999_999_999_999_999),
            "18",
            180_000_000_000_000_000,
        ),
    ] {
        assert_eq!(
            Gst::split(taxable, rate.parse().unwrap(), gujarat, maharashtra),
            other(igst)
        );
    }
    assert_eq!(same(9).total(), Paise(18));
}

#[test]
fn refuses_a_wrong_rate() {
    assert_eq!("0.5".parse(), Ok(Rate(50)));
    assert_eq!("100".parse(), Ok(Rate::percent(100)));
    for wrong in ["", "-5", "18%", "100.01", "0.125", "5.", "+5", "0.+5"] {
        assert_eq!(wrong.parse::<Rate>(), Err(Error::InvalidRate), "{wrong}");
    }
}

#[test]
fn knows_financial_years() {
    assert_eq!(FinancialYear::containing(2026, 3).to_string(), "2025-26");
    assert_eq!(FinancialYear::containing(2026, 4).to_string(), "2026-27");

    let year: FinancialYear = "1999-00".parse().unwrap();
    assert_eq!(year.next().to_string(), "2000-01");
    assert_eq!(year.previous().to_string(), "1998-99");
    for wrong in ["", "2025-27", "2025-2026", "+025-26", "25-26", "2025"] {
        assert_eq!(
            wrong.parse::<FinancialYear>(),
            Err(Error::InvalidFinancialYear),
            "{wrong}"
        );
    }
}

#[cfg(feature = "jiff")]
#[test]
fn converts_dates() {
    use jiff::civil::date;

    let year = FinancialYear::from(date(2026, 3, 31));
    assert_eq!(
        (year.first_day(), year.last_day()),
        (date(2025, 4, 1), date(2026, 3, 31))
    );
    assert_eq!(FinancialYear::from(date(2026, 4, 1)), year.next());
}

#[test]
fn errors_say_what_is_wrong() {
    let error: Box<dyn std::error::Error> = Box::new("x".parse::<Gstin>().unwrap_err());
    assert_eq!(error.to_string(), "invalid GSTIN");
}
