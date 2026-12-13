use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    fmt::Display,
    rc::{Rc, Weak},
};

use aoc::AOC;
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

#[derive(Debug)]
struct Light {
    id: usize,
    neighbors: HashSet<Weak<RefCell<Light>>>,
}

impl Display for Light {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}->{}", self.id, {
            let mut neighbors = String::new();

            for n in &self.neighbors {
                neighbors.push_str(&format!("{},", n.upgrade().unwrap().borrow()));
            }

            neighbors
        })
    }
}

impl Light {
    fn is_corner(&self) -> bool {
        self.neighbors.len() == 2
    }

    fn is_side(&self) -> bool {
        self.neighbors.len() == 3
    }

    fn is_edge(&self) -> bool {
        self.is_corner() || self.is_side()
    }

    fn distance_to_corner(&self) -> usize {
        todo!()
    }

    // fn is_center(&self) -> bool {
    //     let mut dist_to_corner = None;
    //
    //     for n in self.neighbors {
    //
    //     }
    //
    //     self.neighbors.len() == 4 &&
    // }
}

fn parser(input: &str) -> IResult<&str, HashMap<usize, HashSet<usize>>> {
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

fn solution_pt1(input: &str) -> String {
    let (_, mut lights_map) = all_consuming(parser).parse(input).expect("should parse");

    let mut ids = HashSet::new();

    for light in &lights_map {
        ids.insert(*light.0);
        for id in light.1 {
            ids.insert(*id);
        }
    }

    dbg!(&ids);

    // ensure HashMap includes every light id as a key with all connections as values
    for id in ids {
        for (light_id, light_neighbors) in lights_map.clone() {
            if light_neighbors.contains(&id) {
                lights_map
                    .entry(id)
                    .and_modify(|neighbors| {
                        neighbors.insert(light_id);
                    })
                    .or_insert(HashSet::from([light_id]));
            }
        }
    }

    // Convert BtreeMap<usize, HashSet<usize>> to Light

    // first create lights with no neighbors
    let lights = lights_map
        .iter()
        .map(|(&id, _)| {
            Rc::new(RefCell::new(Light {
                id,
                neighbors: HashSet::new(),
            }))
        })
        .collect::<Vec<_>>();

    // add neighbors
    for light in lights.iter() {
        let id = light.borrow().id;

        if let Some(neighbor_ids) = lights_map.get(&id) {
            for &neighbor_id in neighbor_ids {
                let neighbor_light = Rc::downgrade(
                    lights
                        .iter()
                        .find(|l| l.borrow().id == neighbor_id)
                        .unwrap(),
                );

                light.borrow_mut().neighbors.insert(&neighbor_light);
            }
        }
    }

    for light in &lights {
        println!("{}", light.borrow());
    }

    todo!()
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
