use std::{collections::HashMap, fs};

use clap::{Parser, ValueEnum};

mod ai01;
mod day01;
mod day02;
mod day03;
mod day05;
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

    /// run the AI answer
    #[arg(short, long)]
    ai: bool,
}

fn main() {
    let days: HashMap<u32, solve::DayImpl> = HashMap::from([
        (1, day01::IMPL),
        (2, day02::IMPL),
        (3, day03::IMPL),
        (5, day05::IMPL),
    ]);
    let ai_days: HashMap<u32, solve::DayImpl> = HashMap::from([(1, ai01::IMPL)]);

    let cli = Cli::parse();

    let impls = if cli.ai { &ai_days } else { &days };

    let Some(day_impl) = impls.get(&cli.day) else {
        eprintln!("Day {} missing!", cli.day);
        std::process::exit(1);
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
