# pll

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

Finds the dividers of a microcontroller's PLL at compile time, with exact arithmetic.

```rust
use pll::{Dividers, MHZ, Output, Pll, Settings};

const STM32F407: Pll = Pll {
    input: 25 * MHZ,
    m: 2..=63,
    reference: MHZ..=2 * MHZ,
    n: 50..=432,
    vco: 100 * MHZ..=432 * MHZ,
};

const CLOCK: Settings<2> = STM32F407.require(&[
    Output::exact(168 * MHZ, Dividers::only(&[2, 4, 6, 8])),
    Output::exact(48 * MHZ, Dividers::all(2..=15)),
]);

assert_eq!((CLOCK.m, CLOCK.n, CLOCK.dividers), (25, 336, [2, 7]));
```

Nearly every microcontroller makes its clocks this way: it divides a crystal by `m`,
multiplies it by `n`, and divides the result again for each output. Each step has limits, and
finding numbers that give 168 MHz and also 48 MHz for USB is done by hand, with a spreadsheet
or with the program of the manufacturer. With `pll` you write the frequencies, and if they
are not possible, the program does not compile:

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

It has no dependencies, does not need `std` and adds nothing to your firmware but the
numbers.

## Usage

```sh
cargo add pll
```

The limits are in the manual of your chip. There are examples for the
[STM32F407](examples/stm32f407.rs) and the [RP2040](examples/rp2040.rs).

| To ask for | Use |
|---|---|
| Exactly a frequency | `Output::exact(48 * MHZ, …)` |
| The closest one, with an error of up to 100 parts per million | `Output::within(12_288_000, 100, …)` |
| The highest one that is not above a limit | `Output::at_most(170 * MHZ, …)` |

| If the output can be divided by | Use |
|---|---|
| Any number from 2 to 15 | `Dividers::all(2..=15)` |
| Only even numbers | `Dividers::even(2..=128)` |
| Only some | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` has the frequency of each output. `solve` does the same as `require`, but
returns a `Result`, for when the crystal is only known at run time.

## Which one it chooses

If there are several, the first output is as close as possible to what you asked for; then the
second one, and so on. If they are still the same, it chooses the highest reference, and then
the highest oscillator, because both reduce the jitter. A lower oscillator uses less power: to
get it, lower the maximum of `vco`.

## Before you use it

- **It does not know any chip nor write any register.** The limits are yours, and some chips
  have more: for example, a maximum that depends on the voltage.
- **`n` has to be a whole number.** It does not use the fractional part that some PLLs have.
- **It tries the combinations one by one.** If the first output is exact, as in
  the example, that adds less than 0.02 s to the compilation. The slowest case that was
  measured, three outputs of an STM32H7 that are not exact with 128 dividers each, adds 1.9 s.
- If the library for your chip already finds the numbers, as `stm32f4xx-hal` does, you do not
  need this one.

## How it is tested

- It gives the same as trying every combination in Python with exact fractions, in 746 cases:
  the STM32F407 with five crystals, the RP2040, the STM32H7 for audio, and 700 at random.
- It gives the settings that ST and Raspberry Pi publish for their boards, or equivalent ones
  with a higher reference.
- It never divides before it multiplies. That is what made
  [160 MHz look like 159,999,936 Hz](https://github.com/embassy-rs/embassy/issues/3408), and
  is one of the tests.
- Numbers of up to 64 bits do not overflow.

## Minimum supported Rust version

Rust 1.88. The crate has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/pll/discussions) for questions.

## License

[pll](https://github.com/fernandodilland/pll) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
