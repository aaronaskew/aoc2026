use aoc::AOC;
use glam::IVec2;
use image::{ImageBuffer, Rgb};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, alpha1, line_ending, multispace1},
    combinator::{all_consuming, opt},
    multi::separated_list1,
    sequence::terminated,
};
use std::collections::{HashMap, HashSet};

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

fn get_coords(
    location: &str,
    instructions: &HashMap<String, ShovelInstruction>,
    all_coords: &mut HashSet<IVec2>,
) -> IVec2 {
    let shovel_instruction = instructions
        .get(location)
        .unwrap_or_else(|| panic!("location {} should exist", location));

    match shovel_instruction {
        ShovelInstruction::At { coords } => {
            all_coords.insert(*coords);
            *coords
        }
        ShovelInstruction::Between {
            location_a,
            location_b,
        } => {
            let a = get_coords(location_a, instructions, all_coords);
            let b = get_coords(location_b, instructions, all_coords);

            all_coords.insert(a);
            all_coords.insert(b);

            let x_diff = a.x.abs_diff(b.x) as i32;
            let y_diff = a.y.abs_diff(b.y) as i32;

            let mid_x = a.x.min(b.x) + x_diff / 2;
            let mid_y = a.y.min(b.y) + y_diff / 2;

            let mid = IVec2::new(mid_x, mid_y);

            all_coords.insert(mid);

            mid
        }
        ShovelInstruction::From { offset, location } => {
            let original_pos = get_coords(location, instructions, all_coords);

            let pos = *offset + original_pos;

            all_coords.insert(pos);

            pos
        }
    }
}

fn solution_pt1(input: &str) -> String {
    let (_, instructions) = all_consuming(parser).parse(input).expect("should parse");

    let shovel_coords = get_coords("SHOVEL", &instructions, &mut HashSet::new());
    format!("{},{}", shovel_coords.x, shovel_coords.y)
}

fn solution_pt2(input: &str) -> String {
    let (_, instructions) = all_consuming(parser).parse(input).expect("should parse");

    let mut all_coords = HashSet::new();

    let barrel_coords = get_coords("X", &instructions, &mut all_coords);

    // dbg!(&all_coords);
    //
    // let min_x = all_coords.iter().map(|p| p.x).min().unwrap();
    // let max_x = all_coords.iter().map(|p| p.x).max().unwrap();
    // let min_y = all_coords.iter().map(|p| p.y).min().unwrap();
    // let max_y = all_coords.iter().map(|p| p.y).max().unwrap();
    //
    // dbg!(min_x, max_x, min_y, max_y);
    //
    // // let grid = vec![vec![' '; (max_x - min_x + 1) as usize]; (max_y - min_y + 1) as usize];
    //
    // let (w, h) = ((max_x - min_x + 1) as u32, (max_y - min_y + 1) as u32);
    // let mut output = ImageBuffer::new(w, h);
    //
    // for (_x,y, pixel) in output.enumerate_pixels_mut() {
    //     *pixel = Rgb([0u8, 0, 0]);
    // }
    //
    // for v in all_coords {
    //     output.put_pixel(
    //         (v.x - min_x) as u32,
    //         (v.y - min_y) as u32,
    //         Rgb([255u8, 255, 255]),
    //     );
    // }
    //
    // output.save("output.png").unwrap();

    format!("{},{}", barrel_coords.x, barrel_coords.y)
}
