# kalk-calendar

Call `kalk_calendar::evaluate(expr)` with one expression. It returns
`Some(Ok(text))` for a result, `Some(Err(message))` for a recognized error,
and `None` when the engine should try another module. It reads the system
clock once per expression. Time zone data comes from the bundled chrono-tz
database and works offline.

## Dates and clocks

Input is case-insensitive. The default zone is the computer's local zone.
Dates display as YYYY-MM-DD and times use the 24-hour clock with seconds.

| Try | Meaning |
| --- | --- |
| `today + 3 days` | Three calendar days from today |
| `now - 45 min` | The local date and time 45 minutes ago |
| `in 2 weeks`, `3 days ago`, `2 hours from now` | Relative dates or clocks |
| `yesterday`, `tomorrow`, `day after tomorrow`, `day before yesterday` | Relative days |
| `next Friday`, `last Mon`, `this Wednesday` | Strictly future, strictly past, or in the Monday-based current week |
| `next month`, `last year` | Shift today by one week, month, quarter or year |
| `2024-02-29`, `2024/02/29`, `Feb 29, 2024`, `29th February 2024` | Year-first numeric dates or English month names. Named dates default to this year |
| `tomorrow at 9:30 am`, `noon on 2026-06-10`, `23:15:30`, `midnight` | Combine a date and time or use today's date |
| `2024-01-31 + 1 month - 1 day` | Apply shifts left to right, giving 2024-02-28 |
| `3 business days before 4 March 2024` | Skip Saturdays and Sundays, giving 2024-02-28 |

Use whole numbers with `+`, `-`, `plus`, `minus`, `before`, `after` or `from`.
Units include years, quarters, months, fortnights, weeks, days, business days
(also weekdays or workdays), hours (h, hr), minutes (min) and seconds (s, sec).
Business days ignore public holidays. Month-based shifts clamp to the last
valid day of the destination month. Days and larger units preserve wall time.
Hours and smaller units measure elapsed time, so 24 hours can differ from a day
when daylight saving changes.

## Worldwide time zones

| Try | Result or behavior |
| --- | --- |
| `time in Tokyo`, `date in Auckland` | Current time or date at the destination |
| `time difference between Tokyo and Delhi` | Current absolute offset difference, 3 h 30 min |
| `9am NYC to London` | Use today's date in New York |
| `2024-07-01 9 AM in San Francisco to Mumbai` | 2024-07-01 21:30:00 Asia/Kolkata (+05:30) |
| `2024-01-01 00:00 UTC -> Asia/Kathmandu` | 2024-01-01 05:45:00 Asia/Kathmandu (+05:45) |
| `2024-01-01T01:30:00+02:00 to UTC` | Convert an RFC 3339 instant |
| `3pm London in local` | Convert London time to the computer's zone |
| `9pm to UTC` | Convert a local clock reading to UTC |

Use IANA identifiers such as `America/New_York`, their city names with spaces
or underscores, or aliases such as NYC, LA, SF, Beijing, Manama and Cape Town.
Use full identifiers to disambiguate names. A single zone following a clock
sets its source, including `9am in London`. Use `to` for a destination.

Abbreviations select regions and follow seasonal changes. EST/EDT/ET mean
New York, CST/CDT/CT mean Chicago, MST/MDT/MT mean Denver, PST/PDT/PT mean
Los Angeles, BST means London, CET/CEST mean Berlin and IST means India.
Use UTC, GMT, UTC+05:30 or GMT-0800 for fixed offsets. A skipped or repeated
wall time returns an error. Supply an explicit offset to select an instant.

## Differences and date fields

- `2024-03-01 - 2024-02-28` gives `2 days`. Subtracting clocks gives signed seconds.
- `days until 2030-01-01`, `weeks since 2020-01-01`, `how many hours between 9am and noon?` use whole units. Between gives an absolute difference. Weeks and days compare calendar dates. Hours, minutes and seconds compare instants.
- `weekday of 2024-02-29`, `day of year today`, `week number for 2021-01-01`, `month tomorrow`, `quarter today`, `year today` return individual fields. Weeks follow ISO numbering.
- `start of week`, `end of month 2024-02-10`, `start of year tomorrow` return boundary dates. Omit the date to use today.
- `unix timestamp`, `1970-01-01 UTC to unix`, `from unix 1700000000` use Unix seconds. Reverse conversion displays UTC.

Run `cargo test -p kalk-calendar` from the workspace.
