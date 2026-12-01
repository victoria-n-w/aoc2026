use std::{collections::HashMap, fs};

use clap::{Parser, ValueEnum};

mod solve;

#[derive(Clone, Copy, ValueEnum)]
enum Part {
    A,
    B,
}

#[derive(Parser)]
struct Cli {
    day: u32,

    input: std::path::PathBuf,

    #[arg(value_enum)]
    part: Part,
}

struct DayImpl {
    a: Option<solve::Solver>,
    b: Option<solve::Solver>,
}

fn main() {
    let days: HashMap<u32, DayImpl> = HashMap::from([]);

    let cli = Cli::parse();

    let Some(day_impl) = days.get(&cli.day) else {
        eprintln!("Day {} not done yet!", cli.day);
        std::process::exit(1)
    };

    let input = fs::read_to_string(&cli.input)
        .unwrap_or_else(|e| panic!("couldn't read {}: {}", cli.input.display(), e));

    let solve = match cli.part {
        Part::A => day_impl.a,
        Part::B => day_impl.b,
    }
    .expect("part not implemented");

    println!("{}", solve(input));
}
