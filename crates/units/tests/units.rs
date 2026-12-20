use kalk_units::Units;
use tempfile::tempdir;

#[test]
fn quantities() {
    let dir = tempdir().unwrap();
    let u = Units::new(dir.path().into());
    for (expr, expected) in [
        ("5 ft 10 in to cm", "177.8 cm"),
        ("1h 30min in min", "90 min"),
        ("1 m2 to cm2", "10000 cm²"),
        ("10 m/s * 2 s", "20 m"),
        ("32 F in C", "0 °C"),
        ("1 USD in 1INCH", "19.78068961 1INCH"),
        ("10 km in mi", "6.21371192237 mi"),
        ("3 ft + 6 in to cm", "106.68 cm"),
        ("(2 m + 30 cm) * 3", "6.9 m"),
        ("1 km / 2 m", "500"),
        ("60 km / 2 h in m/s", "8.33333333333 m/s"),
        ("10 m * 3 m", "30 m²"),
        ("1 m^3 to L", "1000 L"),
        ("2 kg * 3 m/s² to N", "6 N"),
        ("1 kWh in MJ", "3.6 MJ"),
        ("1 GiB in MB", "1073.741824 MB"),
        ("1 B to b", "8 b"),
        ("-40 °F to °C", "-40 °C"),
        ("0 C to F", "32 °F"),
        ("1 atm to Pa", "101325 Pa"),
        ("360 deg in turns", "1 turn"),
        ("1 gal to L", "3.785411784 L"),
        ("1 lb in oz", "16 oz"),
        ("100 USD to EUR", "93.743737 EUR"),
        ("100 usd to btc", "0.0021318194 BTC"),
        ("$12 + €9.3743737", "22 USD"),
        ("1 BTC in ETH", "30.1604451109 ETH"),
        ("10 USD/kg * 2 kg to USD", "20 USD"),
        ("100 USD to BHD", "37.6 BHD"),
    ] {
        assert_eq!(u.evaluate(expr).unwrap().unwrap(), expected, "{expr}");
    }
    for expr in [
        "2+3",
        "20% of 150",
        "2 * pi",
        "notes",
        "(2 + 3) * 4",
        "today + 3 days",
        "time in Tokyo",
    ] {
        assert!(u.evaluate(expr).is_none(), "{expr}");
    }
    for expr in [
        "1 m in kg",
        "2 lb + 1 s",
        "1 m / 0",
        "1 s to fake",
        "2 m^42",
    ] {
        assert!(u.evaluate(expr).unwrap().is_err(), "{expr}");
    }
    assert!(u.rate_status().contains("offline"));
    assert_eq!(dir.path().read_dir().unwrap().count(), 0);
}

#[test]
fn definitions_replace_atomically() {
    let dir = tempdir().unwrap();
    let mut u = Units::new(dir.path().into());
    u.configure("unit box = 12 kg\nunit pallet = 10 box", false)
        .unwrap();
    assert_eq!(
        u.evaluate("2 pallet + 1 box to kg").unwrap().unwrap(),
        "252 kg"
    );
    for bad in [
        "unit bad = 0 kg",
        "unit bad = 10 USD",
        "unit box = missing",
        "unit m = 2 ft",
        "unit USD = 1 kg",
    ] {
        assert!(u.configure(bad, false).is_err());
        assert_eq!(u.evaluate("1 box to kg").unwrap().unwrap(), "12 kg");
    }
    u.configure("", false).unwrap();
    assert!(u.evaluate("1 box to kg").is_none());
}

#[test]
fn cache_loading() {
    let dir = tempdir().unwrap();
    let cache = dir.path().join("rates-usd.json");
    for bad in [
        "{}",
        "junk",
        &include_str!("../src/usd.json").replace("2026-12-19", "2020-01-01"),
    ] {
        std::fs::write(&cache, bad).unwrap();
        assert!(
            Units::new(dir.path().into())
                .rate_status()
                .contains("bundled")
        );
    }
    std::fs::write(
        &cache,
        include_str!("../src/usd.json").replace("0.93743737", "0.5"),
    )
    .unwrap();
    let u = Units::new(dir.path().into());
    assert!(u.rate_status().contains("cached"));
    assert_eq!(u.evaluate("2 USD in EUR").unwrap().unwrap(), "1 EUR");
}

#[test]
#[ignore = "contacts the public HTTPS exchange-rate feed"]
fn online_refresh() {
    let dir = tempdir().unwrap();
    let mut u = Units::new(dir.path().into());
    u.configure("", true).unwrap();
    u.configure("", true).unwrap();
    for _ in 0..300 {
        if u.rate_status().contains("hourly checks") {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(
        u.rate_status().contains("hourly checks"),
        "{}",
        u.rate_status()
    );
    u.configure("", false).unwrap();
    assert!(u.rate_status().contains("offline"));
    assert!(
        Units::new(dir.path().into())
            .rate_status()
            .contains("cached")
    );
}

#[test]
fn every_bundled_code_converts_both_ways() {
    let dir = tempdir().unwrap();
    let u = Units::new(dir.path().into());
    let data: serde_json::Value = serde_json::from_str(include_str!("../src/usd.json")).unwrap();
    let quotes = data["usd"].as_object().unwrap();
    assert!(quotes.len() > 200);
    for (code, quote) in quotes {
        let code = code.to_ascii_uppercase();
        for (expr, expected) in [
            (format!("1 USD to {code}"), quote.as_f64().unwrap()),
            (format!("1 {code} to USD"), 1. / quote.as_f64().unwrap()),
        ] {
            let result = u
                .evaluate(&expr)
                .unwrap()
                .unwrap_or_else(|e| panic!("{expr}: {e}"));
            let value: f64 = result.split_whitespace().next().unwrap().parse().unwrap();
            assert!(
                (value / expected - 1.).abs() < 1e-7,
                "{expr} yielded {result}"
            );
        }
    }
}
