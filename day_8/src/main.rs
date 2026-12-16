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

    fn generate_cycles(&self) -> String {
        // On each step N (starting with N=1), find the N letters that start from the
        // Nth letter in the string, and copy those letters in the reverse order to
        // the end of the string. So, step 1 would use just the first letter of the
        // string, step 2 would use the 2 letters starting with the 2nd letter in the
        // string, step 3 would use the 3 letters starting with the 3rd letter in the
        // string, and so on.

        let mut n = 1;
        let original_start = self.start;
        let mut start = self.start;

        let mut input = self.seed.clone();

        let mut throw_away_n;

        let mut thrown_away_count = 0;

        loop {
            println!("n={}", n);

            start -= n - 1;
            println!("start={}", start);
            println!("input:  {}", input);

            throw_away_n = original_start - start - thrown_away_count;

            println!("throw_away_n: {}", throw_away_n);

            // throw away n - 1 of input, shift start by n-1
            input = input
                .split_at_checked(throw_away_n)
                .unwrap_or_else(|| {
                    panic!(
                        "should be splittable at n-1, n: {}, input.len: {}",
                        n,
                        input.len()
                    )
                })
                .1
                .to_string();

            thrown_away_count += throw_away_n;

            println!("culled input: {}", input);

            let mut output = input.clone();

            let appendage = input
                .chars()
                // .skip(n - 1)
                .take(n)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>();

            assert!(appendage.len() == n);

            output.push_str(&appendage);

            println!("output: {}", output);

            if output.len() >= start + self.length {
                dbg!(output.len());

                return output.chars().skip(start - 1).take(self.length).collect();
            }

            input = output;
            n += 1;

            println!()
        }
    }
}

fn solution_pt1(input: &str) -> String {
    let (_, generator) = all_consuming(parser).parse(input).expect("should parse");

    generator.generate()
}

fn solution_pt2(input: &str) -> String {
    let (_, mut generator) = all_consuming(parser).parse(input).expect("should parse");

    // let  addl_start = 100_000_000_000_000;
    let addl_start = 0;

    // loop {
    //     if start % generator.seed.len() == 0 {
    //         start /= generator.seed.len();
    //     } else {
    //         break;
    //     }
    // }
    //
    // dbg!(start);
    //
    // generator.start = start;

    generator.start += addl_start;

    generator.generate_cycles()
}
