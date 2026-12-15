use aoc::AOC;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, alpha1, multispace0, multispace1},
    combinator::all_consuming,
};

fn main() {
    let aoc = AOC::new("day_8");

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

struct PasswordGenerator {
    seed: String,
    start: usize,
    length: usize,
}

impl PasswordGenerator {
    fn generate(&self) -> String {
        // On each step N (starting with N=1), find the N letters that start from the
        // Nth letter in the string, and copy those letters in the reverse order to
        // the end of the string. So, step 1 would use just the first letter of the
        // string, step 2 would use the 2 letters starting with the 2nd letter in the
        // string, step 3 would use the 3 letters starting with the 3rd letter in the
        // string, and so on.

        let mut n = 1;
        let mut input = self.seed.clone();

        loop {
            let mut output = input.clone();

            let appendage = input
                .chars()
                .skip(n - 1)
                .take(n)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>();

            output.push_str(&appendage);

            if output.len() >= self.start + self.length {
                return output
                    .chars()
                    .skip(self.start - 1)
                    .take(self.length)
                    .collect();
            }

            input = output;
            n += 1;
        }
    }
}

fn parser(input: &str) -> IResult<&str, PasswordGenerator> {
    (
        tag("Seed: "),
        alpha1,
        multispace1,
        tag("Password start: "),
        complete::usize,
        multispace1,
        tag("Password length: "),
        complete::usize,
        multispace0,
    )
        .map(
            |(_, seed, _, _, start, _, _, length, _)| PasswordGenerator {
                seed: String::from(seed),
                start,
                length,
            },
        )
        .parse(input)
}

fn solution_pt1(input: &str) -> String {
    let (_, generator) = all_consuming(parser).parse(input).expect("should parse");

    generator.generate()
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
