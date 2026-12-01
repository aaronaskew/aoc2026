use std::collections::BTreeMap;

use aoc::AOC;

fn main() {
    let aoc = AOC::new("day_1");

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

fn solution_pt1(input: &str) -> String {
    let mut map = BTreeMap::new();

    for line in input.lines() {
        map.entry(line.parse::<usize>().unwrap())
            .and_modify(|e| *e += 1)
            .or_insert(1usize);
    }

    let mut map_vec: Vec<(usize, usize)> = map.into_iter().collect();

    map_vec.sort_by_key(|(_a_id, a_count)| *a_count);

    map_vec
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id)
        .product::<usize>()
        .to_string()
}

fn solution_pt2(input: &str) -> String {
    let mut map = BTreeMap::new();

    for line in input.lines() {
        map.entry(line.parse::<usize>().unwrap())
            .and_modify(|e| *e += 1)
            .or_insert(1usize);
    }

    let mut map_vec: Vec<(usize, usize)> = map.into_iter().collect();

    map_vec.sort_by_key(|(_a_id, a_count)| *a_count);

    map_vec
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .product::<usize>()
        .to_string()
}
