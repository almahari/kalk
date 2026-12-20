//! Calendar expressions for Kalk. See README.md for syntax.
mod zone;
use chrono::{DateTime, Datelike, Duration, Months, NaiveDate, NaiveTime, Utc};
use regex::Regex;
use std::sync::LazyLock;
use zone::Zone;

macro_rules! re {
    ($s:literal) => {{
        static REGEX: LazyLock<Regex> = LazyLock::new(|| Regex::new($s).unwrap());
        &*REGEX
    }};
}

type Answer<T> = Option<Result<T, String>>;
const RANGE: &str = "Date or duration out of range";
const DATE: &str = "Invalid calendar date";

#[derive(Clone, Copy)]
struct Moment {
    utc: DateTime<Utc>,
    zone: Zone,
    timed: bool,
    explicit: bool,
}

impl Moment {
    fn date(self) -> NaiveDate {
        self.zone.at(self.utc).date_naive()
    }

    fn render(self) -> String {
        let local = self.zone.at(self.utc);
        if !self.timed {
            return local.format("%Y-%m-%d").to_string();
        }
        let text = local.format("%Y-%m-%d %H:%M:%S");
        if self.explicit {
            format!("{text} {} ({})", self.zone.label(), local.offset())
        } else {
            text.to_string()
        }
    }

    fn shift(mut self, n: i64, unit: &str) -> Result<Self, String> {
        let wall = self.zone.at(self.utc).naive_local();
        let unit = unit.trim_end_matches('s');
        let shifted = match unit {
            "year" | "month" | "quarter" => {
                let scale = match unit {
                    "year" => 12,
                    "quarter" => 3,
                    _ => 1,
                };
                let months = Months::new(
                    u32::try_from(n.unsigned_abs().checked_mul(scale).ok_or(RANGE)?)
                        .map_err(|_| RANGE)?,
                );
                if n < 0 {
                    wall.checked_sub_months(months)
                } else {
                    wall.checked_add_months(months)
                }
            }
            "day" | "week" | "fortnight" => {
                let scale = match unit {
                    "week" => 7,
                    "fortnight" => 14,
                    _ => 1,
                };
                wall.checked_add_signed(
                    Duration::try_days(n.checked_mul(scale).ok_or(RANGE)?).ok_or(RANGE)?,
                )
            }
            "business day" | "workday" | "weekday" => {
                let mut day = wall;
                let step = Duration::days(n.signum());
                let mut left = n.unsigned_abs();
                while left > 0 && day.weekday().number_from_monday() > 5 {
                    day = day.checked_add_signed(step).ok_or(RANGE)?;
                    if day.weekday().number_from_monday() <= 5 {
                        left -= 1;
                    }
                }
                let weeks = i64::try_from(left / 5).map_err(|_| RANGE)? * n.signum();
                day = day
                    .checked_add_signed(Duration::try_weeks(weeks).ok_or(RANGE)?)
                    .ok_or(RANGE)?;
                left %= 5;
                while left > 0 {
                    day = day.checked_add_signed(step).ok_or(RANGE)?;
                    if day.weekday().number_from_monday() <= 5 {
                        left -= 1;
                    }
                }
                Some(day)
            }
            _ => {
                let scale = match unit {
                    "hour" | "hr" | "h" => 3600,
                    "minute" | "min" => 60,
                    _ => 1,
                };
                let delta =
                    Duration::try_seconds(n.checked_mul(scale).ok_or(RANGE)?).ok_or(RANGE)?;
                self.utc = self.utc.checked_add_signed(delta).ok_or(RANGE)?;
                self.timed = true;
                return self.checked();
            }
        }
        .ok_or(RANGE)?;
        self.utc = self.zone.resolve(shifted)?;
        self.checked()
    }

    fn checked(self) -> Result<Self, String> {
        if (1..=9999).contains(&self.utc.year()) {
            Ok(self)
        } else {
            Err(RANGE.into())
        }
    }
}

fn date(s: &str, today: NaiveDate) -> Answer<NaiveDate> {
    let offset = match s {
        "today" => 0,
        "tomorrow" => 1,
        "yesterday" => -1,
        "day after tomorrow" | "the day after tomorrow" => 2,
        "day before yesterday" | "the day before yesterday" => -2,
        _ => {
            if let Some(c) = re!(r"^(next|last|this) ([a-z]+)$").captures(s) {
                let weekday = c[2].parse::<chrono::Weekday>().ok()?;
                let diff = weekday.num_days_from_monday() as i64
                    - today.weekday().num_days_from_monday() as i64;
                let days = match &c[1] {
                    "next" if diff <= 0 => diff + 7,
                    "last" if diff >= 0 => diff - 7,
                    _ => diff,
                };
                return Some(Ok(today + Duration::days(days)));
            }
            if re!(r"^\d{4}[-/]\d{1,2}[-/]\d{1,2}$").is_match(s) {
                return Some(
                    NaiveDate::parse_from_str(&s.replace('/', "-"), "%Y-%m-%d")
                        .map_err(|_| DATE.into()),
                );
            }
            let c = re!(r"^(?:([a-z]+) (\d{1,2})|(\d{1,2})(?:st|nd|rd|th)? ([a-z]+))(?:st|nd|rd|th)?(?: (\d{4}))?$").captures(s)?;
            let (m, d) = if c.get(1).is_some() {
                (&c[1], &c[2])
            } else {
                (&c[4], &c[3])
            };
            let month = m.parse::<chrono::Month>().ok()?.number_from_month();
            let year = c
                .get(5)
                .and_then(|v| v.as_str().parse().ok())
                .unwrap_or(today.year());
            return Some(
                NaiveDate::from_ymd_opt(year, month, d.parse().ok()?).ok_or_else(|| DATE.into()),
            );
        }
    };
    Some(Ok(today + Duration::days(offset)))
}

fn clock(s: &str) -> Answer<NaiveTime> {
    match s {
        "noon" => return Some(Ok(NaiveTime::from_hms_opt(12, 0, 0).unwrap())),
        "midnight" => return Some(Ok(NaiveTime::MIN)),
        _ => {}
    }
    let c = re!(r"^(\d{1,2})(?::(\d{2})(?::(\d{2}))?)? ?(am|pm)?$").captures(s)?;
    if c.get(2).is_none() && c.get(4).is_none() {
        return None;
    }
    let mut hour: u32 = c[1].parse().ok()?;
    if let Some(ampm) = c.get(4) {
        if !(1..=12).contains(&hour) {
            return Some(Err("Invalid 12-hour clock time".into()));
        }
        hour = hour % 12 + if ampm.as_str() == "pm" { 12 } else { 0 };
    }
    let field = |i| c.get(i).and_then(|v| v.as_str().parse().ok()).unwrap_or(0);
    Some(
        NaiveTime::from_hms_opt(hour, field(2), field(3))
            .ok_or_else(|| "Invalid clock time".into()),
    )
}

fn base(s: &str, now: DateTime<Utc>, zone: Zone, explicit: bool) -> Answer<Moment> {
    let current = Moment {
        utc: now,
        zone,
        timed: true,
        explicit,
    };
    if matches!(s, "now" | "time" | "current time") {
        return Some(Ok(current));
    }
    let today = current.date();
    let make = |d: Result<NaiveDate, String>, t: Option<Result<NaiveTime, String>>| {
        let timed = t.is_some();
        let wall = d?.and_time(t.unwrap_or(Ok(NaiveTime::MIN))?);
        Moment {
            utc: zone.resolve(wall)?,
            timed,
            ..current
        }
        .checked()
    };
    if let Some(d) = date(s, today) {
        return Some(make(d, None));
    }
    if let Some(t) = clock(s) {
        return Some(make(Ok(today), Some(t)));
    }
    for (i, _) in s.match_indices(' ').take(6) {
        let (left, right) = (&s[..i], s[i + 1..].trim_start_matches("at "));
        if let (Some(d), Some(t)) = (date(left, today), clock(right)) {
            return Some(make(d, Some(t)));
        }
        if let (Some(t), Some(d)) = (clock(left), date(right.trim_start_matches("on "), today)) {
            return Some(make(d, Some(t)));
        }
    }
    None
}

fn anchor(s: &str, now: DateTime<Utc>) -> Answer<Moment> {
    if let Ok(t) = DateTime::parse_from_rfc3339(s) {
        return Some(
            Moment {
                utc: t.to_utc(),
                zone: Zone::Fixed(*t.offset()),
                timed: true,
                explicit: true,
            }
            .checked(),
        );
    }
    if let Some(raw) = s
        .strip_prefix("from unix ")
        .or_else(|| s.strip_prefix("from timestamp "))
    {
        return Some(
            raw.parse()
                .ok()
                .and_then(DateTime::from_timestamp_secs)
                .ok_or_else(|| RANGE.to_string())
                .and_then(|utc| {
                    Moment {
                        utc,
                        zone: Zone::parse("utc").unwrap(),
                        timed: true,
                        explicit: true,
                    }
                    .checked()
                }),
        );
    }
    // Bound the search for multiword city and date names on long notes.
    if let Some(value) = base(s, now, Zone::Local, false) {
        return Some(value);
    }
    for (i, _) in s.match_indices(' ').rev().take(6) {
        if let Some(zone) = Zone::parse(&s[i + 1..]) {
            let left = s[..i].trim_end_matches(" in").trim_end_matches(" from");
            if let Some(value) = base(left, now, zone, true) {
                return Some(value);
            }
        }
    }
    None
}

fn moment(s: &str, now: DateTime<Utc>) -> Answer<Moment> {
    let rewritten;
    let mut rest = if let Some(c) =
        re!(r"^([0-9]+ ?(?:business days?|[a-z]+)) (before|after|from) (.+)$").captures(s)
        && &c[3] != "now"
    {
        let sign = if &c[2] == "before" { "-" } else { "+" };
        rewritten = format!("{} {sign} {}", &c[3], &c[1]);
        &rewritten
    } else if let Some(c) = re!(r"^(next|last) (week|month|quarter|year)$").captures(s) {
        let sign = if &c[1] == "last" { "-" } else { "+" };
        rewritten = format!("today {sign} 1 {}", &c[2]);
        &rewritten
    } else {
        s
    };
    let mut shifts = Vec::new();
    let delta = re!(
        r"(?:^| ?([+-]) ?| (plus|minus) )([0-9]+) ?(years?|quarters?|months?|fortnights?|weeks?|business days?|workdays?|weekdays?|days?|hours?|hrs?|h|minutes?|mins?|seconds?|secs?|s)$"
    );
    let mut value = loop {
        let (text, direction) = if let Some(raw) = rest.strip_prefix("in ") {
            (raw, Some(1))
        } else if let Some(raw) = rest.strip_suffix(" ago") {
            (raw, Some(-1))
        } else if let Some(raw) = rest.strip_suffix(" from now") {
            (raw, Some(1))
        } else {
            (rest, None)
        };
        let Some(c) = delta.captures(text) else {
            break anchor(rest, now)?;
        };
        let start = c.get(0)?.start();
        if (start == 0) != direction.is_some() {
            return None;
        }
        let unit = c.get(4)?.as_str();
        let sign = direction.unwrap_or_else(|| {
            if matches!(
                c.get(1).or(c.get(2)).map(|v| v.as_str()),
                Some("-" | "minus")
            ) {
                -1
            } else {
                1
            }
        });
        shifts.push((c[3].parse::<i64>().map(|n| n * sign), unit));
        if start == 0 {
            let timed = unit.starts_with(['h', 's']) || unit.starts_with("min");
            break anchor(if timed { "now" } else { "today" }, now)?;
        }
        rest = &text[..start];
    };
    for (count, unit) in shifts.into_iter().rev() {
        value = value.and_then(|v| v.shift(count.map_err(|_| RANGE)?, unit));
    }
    Some(value)
}

fn difference(
    a: Result<Moment, String>,
    b: Result<Moment, String>,
    unit: Option<&str>,
    absolute: bool,
) -> Result<String, String> {
    let (a, b) = (a?, b?);
    let unit = unit
        .unwrap_or(if a.timed || b.timed { "second" } else { "day" })
        .trim_end_matches('s');
    let seconds = (a.utc - b.utc).num_seconds();
    let days = (a.date() - b.date()).num_days();
    let n = match unit {
        "week" => days / 7,
        "day" => days,
        "hour" => seconds / 3600,
        "minute" => seconds / 60,
        _ => seconds,
    };
    let count = if absolute { n.abs() } else { n };
    Ok(format!(
        "{count} {unit}{}",
        if count.abs() == 1 { "" } else { "s" }
    ))
}

fn calculate(s: &str, now: DateTime<Utc>) -> Answer<String> {
    if let Some((a, b)) = s
        .strip_prefix("time difference between ")
        .and_then(|q| q.split_once(" and "))
    {
        let offset = |s: &str| {
            Zone::parse(s)
                .map(|zone| zone.at(now).offset().local_minus_utc())
                .ok_or_else(|| format!("Unknown time zone: {s}"))
        };
        return Some(offset(a).and_then(|a| {
            let minutes = (a - offset(b)?).abs() / 60;
            Ok(format!("{} h {} min", minutes / 60, minutes % 60))
        }));
    }
    if let Some(c) = re!(
        r"^(?:how many )?(weeks?|days?|hours?|minutes?|seconds?) (until|till|since|between) (.+)$"
    )
    .captures(s)
    {
        let unit = &c[1];
        let rhs = &c[3];
        let current = if unit.starts_with(['d', 'w']) {
            "today"
        } else {
            "now"
        };
        let (a, b) = match &c[2] {
            "since" => (current, rhs),
            "between" => rhs.split_once(" and ")?,
            _ => (rhs, current),
        };
        return Some(difference(
            moment(a, now)?,
            moment(b, now)?,
            Some(unit),
            &c[2] == "between",
        ));
    }
    if let Some((a, b)) = s.split_once(" - ")
        && let (Some(a), Some(b)) = (moment(a, now), moment(b, now))
    {
        return Some(difference(a, b, None, false));
    }
    let fields = re!(
        r"^(weekday|day of week|day of year|week number|week|month|year|quarter|unix timestamp|unix|timestamp|start of month|end of month|start of year|end of year|start of week|end of week)(?: (?:of |for )?(.+))?$"
    );
    if let Some(c) = fields.captures(s) {
        let field = &c[1];
        let epoch = matches!(field, "unix" | "timestamp" | "unix timestamp");
        let input = c
            .get(2)
            .map(|v| v.as_str())
            .unwrap_or(if epoch { "now" } else { "today" });
        return Some(moment(input, now)?.map(|v| {
            let d = v.date();
            match field {
                "weekday" | "day of week" => d.format("%A").to_string(),
                "day of year" => d.ordinal().to_string(),
                "week" | "week number" => d.iso_week().week().to_string(),
                "month" => d.format("%B").to_string(),
                "year" => d.year().to_string(),
                "quarter" => format!("Q{}", d.quarter()),
                "start of month" => d.with_day(1).unwrap().to_string(),
                "end of month" => {
                    (d.with_day(1).unwrap() + Months::new(1) - Duration::days(1)).to_string()
                }
                "start of year" => format!("{:04}-01-01", d.year()),
                "end of year" => format!("{:04}-12-31", d.year()),
                "start of week" => {
                    (d - Duration::days(d.weekday().num_days_from_monday().into())).to_string()
                }
                "end of week" => {
                    (d + Duration::days(6 - d.weekday().num_days_from_monday() as i64)).to_string()
                }
                _ => v.utc.timestamp().to_string(),
            }
        }));
    }
    if let Some(c) = re!(r"^(?:current )?(time|date|now) (?:in|at) (.+)$").captures(s)
        && !c[2].contains(" to ")
        && !c[2].contains(" + ")
        && !c[2].contains(" - ")
    {
        return Some(
            Zone::parse(&c[2])
                .map(|zone| {
                    Moment {
                        utc: now,
                        zone,
                        timed: &c[1] != "date",
                        explicit: true,
                    }
                    .render()
                })
                .ok_or_else(|| format!("Unknown time zone: {}", &c[2])),
        );
    }
    // Resolve the source zone before applying arithmetic to its wall clock.
    if let Some(value) = moment(s, now) {
        return Some(value.map(Moment::render));
    }
    for sep in [" to ", " in ", " -> "] {
        if let Some((left, target)) = s.rsplit_once(sep)
            && let Some(value) = moment(left, now).or_else(|| {
                let source = Zone::parse(left)?;
                Zone::parse(target)?;
                Some(Ok(Moment {
                    utc: now,
                    zone: source,
                    timed: true,
                    explicit: true,
                }))
            })
        {
            if matches!(target, "unix" | "timestamp" | "unix timestamp") {
                return Some(value.map(|v| v.utc.timestamp().to_string()));
            }
            return Some(value.and_then(|v| {
                let zone =
                    Zone::parse(target).ok_or_else(|| format!("Unknown time zone: {target}"))?;
                Ok(Moment {
                    zone,
                    timed: true,
                    explicit: true,
                    ..v
                }
                .render())
            }));
        }
    }
    None
}

/// Return None for expressions belonging to other calculator modules.
pub fn evaluate(expr: &str) -> Option<Result<String, String>> {
    let s = expr
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace(", ", " ");
    calculate(s.trim_end_matches('?'), Utc::now())
}

#[cfg(test)]
mod tests;
