use super::*;

fn result(input: &str) -> String {
    evaluate(input)
        .unwrap_or_else(|| panic!("not recognized: {input}"))
        .unwrap_or_else(|e| panic!("{input}: {e}"))
}

#[test]
fn other_modules() {
    for input in [
        "",
        "2 + 3",
        "20% of 150",
        "10 km in mi",
        "100 USD to EUR",
        "1 day to hours",
        "1 month",
        "5 h + 3 h",
        "-2s",
        "2024 - 3 - 1",
        "1/2/2024",
        "log(2)",
        "a note",
        "10 in to cm",
        "12",
        "may",
        "new york",
        "1:2",
    ] {
        assert_eq!(evaluate(input), None, "{input}");
    }
}

#[test]
fn dates() {
    for (s, want) in [
        ("2024-02-29 + 1 year", "2025-02-28"),
        ("2024-01-31 + 1 month", "2024-02-29"),
        ("2024/5/31 minus 1 quarter", "2024-02-29"),
        ("March 3rd, 2024 + 2 weeks - 1 day", "2024-03-16"),
        ("  29  FEB 2024   plus 1 fortnight", "2024-03-14"),
        ("2024-03-01+1day", "2024-03-02"),
        ("2024-03-01 23:30 + 45 min", "2024-03-02 00:15:00"),
        ("noon on 2024-01-01 - 1 second", "2024-01-01 11:59:59"),
        ("2024-01-01 at 12 am", "2024-01-01 00:00:00"),
        ("2024-01-01 at 12 pm", "2024-01-01 12:00:00"),
    ] {
        assert_eq!(result(s), want, "{s}");
    }
}

#[test]
fn relative() {
    let now = DateTime::parse_from_rfc3339("2024-03-01T12:00:00Z")
        .unwrap()
        .to_utc();
    let today = Zone::Local.at(now).date_naive();
    let eval = |s| calculate(s, now).unwrap().unwrap();
    for (s, offset) in [
        ("today + 3 days", 3),
        ("in 2 weeks", 14),
        ("3 days ago", -3),
        ("yesterday", -1),
        ("tomorrow", 1),
        ("day after tomorrow", 2),
        ("1 day from now", 1),
    ] {
        assert_eq!(eval(s), (today + Duration::days(offset)).to_string());
    }
    assert_eq!(eval("next friday utc"), "2024-03-08");
    assert_eq!(eval("last fri utc"), "2024-02-23");
    assert_eq!(eval("this monday utc"), "2024-02-26");
    assert_eq!(eval("days until tomorrow"), "1 day");
    assert_eq!(eval("days since yesterday"), "1 day");
    assert_eq!(eval("date in auckland"), "2024-03-02");
    assert_eq!(
        eval("time in tokyo"),
        "2024-03-01 21:00:00 Asia/Tokyo (+09:00)"
    );
    assert!(result("Time in Tokyo?").contains("Asia/Tokyo"));
}

#[test]
fn weekdays() {
    for (s, want) in [
        ("2024-03-01 + 1 business day", "2024-03-04"),
        ("2024-03-02 + 6 workdays", "2024-03-11"),
        ("2024-03-03 - 1 weekday", "2024-03-01"),
        ("2024-03-04 - 10 weekdays", "2024-02-19"),
        ("2024-03-02 + 0 weekdays", "2024-03-02"),
    ] {
        assert_eq!(result(s), want);
    }
}

#[test]
fn fields() {
    for (s, want) in [
        ("weekday of 2024-02-29", "Thursday"),
        ("day of year 2024-03-01", "61"),
        ("week number for 2021-01-01", "53"),
        ("quarter of 2025-12-31", "Q4"),
        ("start of week 2024-03-03", "2024-02-26"),
        ("end of week 2024-03-01", "2024-03-03"),
        ("end of month 2024-02-10", "2024-02-29"),
        ("start of year 2024-06-30", "2024-01-01"),
        ("unix timestamp 1970-01-01 UTC", "0"),
        ("1970-01-01 01:00 UTC+1 to unix", "0"),
        ("from unix -1", "1969-12-31 23:59:59 UTC (+00:00)"),
    ] {
        assert_eq!(result(s), want, "{s}");
    }
}

#[test]
fn difference_queries() {
    for (s, want) in [
        ("2024-03-01 - 2024-02-28", "2 days"),
        ("2024-02-28 - 2024-03-01", "-2 days"),
        ("how many days between 2024-03-01 and 2024-02-28?", "2 days"),
        (
            "hours between 2024-03-10 midnight NYC and 2024-03-11 midnight NYC",
            "23 hours",
        ),
        ("minutes between 10:30 UTC and 12:00 UTC", "90 minutes"),
    ] {
        assert_eq!(result(s), want, "{s}");
    }
}

#[test]
fn conversions() {
    for (s, want) in [
        (
            "2024-07-01 9am New York to London",
            "2024-07-01 14:00:00 Europe/London (+01:00)",
        ),
        (
            "2024-01-01 9 am PST in Tokyo",
            "2024-01-02 02:00:00 Asia/Tokyo (+09:00)",
        ),
        (
            "2024-07-01 9 AM in San Francisco to Mumbai",
            "2024-07-01 21:30:00 Asia/Kolkata (+05:30)",
        ),
        (
            "2024-01-01 00:00 UTC -> Asia/Kathmandu",
            "2024-01-01 05:45:00 Asia/Kathmandu (+05:45)",
        ),
        (
            "2024-01-01 00:00 UTC+0530 to UTC-03:30",
            "2023-12-31 15:00:00 UTC-03:30 (-03:30)",
        ),
        (
            "2024-01-01T01:30:00+02:00 to UTC",
            "2023-12-31 23:30:00 UTC (+00:00)",
        ),
        (
            "2024-03-09 noon America/New_York + 1 day",
            "2024-03-10 12:00:00 America/New_York (-04:00)",
        ),
        (
            "2024-03-09 noon NYC + 24 hours",
            "2024-03-10 13:00:00 America/New_York (-04:00)",
        ),
    ] {
        assert_eq!(result(s), want, "{s}");
    }
}

#[test]
fn errors() {
    for s in [
        "time in Atlantis",
        "time in UTC+24",
        "time in GMT-12:99",
        "2023-02-29",
        "31 February 2024",
        "25:00",
        "13 pm",
        "2024-03-10 02:30 NYC",
        "2024-11-03 01:30 New York",
        "today + 99999999999999999999 days",
        "today - 9223372036854775807 weeks",
        "today + 4294967295 months",
        "from unix 9223372036854775807",
    ] {
        assert!(matches!(evaluate(s), Some(Err(_))), "{s}");
    }
}

#[test]
fn natural_phrases() {
    assert_eq!(
        result("3 business days before 4th March 2024"),
        "2024-02-28"
    );
    assert_eq!(result("1 month after 2024-01-31"), "2024-02-29");
    assert_eq!(result("3 days from today"), result("today + 3 days"));
    assert_eq!(result("next week"), result("today + 7 days"));
    assert_eq!(
        result("time difference between Tokyo and Delhi"),
        "3 h 30 min"
    );
    assert!(result("London to Tokyo").contains("Asia/Tokyo"));
    assert!(result("now in London + 2 hours").contains("Europe/London"));
}
