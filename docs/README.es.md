# pll

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

Encuentra los divisores del PLL de un microcontrolador al compilar, con cuentas exactas.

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

Casi cualquier microcontrolador saca así sus relojes: divide un cristal entre `m`, lo
multiplica por `n` y vuelve a dividir el resultado para cada salida. Cada paso tiene límites, y
encontrar números que den 168 MHz y también 48 MHz para USB se hace a mano, con una hoja de
cálculo o con el programa del fabricante. Con `pll` escribes las frecuencias, y si no son
posibles, el programa no compila:

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

No tiene dependencias, no necesita `std` y a tu firmware solo le agrega los números.

## Uso

```sh
cargo add pll
```

Los límites están en el manual de tu chip. Hay ejemplos para el
[STM32F407](../examples/stm32f407.rs) y el [RP2040](../examples/rp2040.rs).

| Para pedir | Usa |
|---|---|
| Exactamente una frecuencia | `Output::exact(48 * MHZ, …)` |
| La más cercana, con un error de hasta 100 partes por millón | `Output::within(12_288_000, 100, …)` |
| La más alta que no pase de un límite | `Output::at_most(170 * MHZ, …)` |

| Si la salida se puede dividir entre | Usa |
|---|---|
| Cualquier número de 2 a 15 | `Dividers::all(2..=15)` |
| Solo números pares | `Dividers::even(2..=128)` |
| Solo algunos | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` trae la frecuencia de cada salida. `solve` hace lo mismo que `require`, pero
devuelve un `Result`, para cuando el cristal solo se conoce al correr.

## Cuál elige

Si hay varias, la primera salida queda lo más cerca posible de lo que pediste; luego la
segunda, y así. Si siguen iguales, elige la referencia más alta y después el oscilador más
alto, porque ambos reducen la fluctuación (*jitter*). Un oscilador más bajo gasta menos: para
tenerlo, baja el máximo de `vco`.

## Antes de usarla

- **No conoce ningún chip ni escribe registros.** Los límites los pones tú, y algunos chips
  tienen más: por ejemplo, un máximo que depende del voltaje.
- **`n` tiene que ser entero.** No usa la parte fraccionaria que tienen algunos PLL.
- **Prueba las combinaciones una por una.** Si la primera salida es exacta, como en
  el ejemplo, eso agrega menos de 0.02 s a la compilación. El caso más lento que se midió,
  tres salidas no exactas de un STM32H7 con 128 divisores cada una, agrega 1.9 s.
- Si la biblioteca de tu chip ya encuentra los números, como `stm32f4xx-hal`, no necesitas
  esta.

## Cómo se prueba

- Da lo mismo que probar cada combinación en Python con fracciones exactas, en 746 casos: el
  STM32F407 con cinco cristales, el RP2040, el STM32H7 para audio, y 700 al azar.
- Da los valores que ST y Raspberry Pi publican para sus tarjetas, u otros equivalentes con una
  referencia más alta.
- Nunca divide antes de multiplicar. Eso es lo que hizo que
  [160 MHz parecieran 159,999,936 Hz](https://github.com/embassy-rs/embassy/issues/3408), y es
  una de las pruebas.
- Los números de hasta 64 bits no se desbordan.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/pll/discussions) para las preguntas.

## Licencia

[pll](https://github.com/fernandodilland/pll) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
