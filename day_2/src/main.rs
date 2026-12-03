use std::{collections::HashMap, hash::Hash};

use aoc::AOC;

fn main() {
    let aoc = AOC::new("day_2");

    let input = aoc.input();

    match aoc.part() {
        1 => {
            println!("{}", solution_pt1(&input));
        }
        2 => {
            println!("{}", solution_pt2(&input));
        }
        _ => {
            unreachable!()
        }
    }
}

const ROYGBV: &str = "roygbvroygbvroygbv";

/// `start_char`
fn get_distance(start_char: char, search_char: char) -> usize {
    if start_char == search_char {
        return 6;
    }

    let start_idx = ROYGBV.find(start_char).unwrap();

    for i in start_idx..ROYGBV.len() {
        if ROYGBV.chars().nth(i).unwrap() == search_char {
            return i - start_idx;
        }
    }

    unreachable!();
}

fn solution_pt1(input: &str) -> String {
    let mut distance = 0;

    let mut last_char = 'r';

    let program = input.trim().chars();

    for color_to_go_to in program {
        distance += get_distance(last_char, color_to_go_to);

        last_char = color_to_go_to;
    }

    distance.to_string()
}

fn solution_pt2(input: &str) -> String {
    let mut program = input.trim().chars().collect::<Vec<_>>();

    let mut curr_position_char = 'r';

    let mut optimized_program = String::new();

    loop {
        println!("curr_position_char: {}", curr_position_char);

        let precedence = match curr_position_char {
            'r' => ['r', 'v', 'b', 'g', 'y', 'o'],
            'o' => ['o', 'r', 'v', 'b', 'g', 'y'],
            'y' => ['y', 'o', 'r', 'v', 'b', 'g'],
            'g' => ['g', 'y', 'o', 'r', 'v', 'b'],
            'b' => ['b', 'g', 'y', 'o', 'r', 'v'],
            'v' => ['v', 'b', 'g', 'y', 'o', 'r'],
            _ => panic!(),
        };

        dbg!(&curr_position_char);

        let mut optimal_instruction = None;

        for pos in precedence {
            if let Some((best_idx, _)) = program.iter().enumerate().find(|(_i, c)| **c == pos) {
                optimal_instruction = Some(program.swap_remove(best_idx));
                break;
            }
        }

        if let Some(optimal_instruction) = optimal_instruction {
            optimized_program.push(optimal_instruction);

            curr_position_char = optimal_instruction;
        } else {
            break;
        }
    }

    dbg!(&input.trim());
    dbg!(&optimized_program);

    solution_pt1(&optimized_program)
}
