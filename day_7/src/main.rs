use std::collections::HashMap;

use aoc::AOC;
use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending, multispace1},
    combinator::{all_consuming, opt},
    multi::separated_list1,
    sequence::terminated,
};

fn main() {
    let aoc = AOC::new("day_7");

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

#[derive(Debug, Clone)]
enum ShovelInstruction {
    At {
        coords: IVec2,
    },
    Between {
        location_a: String,
        location_b: String,
    },
    From {
        offset: IVec2,
        location: String,
    },
}

fn parser(input: &str) -> IResult<&str, HashMap<String, ShovelInstruction>> {
    terminated(
        separated_list1(
            multispace1,
            (
                alpha1.map(String::from),
                tag(" is "),
                alt((
                    (tag("at "), complete::i32, tag(","), complete::i32).map(|(_, x, _, y)| {
                        ShovelInstruction::At {
                            coords: IVec2::new(x, y),
                        }
                    }),
                    (tag("between "), alpha1, tag(" and "), alpha1).map(|(_, a, _, b)| {
                        ShovelInstruction::Between {
                            location_a: String::from(a),
                            location_b: String::from(b),
                        }
                    }),
                    (
                        opt(tag("+")),
                        complete::i32,
                        tag(","),
                        opt(tag("+")),
                        complete::i32,
                        tag(" from "),
                        alpha1.map(String::from),
                    )
                        .map(|(_, x, _, _, y, _, location)| {
                            ShovelInstruction::From {
                                offset: IVec2::new(x, y),
                                location,
                            }
                        }),
                )),
            ),
        )
        .map(|v| {
            v.iter()
                .map(|(name, _, si)| (name.clone(), si.clone()))
                .collect()
        }),
        line_ending,
    )
    .parse(input)
}

fn get_coords(location: &str, instructions: &HashMap<String, ShovelInstruction>) -> IVec2 {
    let shovel_instruction = instructions
        .get(location)
        .unwrap_or_else(|| panic!("location {} should exist", location));

    match shovel_instruction {
        ShovelInstruction::At { coords } => *coords,
        ShovelInstruction::Between {
            location_a,
            location_b,
        } => {
            let a = get_coords(location_a, instructions);
            let b = get_coords(location_b, instructions);

            let x_diff = a.x.abs_diff(b.x) as i32;
            let y_diff = a.y.abs_diff(b.y) as i32;

            let mid_x = a.x.min(b.x) + x_diff / 2;
            let mid_y = a.y.min(b.y) + y_diff / 2;

            IVec2::new(mid_x, mid_y)
        }
        ShovelInstruction::From { offset, location } => {
            *offset + get_coords(location, instructions)
        }
    }
}

fn solution_pt1(input: &str) -> String {
    let (_, instructions) = all_consuming(parser).parse(input).expect("should parse");

    let shovel_coords = get_coords("SHOVEL", &instructions);
    format!("{},{}", shovel_coords.x, shovel_coords.y)
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
