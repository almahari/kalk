use chrono::{DateTime, FixedOffset, Local, LocalResult, NaiveDateTime, Offset, TimeZone, Utc};
use chrono_tz::{TZ_VARIANTS, Tz};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Clone, Copy)]
pub(crate) enum Zone {
    Local,
    Named(Tz),
    Fixed(FixedOffset),
}

// Keep the canonical city when there are several historical IANA links.
static CITIES: LazyLock<HashMap<String, Tz>> = LazyLock::new(|| {
    let mut cities = HashMap::new();
    for zone in TZ_VARIANTS {
        let name = zone.name().to_ascii_lowercase().replace('_', " ");
        if let Some((_, city)) = name.rsplit_once('/')
            && !name.starts_with("etc/")
            && !name.starts_with("us/")
            && !name.starts_with("canada/")
        {
            cities.entry(city.to_owned()).or_insert(zone);
        }
        cities.insert(name, zone);
    }
    cities
});

impl Zone {
    pub fn parse(s: &str) -> Option<Self> {
        if s == "local" {
            return Some(Self::Local);
        }
        if let Some(offset) = s
            .strip_prefix("utc")
            .or_else(|| s.strip_prefix("gmt"))
            .filter(|x| !x.is_empty())
        {
            let sign = match offset.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let digits = &offset[1..];
            let (h, m) = if let Some((h, m)) = digits.split_once(':') {
                (h, m)
            } else if digits.len() == 4 && digits.is_ascii() {
                digits.split_at(2)
            } else {
                (digits, "00")
            };
            if h.len() > 2
                || m.len() != 2
                || !h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit())
            {
                return None;
            }
            let h: i32 = h.parse().ok()?;
            let m: i32 = m.parse().ok()?;
            if m >= 60 {
                return None;
            }
            return FixedOffset::east_opt(sign * (h * 3600 + m * 60)).map(Self::Fixed);
        }
        let name = match s {
            "utc" | "gmt" | "z" | "zulu" => "UTC",
            "ny" | "nyc" | "new york city" | "boston" | "miami" | "washington dc" | "et"
            | "eastern" | "est" | "edt" => "America/New_York",
            "la" | "sf" | "san francisco" | "seattle" | "las vegas" | "california" | "pt"
            | "pacific" | "pst" | "pdt" => "America/Los_Angeles",
            "dallas" | "houston" | "austin" | "ct" | "central" | "cst" | "cdt" => "America/Chicago",
            "mt" | "mountain" | "mst" | "mdt" => "America/Denver",
            "hawaii" | "hst" => "Pacific/Honolulu",
            "uk" | "bst" | "edinburgh" | "manchester" => "Europe/London",
            "cet" | "cest" | "munich" | "frankfurt" => "Europe/Berlin",
            "eet" | "eest" => "Europe/Athens",
            "japan" | "jst" => "Asia/Tokyo",
            "kst" => "Asia/Seoul",
            "india" | "ist" | "delhi" | "new delhi" | "mumbai" | "bangalore" | "bengaluru"
            | "chennai" | "hyderabad" => "Asia/Kolkata",
            "beijing" | "shenzhen" | "china" => "Asia/Shanghai",
            "hkt" => "Asia/Hong_Kong",
            "sg" | "sgt" => "Asia/Singapore",
            "uae" | "abu dhabi" => "Asia/Dubai",
            "manama" => "Asia/Bahrain",
            "jeddah" | "mecca" => "Asia/Riyadh",
            "cape town" => "Africa/Johannesburg",
            "aest" | "aedt" => "Australia/Sydney",
            "nzst" | "nzdt" | "wellington" => "Pacific/Auckland",
            "são paulo" | "rio de janeiro" => "America/Sao_Paulo",
            _ => return CITIES.get(&s.replace('_', " ")).copied().map(Self::Named),
        };
        name.parse().ok().map(Self::Named)
    }

    pub fn at(self, instant: DateTime<Utc>) -> DateTime<FixedOffset> {
        let offset = match self {
            Self::Local => Local.offset_from_utc_datetime(&instant.naive_utc()).fix(),
            Self::Named(zone) => zone.offset_from_utc_datetime(&instant.naive_utc()).fix(),
            Self::Fixed(offset) => offset,
        };
        instant.with_timezone(&offset)
    }

    pub fn resolve(self, wall: NaiveDateTime) -> Result<DateTime<Utc>, String> {
        let result = match self {
            Self::Local => Local.from_local_datetime(&wall).map(|v| v.to_utc()),
            Self::Named(zone) => zone.from_local_datetime(&wall).map(|v| v.to_utc()),
            Self::Fixed(offset) => offset.from_local_datetime(&wall).map(|v| v.to_utc()),
        };
        match result {
            LocalResult::Single(t) => Ok(t),
            LocalResult::None => Err("This local time does not exist in that zone".into()),
            LocalResult::Ambiguous(..) => Err("Ambiguous local time. Specify a UTC offset".into()),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Local => "local".into(),
            Self::Named(zone) => zone.to_string(),
            Self::Fixed(offset) => format!("UTC{offset}"),
        }
    }
}
