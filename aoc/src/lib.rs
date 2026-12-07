use std::{
    fs::File,
    io::Read,
    path::PathBuf,
    time::{Duration, Instant},
};

use clap::Parser;

const EXAMPLE: &str = "example.txt";
const INPUT: &str = "input.txt";

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    example: bool,

    #[arg(short, long)]
    timer: bool,

    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..3))]
    part: u8,
}

pub struct AOC {
    input: String,
    part: u8,
    start_time: Option<Instant>,
}

impl AOC {
    pub fn new(dir: &str) -> Self {
        let args = Args::parse();

        let mut input = String::new();

        let example_path = PathBuf::from(format!("{dir}/{EXAMPLE}"));
        let mut _exmaple_file = File::open(example_path).unwrap();

        let input_path = PathBuf::from(format!("{dir}/{INPUT}"));
        let mut _input_file = File::open(input_path).unwrap();

        if args.example {
            _exmaple_file
                .read_to_string(&mut input)
                .expect("file should be readable");
        } else {
            File::open(format!("{dir}/{INPUT}"))
                .expect("input file should exist")
                .read_to_string(&mut input)
                .expect("file should be readable");
        };

        let start_time = if args.timer {
            Some(Instant::now())
        } else {
            None
        };

        Self {
            input,
            part: args.part,
            start_time,
        }
    }

    pub fn input(&self) -> String {
        self.input.clone()
    }

    pub fn part(&self) -> u8 {
        self.part
    }

    pub fn print_solution(&self, solution: String) {
        println!("solution: {}", solution);
        if let Some(start_time) = self.start_time {
            let total_time: Duration = Instant::now() - start_time;
            println!(
                "time: [{}s, {}μs]",
                total_time.as_secs(),
                total_time.subsec_micros()
            );
        }
    }
}
