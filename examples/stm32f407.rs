//! 168 MHz for the processor and 48 MHz for USB, from a crystal of 8 MHz.
//!
//! The limits are those of the reference manual RM0090 and the data sheet, with 2.7 V or more.
//!
//! ```sh
//! cargo run --example stm32f407
//! ```
use pll::{Dividers, MHZ, Output, Pll, Settings};

const PLL: Pll = Pll {
    input: 8 * MHZ,
    m: 2..=63,
    reference: MHZ..=2 * MHZ,
    n: 50..=432,
    vco: 100 * MHZ..=432 * MHZ,
};

const CLOCK: Settings<2> = PLL.require(&[
    Output::exact(168 * MHZ, Dividers::only(&[2, 4, 6, 8])),
    Output::exact(48 * MHZ, Dividers::all(2..=15)),
]);

fn main() {
    let [p, q] = CLOCK.dividers;
    println!(
        "PLLM = {}, PLLN = {}, PLLP = {p}, PLLQ = {q}",
        CLOCK.m, CLOCK.n
    );
    println!(
        "processor: {} Hz, USB: {} Hz",
        CLOCK.hertz[0], CLOCK.hertz[1]
    );
}
