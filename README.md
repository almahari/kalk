# Kalk

A native Rust calculator notebook for macOS, Windows and Linux. Write one expression per line and click an answer to copy it. Changing a variable recalculates the lines below it.

## Run

Install stable Rust with Cargo. On Ubuntu install build-essential, pkg-config, libxkbcommon-dev, libwayland-dev and libgl1-mesa-dev. Use a graphical session with OpenGL support.

```sh
cargo run --locked -p kalk
```

Build an optimized executable with `cargo build --release --locked -p kalk`. Find it in `target/release/kalk` or `target/release/kalk.exe`. The [CI workflow](.github/workflows/desktop.yml) builds standalone binaries on all three operating systems. Packaging and signing are separate release steps.

## Try a notebook

```text
# Estimate
hours worked = 24
hourly rate = 85
subtotal = hours worked * hourly rate
20% of subtotal
subtotal + ans

10 km in mi
100 USD to EUR
today + 3 days
time in Tokyo
```

Use Command on macOS or Ctrl elsewhere with T for a tab, O to open, S to save, Shift+S to save as, W to close or comma for settings. Kalk stores the session locally, including notebook contents. Save explicitly to update a file.

## Feature guide

Based on the [Parsify feature overview](https://parsify.app/), Kalk includes live answers, variables, natural percentages, measurements, currency conversion, dates, world clocks and appearance settings. The interface is English. Extensions are shareable formula and unit definitions with their own syntax. Kalk does not load Parsify plugins.

- [Math, history and formulas](crates/engine/README.md) including [example definitions](crates/engine/examples/definitions.txt). History aggregates use scalar values.
- [Units and rates](crates/units/README.md). Offline rates are bundled. Optional hourly checks download the full table and may return the same dated rates.
- [Calendar and time zones](crates/calendar/README.md). Business days exclude weekends only.

## Check the workspace

```sh
cargo test --workspace --locked
cargo test -p kalk-units -- --include-ignored
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The second command includes a live HTTPS test.
