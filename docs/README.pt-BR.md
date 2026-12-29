# pll

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

Encontra os divisores do PLL de um microcontrolador em tempo de compilação, com aritmética
exata.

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

Quase todo microcontrolador gera seus clocks assim: divide um cristal por `m`, multiplica por
`n` e divide o resultado de novo para cada saída. Cada passo tem limites, e encontrar números
que deem 168 MHz e também 48 MHz para o USB é feito à mão, com uma planilha ou com o programa
do fabricante. Com o `pll` você escreve as frequências, e se elas não forem possíveis, o
programa não compila:

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

Não tem dependências, não precisa de `std` e não acrescenta ao seu firmware nada além dos
números.

## Uso

```sh
cargo add pll
```

Os limites estão no manual do seu chip. Há exemplos para o
[STM32F407](../examples/stm32f407.rs) e o [RP2040](../examples/rp2040.rs).

| Para pedir | Use |
|---|---|
| Exatamente uma frequência | `Output::exact(48 * MHZ, …)` |
| A mais próxima, com um erro de até 100 partes por milhão | `Output::within(12_288_000, 100, …)` |
| A mais alta que não passe de um limite | `Output::at_most(170 * MHZ, …)` |

| Se a saída pode ser dividida por | Use |
|---|---|
| Qualquer número de 2 a 15 | `Dividers::all(2..=15)` |
| Só números pares | `Dividers::even(2..=128)` |
| Só alguns | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` tem a frequência de cada saída. `solve` faz o mesmo que `require`, mas devolve
um `Result`, para quando o cristal só é conhecido em tempo de execução.

## Qual ele escolhe

Se houver várias opções, a primeira saída fica o mais perto possível do que você pediu; depois
a segunda, e assim por diante. Se ainda empatarem, ele escolhe a referência mais alta, e
depois o oscilador mais alto, porque os dois reduzem o jitter. Um oscilador mais baixo
consome menos energia: para obtê-lo, reduza o máximo de `vco`.

## Antes de usar

- **Ele não conhece nenhum chip nem escreve em nenhum registrador.** Os limites são seus, e
  alguns chips têm outros: por exemplo, um máximo que depende da tensão.
- **`n` tem que ser um número inteiro.** Ele não usa a parte fracionária que alguns PLLs têm.
- **Ele testa as combinações uma a uma.** Se a primeira saída é exata, como no exemplo, isso
  acrescenta menos de 0,02 s à compilação. O caso mais lento que foi medido, três saídas de
  um STM32H7 que não são exatas, com 128 divisores cada, acrescenta 1,9 s.
- Se a biblioteca do seu chip já encontra os números, como faz a `stm32f4xx-hal`, você não
  precisa desta.

## Como é testado

- Dá o mesmo que testar todas as combinações em Python com frações exatas, em 746 casos:
  o STM32F407 com cinco cristais, o RP2040, o STM32H7 para áudio e 700 ao acaso.
- Dá as configurações que a ST e a Raspberry Pi publicam para suas placas, ou equivalentes
  com uma referência mais alta.
- Nunca divide antes de multiplicar. Foi isso que fez
  [160 MHz parecerem 159.999.936 Hz](https://github.com/embassy-rs/embassy/issues/3408), e
  é um dos testes.
- Números de até 64 bits não estouram.

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/pll/discussions) para
perguntas.

## Licença

O [pll](https://github.com/fernandodilland/pll) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
