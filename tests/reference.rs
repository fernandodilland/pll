//! The same results as trying every combination with exact fractions, in `cases.py`.
use pll::{Dividers, Error, Output, Pll};
use std::fmt::Write;
use std::ops::RangeInclusive;
use std::str::FromStr;

fn range<T: FromStr>(text: &str) -> RangeInclusive<T> {
    let mut ends = text.split(',').map(|end| end.parse().ok().unwrap());
    ends.next().unwrap()..=ends.next().unwrap()
}

fn describe<const OUTPUTS: usize>(pll: &Pll, outputs: &[Output<'_>]) -> String {
    let outputs: &[Output<'_>; OUTPUTS] = outputs.try_into().unwrap();
    match pll.solve(outputs) {
        Ok(settings) => {
            let mut text = format!("ok {} {}", settings.m, settings.n);
            for divider in settings.dividers {
                write!(text, " {divider}").unwrap();
            }
            write!(text, " {}", settings.vco).unwrap();
            for hertz in settings.hertz {
                write!(text, " {hertz}").unwrap();
            }
            text
        }
        Err(Error::Reference) => "reference".into(),
        Err(Error::Vco) => "vco".into(),
        Err(Error::Output(output)) => format!("output {output}"),
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn all_the_cases() {
    let mut count = 0;
    for line in include_str!("data/cases.txt").lines() {
        let fields: Vec<_> = line.split(';').collect();
        let pll = Pll {
            input: fields[0].parse().unwrap(),
            m: range(fields[1]),
            n: range(fields[2]),
            reference: range(fields[3]),
            vco: range(fields[4]),
        };
        let wanted: Vec<(&str, u64, u32, Vec<u32>)> = fields[5]
            .split(' ')
            .map(|output| {
                let parts: Vec<_> = output.split(':').collect();
                let dividers = parts[3]
                    .split(',')
                    .map(|divider| divider.parse().unwrap())
                    .collect();
                (
                    parts[0],
                    parts[1].parse().unwrap(),
                    parts[2].parse().unwrap(),
                    dividers,
                )
            })
            .collect();
        let outputs: Vec<_> = wanted
            .iter()
            .map(|(kind, hertz, parts, list)| {
                let (low, high) = (list[0], list[list.len() - 1]);
                let dividers = match list {
                    _ if list.iter().copied().eq(low..=high) => Dividers::all(low..=high),
                    _ if list.iter().copied().eq((low..=high).step_by(2)) && low % 2 == 0 => {
                        Dividers::even(low..=high)
                    }
                    _ => Dividers::only(list),
                };
                match *kind {
                    "at_most" => Output::at_most(*hertz, dividers),
                    _ => Output::within(*hertz, *parts, dividers),
                }
            })
            .collect();
        let found = match outputs.len() {
            1 => describe::<1>(&pll, &outputs),
            2 => describe::<2>(&pll, &outputs),
            _ => describe::<3>(&pll, &outputs),
        };
        assert_eq!(found, fields[6], "{line}");
        count += 1;
    }
    assert_eq!(count, 746);
}
