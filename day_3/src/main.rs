use std::collections::HashSet;

use aoc::AOC;
use glam::IVec2;

fn main() {
    let aoc = AOC::new("day_3");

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

#[derive(Debug, Eq, PartialEq, Hash)]
struct Square {
    nw: IVec2,
    side_len: i32,
}

#[derive(Debug, Eq, PartialEq, Hash)]
struct SquareOffset {
    nw: IVec2,
    offset: IVec2,
}

struct Grid {
    height: i32,
    width: i32,
}

fn check_square(trees: &HashSet<IVec2>, nw_tree: &IVec2, length: i32) -> Option<Square> {
    let ne_tree = nw_tree + IVec2::new(length, 0);
    let sw_tree = nw_tree + IVec2::new(0, length);
    let se_tree = nw_tree + IVec2::new(length, length);

    if trees.contains(nw_tree)
        && trees.contains(&ne_tree)
        && trees.contains(&sw_tree)
        && trees.contains(&se_tree)
    {
        return Some(Square {
            nw: *nw_tree,
            side_len: length,
        });
    }

    None
}

fn solution_pt1(input: &str) -> String {
    let mut trees = HashSet::new();
    let mut squares = HashSet::new();

    let grid = Grid {
        height: input.lines().count() as i32,
        width: input.lines().next().unwrap().chars().count() as i32,
    };

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert(IVec2::new(x as i32, y as i32));
            }
        }
    }

    for nw_tree in &trees {
        for i in nw_tree.x..grid.width {
            let length = i - nw_tree.x;

            if length > 0
                && let Some(square) = check_square(&trees, nw_tree, length)
            {
                squares.insert(square);
            }
        }
    }

    squares.len().to_string()
}

fn check_square_rot(trees: &[IVec2], nw_tree: &IVec2, offset: IVec2) -> Option<SquareOffset> {
    let ne_tree = nw_tree + offset;

    let offset = offset.rotate([0, 1].into());
    let se_tree = ne_tree + offset;

    let offset = offset.rotate([0, 1].into());
    let sw_tree = se_tree + offset;

    if trees.contains(nw_tree)
        && trees.contains(&ne_tree)
        && trees.contains(&sw_tree)
        && trees.contains(&se_tree)
    {
        return Some(SquareOffset {
            nw: *nw_tree,
            offset,
        });
    }

    None
}

fn solution_pt2(input: &str) -> String {
    let mut trees = vec![];
    let mut squares = HashSet::new();

    let grid = Grid {
        height: input.lines().count() as i32,
        width: input.lines().next().unwrap().chars().count() as i32,
    };

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.push(IVec2::new(x as i32, y as i32));
            }
        }
    }

    for nw_tree in &trees {
        for j in nw_tree.y..grid.height {
            for i in nw_tree.x..grid.width {
                let width = i - nw_tree.x;
                let height = j - nw_tree.y;

                if width > 0
                    // && height > 0
                    && let Some(square) =
                        check_square_rot(&trees, nw_tree, IVec2::new(width, height))
                {
                    squares.insert(square);
                }
            }
        }
    }

    squares.len().to_string()
}
