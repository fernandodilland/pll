//! 133 MHz for a Raspberry Pi Pico. Its output has two dividers in a row, from 1 to 7.
//!
//! The limits are those of section 2.18 of the data sheet of the RP2040.
//!
//! ```sh
//! cargo run --example rp2040
//! ```
use pll::{Dividers, MHZ, Output, Pll, Settings};

const PLL: Pll = Pll {
    input: 12 * MHZ,
    m: 1..=63,
    reference: 5 * MHZ..=100 * MHZ,
    n: 16..=320,
    vco: 750 * MHZ..=1600 * MHZ,
};

/// All the products of both dividers. The order does not matter, nor if some are repeated.
const PRODUCTS: [u32; 49] = {
    let mut products = [0; 49];
    let mut i = 0;
    while i < 49 {
        products[i as usize] = (i / 7 + 1) * (i % 7 + 1);
        i += 1;
    }
    products
};

const CLOCK: Settings<1> = PLL.require(&[Output::exact(133 * MHZ, Dividers::only(&PRODUCTS))]);

fn main() {
    let [product] = CLOCK.dividers;
    // The data sheet recommends the first one to be the largest.
    let first = (1..=7)
        .rev()
        .find(|first| product % first == 0 && product / first <= 7);
    let first = first.expect("it is one of the products");
    println!("REFDIV = {}, FBDIV = {}", CLOCK.m, CLOCK.n);
    println!("POSTDIV1 = {first}, POSTDIV2 = {}", product / first);
}
