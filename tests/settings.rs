//! Known settings, limits, and what cannot be done.
use pll::{Dividers, Error, MHZ, Output, Pll, Settings};
use proptest::prelude::*;

/// Manual RM0090 of ST and data sheet of the STM32F407.
const STM32F407: Pll = Pll {
    input: 8 * MHZ,
    m: 2..=63,
    reference: MHZ..=2 * MHZ,
    n: 50..=432,
    vco: 100 * MHZ..=432 * MHZ,
};
const P: Dividers<'static> = Dividers::only(&[2, 4, 6, 8]);
const Q: Dividers<'static> = Dividers::all(2..=15);

const CLOCK: Settings<2> =
    STM32F407.require(&[Output::exact(168 * MHZ, P), Output::exact(48 * MHZ, Q)]);

/// These are the ones of the examples of ST for its Discovery board, but with the highest
/// reference: `m` = 8 and `n` = 336 give the same frequencies.
#[test]
fn the_same_at_compile_time() {
    assert_eq!((CLOCK.m, CLOCK.n, CLOCK.dividers), (4, 168, [2, 7]));
    assert_eq!((CLOCK.vco, CLOCK.hertz), (336 * MHZ, [168 * MHZ, 48 * MHZ]));
    let outputs = [Output::exact(168 * MHZ, P), Output::exact(48 * MHZ, Q)];
    assert_eq!(STM32F407.solve(&outputs), Ok(CLOCK));
}

/// Dividing 25 MHz by 15 before multiplying gave 159,999,936 Hz:
/// <https://github.com/embassy-rs/embassy/issues/3408>.
#[test]
fn it_only_rounds_once() {
    let fixed = Pll {
        input: 25 * MHZ,
        m: 15..=15,
        n: 192..=192,
        ..STM32F407
    };
    let settings = fixed.solve(&[Output::exact(160 * MHZ, P)]).unwrap();
    assert_eq!((settings.hertz, settings.vco), ([160 * MHZ], 320 * MHZ));
    // 1000 / 3 = 333.3 and 2000 / 3 = 666.7.
    let thirds = |n| Pll {
        input: 1000,
        m: 3..=3,
        reference: 0..=1000,
        n: n..=n,
        vco: 0..=9999,
    };
    let hertz = |n| {
        thirds(n)
            .solve(&[Output::at_most(9999, Dividers::only(&[1]))])
            .unwrap()
            .hertz
    };
    assert_eq!((hertz(1), hertz(2)), ([333], [667]));
}

/// The numbers that `vcocalc.py` of Raspberry Pi gives, and those of the data sheet.
#[test]
fn rp2040() {
    let mut products = Vec::new();
    for first in 1..=7 {
        products.extend((1..=7).map(|second| first * second));
    }
    let post = Dividers::only(&products);
    let pll = Pll {
        input: 12 * MHZ,
        m: 1..=63,
        reference: 5 * MHZ..=1600 * MHZ,
        n: 16..=320,
        vco: 750 * MHZ..=1600 * MHZ,
    };
    for (hertz, n, divider) in [(125, 125, 12), (48, 120, 30), (133, 133, 12)] {
        let settings = pll
            .solve(&[Output::exact(hertz * MHZ, post.clone())])
            .unwrap();
        assert_eq!(
            (settings.m, settings.n, settings.dividers),
            (1, n, [divider])
        );
    }
}

#[test]
fn the_first_outputs_matter_more() {
    // Those of music at 48 and 44.1 kHz, with a PLL of an STM32H7.
    let pll = Pll {
        input: 64 * MHZ,
        m: 1..=63,
        reference: MHZ..=16 * MHZ,
        n: 4..=512,
        vco: 192 * MHZ..=836 * MHZ,
    };
    let dividers = Dividers::all(1..=128);
    let first = Output::within(12_288_000, 1000, dividers.clone());
    let second = Output::within(11_289_600, 1000, dividers);
    let direct = pll.solve(&[first.clone(), second.clone()]).unwrap().hertz;
    let reverse = pll.solve(&[second, first]).unwrap().hertz;
    assert_eq!(direct, [12_288_000, 11_284_898]);
    assert_eq!(reverse, [11_289_993, 12_286_169]);
}

#[test]
fn what_cannot_be_done() {
    let solve = |pll: Pll, first, second| pll.solve(&[first, second]).unwrap_err();
    let (sys, usb) = (
        || Output::exact(168 * MHZ, P),
        || Output::exact(48 * MHZ, Q),
    );
    assert_eq!(
        solve(
            Pll {
                input: 500_000,
                ..STM32F407
            },
            sys(),
            usb()
        ),
        Error::Reference
    );
    assert_eq!(
        solve(
            Pll {
                input: 0,
                ..STM32F407
            },
            sys(),
            usb()
        ),
        Error::Reference
    );
    assert_eq!(
        solve(
            Pll {
                m: 0..=0,
                ..STM32F407
            },
            sys(),
            usb()
        ),
        Error::Reference
    );
    assert_eq!(
        solve(
            Pll {
                n: 0..=9,
                ..STM32F407
            },
            sys(),
            usb()
        ),
        Error::Vco
    );
    assert_eq!(
        solve(STM32F407, Output::exact(217 * MHZ, P), usb()),
        Error::Output(0)
    );
    // 180 MHz needs 360 MHz, which has no divider that gives 48 MHz.
    assert_eq!(
        solve(STM32F407, Output::exact(180 * MHZ, P), usb()),
        Error::Output(1)
    );
    for dividers in [
        Dividers::only(&[]),
        Dividers::only(&[0]),
        Dividers::all(0..=0),
        Dividers::even(3..=3),
    ] {
        assert_eq!(
            solve(STM32F407, sys(), Output::at_most(MHZ * 999, dividers)),
            Error::Output(1)
        );
    }
    assert_eq!(
        solve(STM32F407, sys(), Output::at_most(0, Q)),
        Error::Output(1)
    );
    assert_eq!(
        Error::Output(1).to_string(),
        "output 1 is not possible at the same time as the previous ones"
    );
}

/// `cargo test` sees the message that the compiler would show.
#[test]
#[should_panic(expected = "output 1 is not possible at the same time as output 0")]
fn require_says_why() {
    let _ = STM32F407.require(&[Output::exact(180 * MHZ, P), Output::exact(48 * MHZ, Q)]);
}

/// A number of any size, with as many small ones as large ones.
fn any() -> impl Strategy<Value = u64> {
    let number = prop_oneof![Just(u64::MAX), proptest::num::u64::ANY];
    (number, 0..64_u32).prop_map(|(number, shift)| number >> shift)
}

/// The same, from 1 to the largest `u32`.
fn small() -> impl Strategy<Value = u32> {
    any().prop_map(|number| u32::try_from(number >> 32).unwrap().max(1))
}

/// `a * b / c`, or the largest number if it does not fit.
fn scale(a: u64, b: u32, c: u32) -> u64 {
    u64::try_from(u128::from(a) * u128::from(b) / u128::from(c)).unwrap_or(u64::MAX)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 20_000, failure_persistence: None, ..ProptestConfig::default() })]

    /// The largest numbers do not overflow, and what it gives is always between the limits.
    #[test]
    fn any_limits(
        input in any(), m in small(), n in small(), divider in small(), other in small(),
        more in 0..5_u32, spread in 0..3_u64, parts in small(),
    ) {
        let (reference, vco) = (scale(input, 1, m), scale(input, n, m));
        let pll = Pll {
            input,
            m: m.saturating_sub(more)..=m.saturating_add(more),
            reference: reference >> spread..=reference.saturating_mul(1 << spread).saturating_add(1),
            n: n.saturating_sub(more)..=n.saturating_add(more),
            vco: vco >> spread..=vco.saturating_mul(1 << spread).saturating_add(1),
        };
        let hertz = [vco / u64::from(divider), vco / u64::from(other)];
        let list = [other, divider];
        for dividers in [
            Dividers::all(divider.min(other)..=u32::MAX),
            Dividers::even(0..=divider.max(other)),
            Dividers::only(&list),
        ] {
            let outputs = [
                Output::at_most(hertz[0], dividers.clone()),
                Output::within(hertz[1], parts, dividers),
            ];
            let Ok(settings) = pll.solve(&outputs) else { continue };
            prop_assert!(pll.m.contains(&settings.m) && pll.n.contains(&settings.n));
            prop_assert!(pll.vco.contains(&settings.vco));
            prop_assert!(settings.hertz[0] <= hertz[0]);
            let error = u128::from(settings.hertz[1].abs_diff(hertz[1]));
            let largest = u128::from(hertz[1]) * u128::from(parts) / 1_000_000 + 1;
            prop_assert!(error <= largest, "{} for {}", settings.hertz[1], hertz[1]);
        }
    }
}
