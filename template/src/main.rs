use aoc::AOC;

fn main() {
    let aoc = AOC::new("day_");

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

fn solution_pt1(_input: &str) -> String {
    todo!()
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
