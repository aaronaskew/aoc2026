use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    example: bool,
}

fn main() {
    let args = Args::parse();

    let input = if args.example {
        include_str!("../example.txt")
    } else {
        include_str!("../input.txt")
    };

    println!("{}", solution(input));
}

fn solution(input: &str) -> String {
    todo!()
}
