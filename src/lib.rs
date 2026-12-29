//! Finds the dividers of a microcontroller's PLL at compile time, with exact arithmetic.
//!
//! Nearly every microcontroller makes its clocks this way:
//!
//! ```text
//! input ÷ m = reference      reference × n = oscillator (VCO)      oscillator ÷ divider = output
//! ```
//!
//! Each step has limits, which are in the manual of the chip. You write them and the
//! frequencies that you want, and the crate finds the numbers:
//!
//! ```
//! use pll::{Dividers, MHZ, Output, Pll, Settings};
//!
//! const STM32F407: Pll = Pll {
//!     input: 25 * MHZ,
//!     m: 2..=63,
//!     reference: MHZ..=2 * MHZ,
//!     n: 50..=432,
//!     vco: 100 * MHZ..=432 * MHZ,
//! };
//!
//! const CLOCK: Settings<2> = STM32F407.require(&[
//!     Output::exact(168 * MHZ, Dividers::only(&[2, 4, 6, 8])),
//!     Output::exact(48 * MHZ, Dividers::all(2..=15)),
//! ]);
//!
//! assert_eq!((CLOCK.m, CLOCK.n, CLOCK.dividers), (25, 336, [2, 7]));
//! ```
//!
//! If they are not possible, it does not compile:
//!
//! ```compile_fail
//! # use pll::{Dividers, MHZ, Output, Pll, Settings};
//! # const STM32F407: Pll = Pll {
//! #     input: 25 * MHZ,
//! #     m: 2..=63,
//! #     reference: MHZ..=2 * MHZ,
//! #     n: 50..=432,
//! #     vco: 100 * MHZ..=432 * MHZ,
//! # };
//! const CLOCK: Settings<2> = STM32F407.require(&[
//!     Output::exact(180 * MHZ, Dividers::only(&[2, 4, 6, 8])),
//!     Output::exact(48 * MHZ, Dividers::all(2..=15)),
//! ]);
//! # let _ = CLOCK;
//! ```
//!
//! # Which one it chooses
//!
//! If there are several, the first output is as close as possible to what you asked for; then
//! the second one, and so on. If they are still the same, it chooses the highest reference,
//! and then the highest oscillator, because both reduce the jitter. A lower oscillator uses
//! less power: to get it, lower the maximum of [`Pll::vco`].
//!
//! # Time
//!
//! It tries the combinations one by one. If the first output is exact, there are very few.
//! Otherwise, with thousands of values of `n`, the compiler can say that it is taking a long
//! time: put `#![allow(long_running_const_eval)]` in your crate, or narrow the limits.
#![no_std]
// `From` cannot be used in a `const fn` yet. All the casts go to a larger type, or were
// checked before.
#![allow(clippy::cast_lossless, clippy::cast_possible_truncation)]

mod fraction;

use core::fmt;
use core::ops::RangeInclusive;
use fraction::Fraction;

/// A million hertz.
pub const MHZ: u64 = 1_000_000;

/// The limits of a PLL, which are in the manual of the chip.
///
/// All the frequencies are in hertz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pll {
    /// The frequency that goes into the PLL, such as that of a crystal.
    pub input: u64,
    /// The numbers that can divide the input.
    pub m: RangeInclusive<u32>,
    /// The limits of the input divided by `m`.
    pub reference: RangeInclusive<u64>,
    /// The numbers that can multiply the reference.
    pub n: RangeInclusive<u32>,
    /// The limits of the oscillator, which is the reference multiplied by `n`.
    pub vco: RangeInclusive<u64>,
}

/// The numbers that can divide the oscillator to give an output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dividers<'a>(Kind<'a>);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind<'a> {
    Range { low: u32, high: u32, step: u32 },
    List(&'a [u32]),
}

impl<'a> Dividers<'a> {
    /// All the numbers of a range. If it has a 0, it is ignored, as in the others.
    #[must_use]
    pub const fn all(range: RangeInclusive<u32>) -> Self {
        Self(Kind::Range {
            low: *range.start(),
            high: *range.end(),
            step: 1,
        })
    }

    /// The even numbers of a range.
    #[must_use]
    pub const fn even(range: RangeInclusive<u32>) -> Self {
        Self(Kind::Range {
            low: *range.start(),
            high: *range.end(),
            step: 2,
        })
    }

    /// Only these numbers.
    #[must_use]
    pub const fn only(list: &'a [u32]) -> Self {
        Self(Kind::List(list))
    }

    /// The largest divider up to `ideal`, and the smallest one from it. The ideal one is not a
    /// whole number if `more`, but a bit more. They are 0 if there are none.
    const fn around(&self, ideal: u128, more: bool) -> (u32, u32) {
        let from = if more { ideal + 1 } else { ideal };
        match self.0 {
            Kind::Range { low, high, step } => {
                // The first and the last multiples of the step in the range.
                let low = if low == 0 {
                    step as u128
                } else {
                    low.div_ceil(step) as u128 * step as u128
                };
                let high = (high - high % step) as u128;
                let step = step as u128;
                let mut below = ideal - ideal % step;
                if below > high {
                    below = high;
                }
                let mut above = from.div_ceil(step) * step;
                if above < low {
                    above = low;
                }
                (
                    if below < low { 0 } else { below as u32 },
                    if above > high { 0 } else { above as u32 },
                )
            }
            Kind::List(list) => {
                let (mut below, mut above) = (0, 0);
                let mut i = 0;
                while i < list.len() {
                    let divider = list[i];
                    if divider as u128 <= ideal && divider > below {
                        below = divider;
                    }
                    if divider as u128 >= from && divider > 0 && (above == 0 || divider < above) {
                        above = divider;
                    }
                    i += 1;
                }
                (below, above)
            }
        }
    }
}

/// A frequency that you want.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output<'a> {
    hertz: u64,
    /// In parts per million. `None` if it can be any amount lower, but not higher.
    tolerance: Option<u32>,
    dividers: Dividers<'a>,
}

impl<'a> Output<'a> {
    /// Exactly this frequency.
    #[must_use]
    pub const fn exact(hertz: u64, dividers: Dividers<'a>) -> Self {
        Self::within(hertz, 0, dividers)
    }

    /// The closest to this frequency, with an error of so many parts per million at most.
    #[must_use]
    pub const fn within(hertz: u64, parts_per_million: u32, dividers: Dividers<'a>) -> Self {
        Self {
            hertz,
            tolerance: Some(parts_per_million),
            dividers,
        }
    }

    /// The highest frequency that is not higher than this one.
    #[must_use]
    pub const fn at_most(hertz: u64, dividers: Dividers<'a>) -> Self {
        Self {
            hertz,
            tolerance: None,
            dividers,
        }
    }

    /// An exact output is only possible if `n` is a multiple of this number. It saves most of
    /// the time.
    const fn step(&self, input: u128, m: u128) -> u128 {
        let one = self.hertz as u128 * m;
        match self.tolerance {
            Some(0) if one > 0 => one / greatest_common_divisor(input, one),
            _ => 1,
        }
    }

    /// The best divider and its error, as a part of the frequency.
    const fn divide(&self, input: u64, m: u32, n: u32) -> Option<(u32, Fraction)> {
        if self.hertz == 0 {
            return None;
        }
        // They fit: 64 + 32 bits.
        let vco = input as u128 * n as u128;
        let one = self.hertz as u128 * m as u128;
        let (below, above) = self.dividers.around(vco / one, !vco.is_multiple_of(one));
        let mut best = None;
        if above > 0 {
            let wanted = one * above as u128;
            best = Some((above, Fraction::new(wanted - vco, wanted)));
        }
        // A lower divider gives a higher frequency.
        if below > 0 && (self.tolerance.is_some() || vco == one * below as u128) {
            let wanted = one * below as u128;
            let error = Fraction::new(vco - wanted, wanted);
            best = match best {
                Some((_, other)) if !error.is_less_than(other) => best,
                _ => Some((below, error)),
            };
        }
        match (best, self.tolerance) {
            (Some((_, error)), Some(parts))
                if Fraction::new(parts as u128, 1_000_000).is_less_than(error) =>
            {
                None
            }
            _ => best,
        }
    }
}

/// The numbers to write in the registers, and the frequencies that they give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Settings<const OUTPUTS: usize> {
    /// The divider of the input.
    pub m: u32,
    /// The multiplier of the reference.
    pub n: u32,
    /// The divider of each output.
    pub dividers: [u32; OUTPUTS],
    /// The frequency of each output, rounded to the nearest hertz.
    pub hertz: [u64; OUTPUTS],
    /// The frequency of the oscillator, rounded to the nearest hertz.
    pub vco: u64,
}

/// Why there are no settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// No `m` gives a reference between its limits.
    Reference,
    /// No `n` gives an oscillator between its limits.
    Vco,
    /// This output, counting from 0, is not possible at the same time as the previous ones.
    Output(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reference => f.write_str("no `m` gives a reference between its limits"),
            Self::Vco => f.write_str("no `n` gives an oscillator between its limits"),
            Self::Output(0) => f.write_str("output 0 is not possible"),
            Self::Output(i) => write!(
                f,
                "output {i} is not possible at the same time as the previous ones"
            ),
        }
    }
}

impl core::error::Error for Error {}

impl Pll {
    /// Finds the best settings for some outputs. It says why if there are none.
    ///
    /// Use it when something is only known at run time, or [`require`](Self::require) in a
    /// constant.
    ///
    /// ```
    /// use pll::{Dividers, Error, MHZ, Output, Pll};
    ///
    /// let rp2040 = Pll {
    ///     input: 12 * MHZ,
    ///     m: 1..=63,
    ///     reference: 5 * MHZ..=100 * MHZ,
    ///     n: 16..=320,
    ///     vco: 750 * MHZ..=1600 * MHZ,
    /// };
    /// let dividers = Dividers::only(&[1, 2, 3, 4, 5, 6, 7]);
    ///
    /// let settings = rp2040.solve(&[Output::at_most(200 * MHZ, dividers.clone())])?;
    /// assert_eq!(settings.hertz, [200 * MHZ]);
    ///
    /// let result = rp2040.solve(&[Output::exact(48 * MHZ, dividers)]);
    /// assert_eq!(result, Err(Error::Output(0)));
    /// # Ok::<(), Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// If no combination is between all the limits.
    pub const fn solve<const OUTPUTS: usize>(
        &self,
        outputs: &[Output<'_>; OUTPUTS],
    ) -> Result<Settings<OUTPUTS>, Error> {
        let input = self.input as u128;
        let (first_m, last_m) = divisors(input, &self.reference, &self.m);
        if first_m > last_m {
            return Err(Error::Reference);
        }
        let mut problem = Error::Vco;
        let mut best: Option<Candidate<OUTPUTS>> = None;
        // The lowest `m` and the highest `n` go first, and stay if others are only as good.
        let mut m = first_m;
        while m <= last_m {
            let (first_n, last_n) = multipliers(input, m, &self.vco, &self.n);
            if first_n <= last_n && matches!(problem, Error::Vco) {
                problem = Error::Output(0);
            }
            let step = if OUTPUTS > 0 {
                outputs[0].step(input, m)
            } else {
                1
            };
            let mut n = last_n - last_n % step;
            while n >= first_n {
                match Candidate::new(self.input, m as u32, n as u32, outputs) {
                    Ok(candidate) => match &best {
                        Some(other) if !candidate.is_better_than(other) => {}
                        _ => best = Some(candidate),
                    },
                    Err(output) => match problem {
                        Error::Output(other) if other >= output => {}
                        _ => problem = Error::Output(output),
                    },
                }
                n -= step;
            }
            m += 1;
        }
        match best {
            Some(best) => Ok(best.settings(self.input)),
            None => Err(problem),
        }
    }

    /// The same as [`solve`](Self::solve), but if there are no settings it panics. In a
    /// constant, that means that the program does not compile, and the error says why.
    ///
    /// # Panics
    ///
    /// If there are no settings.
    #[must_use]
    pub const fn require<const OUTPUTS: usize>(
        &self,
        outputs: &[Output<'_>; OUTPUTS],
    ) -> Settings<OUTPUTS> {
        match self.solve(outputs) {
            Ok(settings) => settings,
            Err(Error::Reference) => panic!("no `m` gives a reference between its limits"),
            Err(Error::Vco) => panic!("no `n` gives an oscillator between its limits"),
            Err(Error::Output(0)) => panic!("output 0 is not possible"),
            Err(Error::Output(1)) => {
                panic!("output 1 is not possible at the same time as output 0")
            }
            Err(Error::Output(2)) => panic!("output 2 is not possible at the same time as 0 and 1"),
            Err(Error::Output(_)) => panic!("one of the last outputs is not possible"),
        }
    }
}

/// The first and the last numbers of `allowed` that divide `input` into something between the
/// limits.
const fn divisors(
    input: u128,
    limits: &RangeInclusive<u64>,
    allowed: &RangeInclusive<u32>,
) -> (u128, u128) {
    let (low, high) = (*limits.start() as u128, *limits.end() as u128);
    if input == 0 || high == 0 {
        return (1, 0);
    }
    let last = match input.checked_div(low) {
        Some(last) => last,
        None => u128::MAX,
    };
    clamp(input.div_ceil(high), last, allowed)
}

/// The same, but that multiply `input / m`.
const fn multipliers(
    input: u128,
    m: u128,
    limits: &RangeInclusive<u64>,
    allowed: &RangeInclusive<u32>,
) -> (u128, u128) {
    let (low, high) = (*limits.start() as u128, *limits.end() as u128);
    clamp((low * m).div_ceil(input), high * m / input, allowed)
}

const fn greatest_common_divisor(mut a: u128, mut b: u128) -> u128 {
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Without 0, which is of no use.
const fn clamp(first: u128, last: u128, allowed: &RangeInclusive<u32>) -> (u128, u128) {
    let (low, high) = (*allowed.start() as u128, *allowed.end() as u128);
    let low = if low == 0 { 1 } else { low };
    (
        if first < low { low } else { first },
        if last > high { high } else { last },
    )
}

#[derive(Clone, Copy)]
struct Candidate<const OUTPUTS: usize> {
    m: u32,
    n: u32,
    dividers: [u32; OUTPUTS],
    errors: [Fraction; OUTPUTS],
}

impl<const OUTPUTS: usize> Candidate<OUTPUTS> {
    /// Fails with the first output that is not possible.
    const fn new(
        input: u64,
        m: u32,
        n: u32,
        outputs: &[Output<'_>; OUTPUTS],
    ) -> Result<Self, usize> {
        let mut dividers = [0; OUTPUTS];
        let mut errors = [Fraction::new(0, 1); OUTPUTS];
        let mut i = 0;
        while i < OUTPUTS {
            let Some((divider, error)) = outputs[i].divide(input, m, n) else {
                return Err(i);
            };
            dividers[i] = divider;
            errors[i] = error;
            i += 1;
        }
        Ok(Self {
            m,
            n,
            dividers,
            errors,
        })
    }

    /// The first outputs matter more.
    const fn is_better_than(&self, other: &Self) -> bool {
        let mut i = 0;
        while i < OUTPUTS {
            if self.errors[i].is_less_than(other.errors[i]) {
                return true;
            }
            if other.errors[i].is_less_than(self.errors[i]) {
                return false;
            }
            i += 1;
        }
        false
    }

    const fn settings(&self, input: u64) -> Settings<OUTPUTS> {
        let mut hertz = [0; OUTPUTS];
        let mut i = 0;
        while i < OUTPUTS {
            hertz[i] = frequency(input, self.n, self.m, self.dividers[i]);
            i += 1;
        }
        let vco = frequency(input, self.n, self.m, 1);
        Settings {
            m: self.m,
            n: self.n,
            dividers: self.dividers,
            hertz,
            vco,
        }
    }
}

/// It multiplies before it divides, so that it only rounds once.
const fn frequency(input: u64, n: u32, m: u32, divider: u32) -> u64 {
    let divider = m as u128 * divider as u128;
    ((input as u128 * n as u128 + divider / 2) / divider) as u64
}
