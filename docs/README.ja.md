# pll

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![crates.io downloads](https://img.shields.io/crates/d/pll?style=social&logo=rust)](https://crates.io/crates/pll)
[![docs.rs](https://img.shields.io/docsrs/pll?style=social&logo=docsdotrs)](https://docs.rs/pll)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/pll/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/pll/actions/workflows/ci.yml)

マイクロコントローラの PLL の分周比を、厳密な計算でコンパイル時に求めます。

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

ほぼすべてのマイクロコントローラは、次のようにクロックを作ります。水晶の周波数を `m` で割り、`n` を掛け、その結果を出力ごとにもう一度割ります。各段階には制限があり、168 MHz と、USB 用の 48 MHz も出せる数値を探すには、表計算ソフトやメーカーのプログラムを使って手作業で行うことになります。`pll` では周波数を書くだけです。実現できない場合、プログラムはコンパイルできません。

```text
error[E0080]: evaluation panicked: output 1 is not possible at the same time as output 0
```

依存クレートはなく、`std` も不要で、ファームウェアに追加されるのは数値だけです。

## 使い方

```sh
cargo add pll
```

制限値は、お使いのチップのマニュアルに載っています。[STM32F407](../examples/stm32f407.rs) と [RP2040](../examples/rp2040.rs) の例があります。

| 指定したいもの | 使うもの |
|---|---|
| ちょうどその周波数 | `Output::exact(48 * MHZ, …)` |
| 誤差が 100 ppm 以内で最も近いもの | `Output::within(12_288_000, 100, …)` |
| 上限を超えない範囲で最も高いもの | `Output::at_most(170 * MHZ, …)` |

| 出力の分周に使える値 | 使うもの |
|---|---|
| 2 から 15 までのすべての数 | `Dividers::all(2..=15)` |
| 偶数のみ | `Dividers::even(2..=128)` |
| 一部の値のみ | `Dividers::only(&[2, 4, 6, 8])` |

`CLOCK.hertz` には各出力の周波数が入っています。`solve` は `require` と同じことをしますが、`Result` を返します。水晶の周波数が実行時にしかわからない場合に使います。

## どの解を選ぶか

解が複数ある場合は、まず最初の出力が指定にできるだけ近いもの、続いて次の出力、というように選びます。それでも同じ場合は、基準周波数が最も高いもの、次に発振周波数が最も高いものを選びます。どちらもジッタを減らすためです。発振周波数が低いほど消費電力は少なくなります。そうしたい場合は、`vco` の最大値を下げてください。

## 使う前に

- **特定のチップの知識はなく、レジスタにも一切書き込みません。** 制限値は自分で指定します。チップによってはほかにも制限があります。たとえば、電圧に依存する最大値などです。
- **`n` は整数でなければなりません。** 一部の PLL にある小数部は使いません。
- **組み合わせを一つずつ試します。** この例のように最初の出力が厳密に合う場合、コンパイル時間の増加は 0.02 s 未満です。計測した中で最も遅かったのは、STM32H7 の三つの出力がいずれも厳密に合わず、それぞれ分周比が 128 通りある場合で、1.9 s 増えました。
- `stm32f4xx-hal` のように、お使いのチップ用のライブラリがすでに数値を求めてくれる場合、このクレートは必要ありません。

## テスト方法

- 746 件で、厳密な分数を使って Python ですべての組み合わせを試した結果と一致します。内訳は、五種類の水晶を使った STM32F407、RP2040、オーディオ用の STM32H7、無作為な 700 件です。
- ST と Raspberry Pi が自社ボード向けに公開している設定と同じもの、または基準周波数がより高い同等の設定が得られます。
- 掛け算より先に割り算をすることはありません。それが原因で [160 MHz が 159,999,936 Hz になってしまった](https://github.com/embassy-rs/embassy/issues/3408)例があり、これもテストの一つです。
- 64 ビットまでの数はオーバーフローしません。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/pll/discussions) をご利用ください。

## ライセンス

[pll](https://github.com/fernandodilland/pll) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
