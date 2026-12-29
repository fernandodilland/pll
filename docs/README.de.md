# pll

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

Findet die Teiler der PLL eines Mikrocontrollers beim Kompilieren, mit exakter Arithmetik.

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

Fast jeder Mikrocontroller erzeugt seine Takte so: Er teilt einen Quarz durch `m`,
multipliziert ihn mit `n` und teilt das Ergebnis für jeden Ausgang noch einmal. Jeder Schritt
hat Grenzen, und Zahlen zu finden, die 168 MHz und auch 48 MHz für USB ergeben, macht man von
Hand, mit einer Tabellenkalkulation oder mit dem Programm des Herstellers. Mit `pll` schreibst
du die Frequenzen hin, und wenn sie nicht möglich sind, kompiliert das Programm nicht:

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

Es hat keine Abhängigkeiten, braucht kein `std` und fügt deiner Firmware nichts als die Zahlen
hinzu.

## Verwendung

```sh
cargo add pll
```

Die Grenzen stehen im Handbuch deines Chips. Es gibt Beispiele für den
[STM32F407](../examples/stm32f407.rs) und den [RP2040](../examples/rp2040.rs).

| Um Folgendes zu verlangen | Nimm |
|---|---|
| Genau eine Frequenz | `Output::exact(48 * MHZ, …)` |
| Die nächstgelegene, mit einem Fehler von bis zu 100 Teilen pro Million | `Output::within(12_288_000, 100, …)` |
| Die höchste, die nicht über einer Grenze liegt | `Output::at_most(170 * MHZ, …)` |

| Wenn sich der Ausgang teilen lässt durch | Nimm |
|---|---|
| Jede Zahl von 2 bis 15 | `Dividers::all(2..=15)` |
| Nur gerade Zahlen | `Dividers::even(2..=128)` |
| Nur einige | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` enthält die Frequenz jedes Ausgangs. `solve` tut dasselbe wie `require`, gibt
aber ein `Result` zurück, für den Fall, dass der Quarz erst zur Laufzeit bekannt ist.

## Welche Lösung es wählt

Gibt es mehrere, liegt der erste Ausgang so nah wie möglich an dem, was du verlangt hast, dann
der zweite und so weiter. Sind sie dann noch gleich, wählt es die höchste Referenz und danach
den höchsten Oszillator, weil beides den Jitter verringert. Ein niedrigerer Oszillator braucht
weniger Strom: Um ihn zu bekommen, senke das Maximum von `vco`.

## Bevor du es verwendest

- **Es kennt keinen Chip und schreibt kein Register.** Die Grenzen gibst du vor, und manche
  Chips haben weitere: zum Beispiel ein Maximum, das von der Spannung abhängt.
- **`n` muss eine ganze Zahl sein.** Den gebrochenen Anteil, den manche PLLs haben, verwendet
  es nicht.
- **Es probiert die Kombinationen eine nach der anderen aus.** Ist der erste Ausgang exakt,
  wie im Beispiel, verlängert das die Kompilierung um weniger als 0,02 s. Der langsamste
  gemessene Fall, drei nicht exakte Ausgänge eines STM32H7 mit je 128 Teilern, braucht 1,9 s
  zusätzlich.
- Wenn die Bibliothek für deinen Chip die Zahlen schon findet, wie `stm32f4xx-hal`, brauchst
  du diese hier nicht.

## Wie es getestet wird

- Es liefert dasselbe wie das Ausprobieren jeder Kombination in Python mit exakten Brüchen, in
  746 Fällen: der STM32F407 mit fünf Quarzen, der RP2040, der STM32H7 für Audio und 700
  zufällige.
- Es liefert die Einstellungen, die ST und Raspberry Pi für ihre Boards veröffentlichen, oder
  gleichwertige mit einer höheren Referenz.
- Es teilt nie, bevor es multipliziert. Genau das ließ
  [160 MHz wie 159.999.936 Hz aussehen](https://github.com/embassy-rs/embassy/issues/3408),
  und das ist einer der Tests.
- Zahlen mit bis zu 64 Bits laufen nicht über.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/pll/discussions) für
Fragen.

## Lizenz

[pll](https://github.com/fernandodilland/pll) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
