use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap},
};

use aoc::AOC;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, multispace0, multispace1},
    combinator::all_consuming,
    multi::separated_list1,
    sequence::terminated,
};

fn main() {
    let aoc = AOC::new("day_6");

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

fn parser(input: &str) -> IResult<&str, BTreeMap<usize, BTreeSet<usize>>> {
    terminated(
        separated_list1(
            multispace1,
            (
                complete::usize,
                tag("-"),
                separated_list1(tag(","), complete::usize),
            )
                .map(|(id, _, neighbors)| (id, neighbors.into_iter().collect())),
        ),
        multispace0,
    )
    .map(|lights| lights.into_iter().collect())
    .parse(input)
}

fn is_corner(id: usize, lights: &BTreeMap<usize, BTreeSet<usize>>) -> bool {
    lights.get(&id).unwrap().len() == 2
}

fn is_edge(id: usize, lights: &BTreeMap<usize, BTreeSet<usize>>) -> bool {
    lights.get(&id).unwrap().len() == 3
}

fn solution_pt1(input: &str) -> String {
    let (_, mut lights) = all_consuming(parser).parse(input).expect("should parse");

    let mut ids = BTreeSet::new();

    for light in &lights {
        ids.insert(*light.0);
        for id in light.1 {
            ids.insert(*id);
        }
    }

    dbg!(&ids);

    // ensure BTreeMap includes every light id as a key with all connections as values
    for id in ids {
        for (light_id, light_neighbors) in lights.clone() {
            if light_neighbors.contains(&id) {
                lights
                    .entry(id)
                    .and_modify(|neighbors| {
                        neighbors.insert(light_id);
                    })
                    .or_insert(BTreeSet::from([light_id]));
            }
        }
    }

    for light in &lights {
        println!("{:?}", light);
    }

    let corners = lights
        .keys()
        .filter(|id| is_corner(**id, &lights))
        .copied()
        .collect::<Vec<_>>();

    println!("corners: {:?}", corners);

    // Dijkstra's algorithm
    for source_light_id in lights.keys() {
        if is_corner(*source_light_id, &lights) || is_edge(*source_light_id, &lights) {
            continue;
        }

        let mut dist = HashMap::new();
        for id in lights.keys() {
            dist.insert(*id, usize::MAX);
        }
        dist.entry(*source_light_id).and_modify(|d| *d = 0);

        let mut priority_queue = BinaryHeap::new();

        priority_queue.push(Reverse((0, source_light_id)));

        while let Some(Reverse((d_distance, u_current_light))) = priority_queue.pop() {
            let current_light_distance = *dist.get(u_current_light).unwrap();

            if d_distance > current_light_distance {
                continue;
            }

            for v_neighbor in lights.get(u_current_light).unwrap() {
                if *dist.get(v_neighbor).unwrap() > current_light_distance {
                    let v_distance = current_light_distance + 1;

                    dist.entry(*v_neighbor).and_modify(|d| *d = v_distance);

                    priority_queue.push(Reverse((v_distance, v_neighbor)));
                }
            }
        }

        dbg!(&dist);

        let distance_to_corners = dist
            .into_iter()
            .filter(|&(id, _)| is_corner(id, &lights))
            .collect::<HashMap<usize, usize>>();

        dbg!(&distance_to_corners);

        if distance_to_corners.values().all_equal() {
            return source_light_id.to_string();
        }
    }

    unreachable!("should have been found")
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
