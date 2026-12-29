# pll

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

Trouve les diviseurs de la PLL d'un microcontrôleur à la compilation, avec une arithmétique
exacte.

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

Presque tous les microcontrôleurs produisent leurs horloges ainsi : ils divisent un quartz par
`m`, le multiplient par `n`, puis divisent à nouveau le résultat pour chaque sortie. Chaque
étape a des limites, et la recherche de nombres qui donnent 168 MHz et aussi 48 MHz pour l'USB
se fait à la main, avec un tableur ou avec le programme du fabricant. Avec `pll`, vous écrivez
les fréquences, et si elles ne sont pas possibles, le programme ne compile pas :

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

Il n'a aucune dépendance, n'a pas besoin de `std` et n'ajoute à votre firmware que les nombres.

## Utilisation

```sh
cargo add pll
```

Les limites se trouvent dans le manuel de votre puce. Il y a des exemples pour le
[STM32F407](../examples/stm32f407.rs) et le [RP2040](../examples/rp2040.rs).

| Pour demander | Utilisez |
|---|---|
| Exactement une fréquence | `Output::exact(48 * MHZ, …)` |
| La plus proche, avec une erreur d'au plus 100 parties par million | `Output::within(12_288_000, 100, …)` |
| La plus haute qui ne dépasse pas une limite | `Output::at_most(170 * MHZ, …)` |

| Si la sortie peut être divisée par | Utilisez |
|---|---|
| N'importe quel nombre de 2 à 15 | `Dividers::all(2..=15)` |
| Seulement des nombres pairs | `Dividers::even(2..=128)` |
| Seulement certains | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` contient la fréquence de chaque sortie. `solve` fait la même chose que
`require`, mais renvoie un `Result`, pour les cas où le quartz n'est connu qu'à l'exécution.

## Laquelle il choisit

S'il y en a plusieurs, la première sortie est aussi proche que possible de ce que vous avez
demandé ; puis la deuxième, et ainsi de suite. Si elles sont encore à égalité, il choisit la
référence la plus haute, puis l'oscillateur le plus haut, car les deux réduisent la gigue. Un
oscillateur plus bas consomme moins : pour l'obtenir, abaissez le maximum de `vco`.

## Avant de l'utiliser

- **Il ne connaît aucune puce et n'écrit aucun registre.** Les limites sont les vôtres, et
  certaines puces en ont d'autres : par exemple, un maximum qui dépend de la tension.
- **`n` doit être un nombre entier.** Il n'utilise pas la partie fractionnaire qu'ont
  certaines PLL.
- **Il essaie les combinaisons une par une.** Si la première sortie est exacte, comme dans
  l'exemple, cela ajoute moins de 0,02 s à la compilation. Le cas le plus lent mesuré, trois
  sorties d'un STM32H7 qui ne sont pas exactes avec 128 diviseurs chacune, ajoute 1,9 s.
- Si la bibliothèque de votre puce trouve déjà les nombres, comme le fait `stm32f4xx-hal`, vous
  n'avez pas besoin de celle-ci.

## Comment il est testé

- Il donne le même résultat que l'essai de toutes les combinaisons en Python avec des
  fractions exactes, dans 746 cas : le STM32F407 avec cinq quartz, le RP2040, le STM32H7 pour
  l'audio, et 700 au hasard.
- Il donne les réglages que ST et Raspberry Pi publient pour leurs cartes, ou des réglages
  équivalents avec une référence plus haute.
- Il ne divise jamais avant de multiplier. C'est ce qui avait fait que
  [160 MHz ressemblait à 159 999 936 Hz](https://github.com/embassy-rs/embassy/issues/3408), et
  c'est l'un des tests.
- Les nombres comptant jusqu'à 64 bits ne débordent pas.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/pll/discussions) pour
vos questions.

## Licence

[pll](https://github.com/fernandodilland/pll) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
