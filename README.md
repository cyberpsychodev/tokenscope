# TokenScope

**How much would a better cache hit rate save next month?** Compare LLM costs with editable rate cards, cache scenarios and monthly budget projections.

[![Rust checks](https://github.com/cyberpsychodev/tokenscope/actions/workflows/ci.yml/badge.svg)](https://github.com/cyberpsychodev/tokenscope/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/cyberpsychodev/tokenscope)](https://github.com/cyberpsychodev/tokenscope/releases/latest)
[![MIT](https://img.shields.io/badge/license-MIT-88d4f2)](LICENSE)

**[Download Windows x64](https://github.com/cyberpsychodev/tokenscope/releases/latest/download/tokenscope-windows-x64.zip)** · [Releases](https://github.com/cyberpsychodev/tokenscope/releases) · [Türkçe](README.tr.md)

![Estimate inference spend with the bundled sample](docs/preview.png)

## Compare · v0.2.2

Choose two rate cards in **Compare**. Click a category card to isolate it, star the rows you care about and export a filtered CSV or Markdown report. Bars show magnitude within a row. The right column shows B minus A and percentage change relative to the absolute value of A.

![Compare](docs/compare.png)

[30 measures and 20 comparison functions](docs/checks.md) · Run `cargo test --locked` to verify.

    tokenscope-cli --compare examples/plan.json 1 2

Add a metric number and ceiling for CI. The command fails when B exceeds the ceiling or is undefined. All indices start at 1.


## First run

Extract the ZIP and launch **tokenscope.exe**. The desktop app uses Rust, egui and OpenGL. The Windows build is portable and unsigned.

Drag **Cached input share** from 65% down to zero. In the included example, Nova Small goes from $249.84 to $334.08 over 30 days. All model names and prices are fictional.

Click a number to type a new value or drag to adjust it. Edit model names and rates directly. **Save plan** exports inputs and results together. To compare a different set of models, edit the `rates` array in the example JSON, then reload the file. Supports 1–12 cards.

[View sample file](examples/plan.json) · [Report a problem](https://github.com/cyberpsychodev/tokenscope/issues/new)

## CLI

The ZIP contains a separate **tokenscope-cli.exe**. In PowerShell, prefix the program name with `.\`. From the extracted folder, use the sample in `examples`.

```sh
tokenscope-cli examples/plan.json > estimate.json
```

## How to interpret results

All prices are USD per million tokens. Multiply 30 × daily requests by the per-call cost. Input is split between cached and uncached rates, then output is added. This assumes constant traffic and excludes taxes, tier discounts, storage, retries and cache writes.

## Build from source

Install [stable Rust](https://rustup.rs/) and your platform's C++ build tools. The CLI can be built without the desktop dependencies.

```sh
git clone https://github.com/cyberpsychodev/tokenscope.git
cd tokenscope
cargo run --locked
cargo run --locked --no-default-features --bin tokenscope-cli -- examples/plan.json
cargo test --locked
```

## Container

```sh
docker run --rm ghcr.io/cyberpsychodev/tokenscope:v0.2.2
```

The image runs the CLI on the bundled sample. Mount files read-only and pass the in-container path to analyze your own data.

## Contributing

Include your OS, version and a small, sanitized reproduction when reporting a bug. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before opening a pull request.

[MIT license](LICENSE) · Built by [cyberpsychodev](https://github.com/cyberpsychodev)

## v0.2.0 · Forecast · Rate studio

Use the desktop tabs or launch directly with [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. Simulate changes in traffic
2. Apply overhead or tax
3. Project 360-day spend
4. Calculate cost per 1,000 calls
5. Compare cache savings
6. Calculate daily budget capacity
7. Export forecasts as TSV
8. Snapshot and restore a plan in memory
9. Add, clone and remove rate cards
10. Filter out unaffordable cards
