# Kalk

A native Rust calculator notebook for macOS, Windows and Linux. Write one expression per line and click an answer to copy it. Changing a variable recalculates the lines below it.

## Install

Download Kalk from [GitHub Releases](https://github.com/almahari/kalk/releases/latest). No Rust installation is needed for these builds.

| Platform | Download | Install |
| --- | --- | --- |
| macOS, Apple Silicon and Intel | [Universal DMG](https://github.com/almahari/kalk/releases/latest/download/Kalk-macOS-universal.dmg) | Open the disk image and drag Kalk to Applications. |
| Windows x64 | [Setup.exe](https://github.com/almahari/kalk/releases/latest/download/Kalk-Windows-x64-Setup.exe) | Run the per-user installer and open Kalk from Start. |
| Ubuntu 22.04+ and compatible Debian systems, amd64 | [Debian package](https://github.com/almahari/kalk/releases/latest/download/Kalk-Linux-amd64.deb) | From Downloads run `sudo apt install ./Kalk-Linux-amd64.deb`. |
| Other Linux x86-64 with compatible glibc and graphics libraries | [Portable archive](https://github.com/almahari/kalk/releases/latest/download/Kalk-Linux-x86_64.tar.gz) | Extract with `tar xzf Kalk-Linux-x86_64.tar.gz` and run `./kalk`. |

The Mac build is ad hoc signed and has no Apple notarization. The Windows installer is unsigned. Your system may warn about an unknown publisher or block launch. Each release includes SHA-256 checksums for download verification.

## Build from source

Install stable Rust with Cargo. On Ubuntu install build-essential, pkg-config, libxkbcommon-dev, libwayland-dev and libgl1-mesa-dev. Use a graphical session with OpenGL support.

```sh
cargo run --locked -p kalk
```

Build an optimized executable with `cargo build --release --locked -p kalk`. Find it in `target/release/kalk` or `target/release/kalk.exe`. The [CI workflow](.github/workflows/desktop.yml) tests the workspace and packages builds for all three operating systems.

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

Kalk highlights headings, keywords and variables in light and dark themes. Write natural percentages, convert measurements and currencies, calculate dates and check world clocks. Define custom units and reusable formulas in Settings.

### CSV tables

Paste this into a notebook. Row 1 is the first data row. Change a cell to recalculate both areas and the total.

```text
#table1
width,height
12,34
56,25
#endtable

area = table1[1].width * table1[1].height
i = 2
second = table1[i].width * table1[i].height
area + second
```

The two areas are 408 and 1400. Their sum is 1808. Use numeric cells for arithmetic and single-word column names. Multiple tables can share a notebook.

### Reference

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
