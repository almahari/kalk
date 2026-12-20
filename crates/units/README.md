# kalk-units

`Units::new(cache_dir)` loads local exchange rates. Call `configure(definitions, online)` to replace custom units and control background checks. `evaluate(expr)` returns `None` for plain arithmetic and unrecognized input, `Some(Err(message))` for invalid recognized quantities and `Some(Ok(text))` on success. `rate_status()` reports the rate count, source date, source and update state.

## Expressions

Start with a number, a parenthesized expression or a currency symbol. Use `in`, `to`, `as`, `->` or `→` for the final conversion. Prefer `to` when inches are involved.

| Input | Result |
| --- | --- |
| `10 km in mi` | 6.21371192237 mi |
| `5 ft 10 in to cm` | 177.8 cm |
| `(2 m + 30 cm) * 3` | 6.9 m |
| `1h 30min in min` | 90 min |
| `1 km / 2 m` | 500 |
| `2 kg * 3 m/s² to N` | 6 N |
| `1 m^3 to L` | 1000 L |
| `1 GiB in MB` | 1073.741824 MB |
| `32 F in C` | 0 °C |
| `10 USD/kg * 2 kg to USD` | 20 USD |

Numbers support decimals and scientific notation. A number and its unit bind together before multiplication and division. Use parentheses for compound denominators. Unit powers accept integer exponents from −12 through 12, including shorthand `m2`, `m3`, `m²` and `m³`. Addition and subtraction convert the right quantity to the left unit. Use kelvin for compound temperature units. For temperature differences, convert both absolute readings to the same scale before subtracting and interpret the result as a difference on that scale.

The [catalog](src/catalog.rs) lists all physical factors and spellings. Symbols are case-sensitive. Categories include distance, area, volume, mass, duration, angle, temperature, speed, frequency, force, pressure, energy, power, current, charge, voltage, resistance and data. Compound units can express further quantities such as density and throughput.

### Custom definitions

Pass newline-separated definitions to `configure`. Each can reference earlier lines.

```text
unit box = 12 kg
unit pallet = 10 box
unit commute = 7.5 km
```

Then `2 pallet + 1 box to kg` yields `252 kg`. Names start with a letter and can contain letters, digits and underscores. Choose names distinct from existing units and currency codes. Definitions require a positive physical scale. Currency, scalar and offset temperature definitions are rejected. A malformed set preserves the previous catalog. An empty set clears custom units.

## Conventions and data sources

Physical factors are constants in the catalog using SI and customary definitions. Reference tables include [NIST SP 811, Appendix B](https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors) and [NIST binary prefixes](https://physics.nist.gov/cuu/Units/binary.html). A year is 365.25 days. Gallons, cups and cooking measures use US liquid measures. Use `impGal` for imperial gallons. A ton is a US short ton. A tonne is 1000 kg. Calories use 4.184 J, horsepower is mechanical, and BTU uses the International Table value. A byte is eight bits. KB and MB are decimal, KiB and MiB binary.

The [bundled snapshot](src/usd.json) comes from [Fawaz Ahmed’s currency API](https://github.com/fawazahmed0/exchange-api) under CC0-1.0. Its 340 codes dated 2026-12-19 include fiat currencies, cryptoassets, metals and historic codes. Each quote gives units per USD. Conversions divide by the source quote and multiply by the destination quote using one snapshot per expression. Use uppercase codes to avoid collisions with units and math constants. Examples include `100 USD to BHD`, `0.5 BTC in ETH`, `$50 + €20` and `1 USD to 1INCH`. Prefixes $ € £ ¥ ₹ ₿ mean USD EUR GBP JPY INR BTC respectively.

Online checks are off by default. Enabling starts a background check immediately and repeats hourly. The feed publishes dated reference rates, so hourly checks may return unchanged data. Prices are indicative and may be stale. Calculations use floating point and round for display.

Only the whole USD table is requested over HTTPS from [jsDelivr](https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/v1/currencies/usd.json) with a [Cloudflare fallback](https://latest.currency-api.pages.dev/v1/currencies/usd.json). Expressions and definitions stay local. Each request has a 12-second timeout and 256 KiB response limit. Disabling or dropping the evaluator cancels future checks and discards pending responses. A request already underway can finish.

Validated updates replace `rates-usd.json` in the supplied cache directory via a temporary file. On startup a valid cache at least as recent as the bundled data takes precedence. Failed downloads preserve the last usable snapshot. A cache write failure leaves refreshed rates available in memory.

## Tests

Run `cargo test -p kalk-units` for offline tests. Run `cargo test -p kalk-units -- --include-ignored` to include the HTTPS refresh and cache smoke test.
