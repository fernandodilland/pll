# pll

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

在编译时用精确算术求出微控制器 PLL 的分频系数。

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

几乎所有微控制器都是这样产生时钟的：先把晶振频率除以 `m`，再乘以 `n`，然后为每个输出再分频一次。每一步都有限制，要找出既能得到 168 MHz、又能得到 USB 所需 48 MHz 的数值，通常得手工完成，借助电子表格或厂商的程序。使用 `pll`，你只需写出频率，如果这些频率无法实现，程序就无法通过编译：

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

它没有任何依赖，不需要 `std`，除了这些数值之外不会给你的固件增加任何东西。

## 用法

```sh
cargo add pll
```

这些限制见你所用芯片的手册。提供了 [STM32F407](../examples/stm32f407.rs) 和 [RP2040](../examples/rp2040.rs) 的示例。

| 需求 | 使用 |
|---|---|
| 精确等于某个频率 | `Output::exact(48 * MHZ, …)` |
| 最接近的频率，误差不超过百万分之 100 | `Output::within(12_288_000, 100, …)` |
| 不超过某个上限的最高频率 | `Output::at_most(170 * MHZ, …)` |

| 输出可用的分频值 | 使用 |
|---|---|
| 2 到 15 之间的任意数 | `Dividers::all(2..=15)` |
| 仅偶数 | `Dividers::even(2..=128)` |
| 仅某些值 | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` 保存每个输出的频率。`solve` 的功能与 `require` 相同，但返回 `Result`，适用于晶振频率到运行时才知道的情况。

## 它如何选择

如果有多组解，首先让第一个输出尽可能接近你的要求；然后是第二个，依此类推。如果仍然相同，则选择最高的参考频率，其次是最高的振荡器频率，因为两者都能减小抖动。较低的振荡器频率功耗更小：若要如此，请调低 `vco` 的最大值。

## 使用之前

- **它不了解任何芯片，也不写任何寄存器。** 限制由你提供，而有些芯片还有更多限制：例如取决于电压的最大值。
- **`n` 必须是整数。** 它不使用某些 PLL 具备的小数部分。
- **它逐一尝试各种组合。** 如果第一个输出是精确的（如示例所示），编译时间增加不到 0.02 s。实测最慢的情况是 STM32H7 的三个无法精确实现、各有 128 个分频值的输出，增加了 1.9 s。
- 如果你所用芯片的库已经能求出这些数值（如 `stm32f4xx-hal`），就不需要本库。

## 它是如何测试的

- 在 746 个用例中，它给出的结果与在 Python 中用精确分数尝试所有组合的结果相同：使用五种晶振的 STM32F407、RP2040、用于音频的 STM32H7，以及 700 个随机用例。
- 它给出的设置与 ST 和 Raspberry Pi 为其开发板公布的设置相同，或者是参考频率更高的等效设置。
- 它从不先除后乘。正是这种做法让 [160 MHz 看起来像 159,999,936 Hz](https://github.com/embassy-rs/embassy/issues/3408)，这也是测试用例之一。
- 不超过 64 位的数不会溢出。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/pll/discussions) 提问。

## 许可证

[pll](https://github.com/fernandodilland/pll) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
