use aoc::AOC;

fn main() {
    let aoc = AOC::new("day_4");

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

const AVAILABLE_INSTRUCTIONS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn instructions_valid(faulty_barcode: &[char], instructions: &[char]) -> bool {
    for (instruction, barcode_color) in instructions.iter().cycle().zip(faulty_barcode.iter()) {
        if instruction == barcode_color || *barcode_color == '?' {
            continue;
        } else {
            return false;
        }
    }

    true
}

fn generate_recursive(
    faulty_barcode: &[char],
    potential_instructions: Option<Vec<char>>,
    mut pos: usize,
    results: &mut Vec<Vec<char>>,
) {
    // am i done?
    if let Some(instructions) = &potential_instructions {
        let done = instructions_valid(faulty_barcode, &instructions);

        if done {
            results.push(instructions.clone());
            // println!("about to return");
            return;
        }

        pos += 1;
    }

    // what choices do i have?
    let choices = if faulty_barcode[pos] == '?' {
        AVAILABLE_INSTRUCTIONS.to_vec()
    } else {
        vec![faulty_barcode[pos]]
    };

    let mut potential_instructions = if let Some(instructions) = potential_instructions {
        instructions
    } else {
        vec![]
    };

    for instruction in choices {
        potential_instructions.push(instruction);
        generate_recursive(
            faulty_barcode,
            Some(potential_instructions.clone()),
            pos,
            results,
        );
        potential_instructions.pop();
    }

    // unreachable!("valid solution should have been found by now")
}

fn solution_pt1(input: &str) -> String {
    let mut num_instructions = 0;

    for line in input.lines() {
        // println!("barcode: {}", line);

        let faulty_barcode: Vec<char> = line.chars().collect();
        let mut results = vec![];

        let start_instructions = if faulty_barcode[0] == '?' {
            None
        } else {
            Some(vec![faulty_barcode[0]])
        };

        generate_recursive(&faulty_barcode, start_instructions, 0, &mut results);
        // println!("results: {:?} len: {}", results, results.iter().len());

        results.sort_unstable_by_key(|a| a.len());

        // println!("result: {:?} result len: {}", results[0], results[0].len());

        num_instructions += results[0].len();
    }

    num_instructions.to_string()
}

fn solution_pt2(_input: &str) -> String {
    todo!()
}
