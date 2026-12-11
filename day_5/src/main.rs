use std::collections::HashSet;

use aoc::AOC;
use itertools::{Itertools, chain, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, multispace0, space1},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::{delimited, separated_pair, terminated},
};

fn main() {
    let aoc = AOC::new("day_5");

    let input = aoc.input();

    match aoc.part() {
        1 => {
            aoc.print_solution(solution_pt1(&input));
        }
        2 => {
            aoc.print_solution(solution_pt2(&input));
        }
        _ => {
            unreachable!()
        }
    }
}

#[allow(unused)]
#[derive(Debug, Clone, Copy)]
enum Button {
    Number(usize),
    MultiplyBy(usize),
    DivideBy(usize),
    Replace((usize, usize)),
    Oct,
    Bksp,
}

fn parser(input: &str) -> IResult<&str, Vec<Button>> {
    terminated(
        separated_list1(
            space1,
            delimited(
                tag("["),
                alt((
                    (tag("*"), complete::usize).map(|(_, n)| Button::MultiplyBy(n)),
                    (tag("/"), complete::usize).map(|(_, n)| Button::DivideBy(n)),
                    (separated_pair(complete::usize, tag("->"), complete::usize))
                        .map(|(a, b)| Button::Replace((a, b))),
                    tag("oct").map(|_| Button::Oct),
                    tag("bksp").map(|_| Button::Bksp),
                    complete::usize.map(Button::Number),
                )),
                tag("]"),
            ),
        ),
        multispace0,
    )
    .parse(input)
}

fn decimal_to_octal(n: usize) -> usize {
    let mut dec = n;
    let mut oct = 0;
    let mut highest_divisible_exponent = 0;

    for exp in 1.. {
        if dec / 8_usize.pow(exp) == 0 {
            highest_divisible_exponent = exp - 1;
            break;
        }
    }

    for exp in (0..=highest_divisible_exponent).rev() {
        oct += dec / 8_usize.pow(exp) * 10_usize.pow(exp);
        dec %= 8_usize.pow(exp);
    }

    oct
}

fn solution_pt1(input: &str) -> String {
    let (_, buttons) = all_consuming(parser).parse(input).unwrap();

    let singles = buttons.iter().map(|b| vec![*b]).collect::<Vec<_>>();
    let doubles = repeat_n(buttons.iter().cloned(), 2)
        .multi_cartesian_product()
        .collect::<Vec<_>>();
    let triples = repeat_n(buttons.iter().cloned(), 3)
        .multi_cartesian_product()
        .collect::<Vec<_>>();

    let mut values = HashSet::new();

    chain!(singles, doubles, triples).for_each(|presses| {
        let mut value = 0;
        for press in presses {
            value = match press {
                Button::Number(n) => {
                    if value == 0 {
                        n
                    } else {
                        format!("{}{}", value, n)
                            .parse()
                            .expect("should parse to usize")
                    }
                }
                Button::MultiplyBy(n) => value * n,
                Button::DivideBy(n) => value / n,
                Button::Replace((from, to)) => value
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse()
                    .expect("should parse to usize"),
                Button::Oct => decimal_to_octal(value),
                Button::Bksp => {
                    if value.to_string().len() == 1 {
                        0
                    } else {
                        value
                            .to_string()
                            .split_at(value.to_string().len() - 1)
                            .0
                            .parse()
                            .expect("should parse to usize")
                    }
                }
            };
        }

        values.insert(value);
    });

    values.iter().sum::<usize>().to_string()
}

fn mash_buttons(values: &mut HashSet<usize>, buttons: &[Button]) -> usize {
    for &button in buttons {
        match button {
            Button::Bksp => {
                for value in values.clone() {
                    let mut new_value = value;
                    while new_value > 0 {
                        new_value /= 10;
                        values.insert(new_value);
                    }
                }
            }
            Button::Number(n) => {
                // complete
                values.insert(n);
                values.insert(11 * n);
                values.insert(111 * n);
                values.insert(1111 * n);
            }
            Button::MultiplyBy(n) => {
                // naive
                for value in values.clone() {
                    let product = value * n;
                    if product < 10_000 {
                        values.insert(product);
                    }
                }
            }
            Button::DivideBy(n) => {
                // naive
                for value in values.clone() {
                    values.insert(value / n);
                }
            }
            Button::Replace((from, to)) => {
                // naive - incomplete
                for value in values.clone() {
                    let value_string = value.to_string();
                    let from_string = from.to_string();
                    if value_string.contains(&from_string) {
                        values.insert(
                            value_string
                                .replace(&from_string, &to.to_string())
                                .parse()
                                .expect("should parse to usize"),
                        );
                    }
                }
            }
            Button::Oct => {
                // naive - incomplete
                for value in values.clone() {
                    let oct = decimal_to_octal(value);
                    if oct < 10_000 {
                        values.insert(decimal_to_octal(value));
                    }
                }
            }
        }
    }

    values.iter().sum()
}

fn solution_pt2(input: &str) -> String {
    let (_, buttons) = all_consuming(parser).parse(input).unwrap();
    let mut values = HashSet::from([0]);

    let mut new_sum = 0;

    loop {
        assert!(*values.iter().max().unwrap() < 10_000);

        let old_sum = new_sum;

        new_sum = mash_buttons(&mut values, &buttons);

        if old_sum == new_sum {
            break;
        }
    }

    new_sum.to_string()
}

#[cfg(test)]
mod test {
    use crate::decimal_to_octal;

    #[test]
    fn dec_to_oct_zero() {
        assert_eq!(0, decimal_to_octal(0));
    }
    #[test]
    fn dec_to_oct_one() {
        assert_eq!(1, decimal_to_octal(1));
    }
    #[test]
    fn dec_to_oct_8() {
        assert_eq!(10, decimal_to_octal(8));
    }
}
