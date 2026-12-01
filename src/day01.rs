use std::collections::HashMap;

use crate::solve::DayImpl;

fn parse(input: String) -> Vec<i32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn group_by(numbers: Vec<i32>) -> HashMap<i32, usize> {
    numbers
        .into_iter()
        .fold(HashMap::<i32, usize>::new(), |mut m, x| {
            *m.entry(x).or_insert(0) += 1;
            m
        })
}

fn solve_a(input: String) -> String {
    let numbers: Vec<i32> = parse(input);

    let counts = group_by(numbers);

    let top_3 = {
        let mut v: Vec<(i32, usize)> = counts.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(3);
        v
    };

    top_3.into_iter().fold(1, |acc, (x, _)| acc * x).to_string()
}

fn solve_b(input: String) -> String {
    let numbers: Vec<i32> = parse(input);

    let counts = group_by(numbers);

    let top_3 = {
        let mut v: Vec<(i32, usize)> = counts.into_iter().collect();
        v.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        v.truncate(3);
        v
    };

    top_3.into_iter().fold(1, |acc, (x, _)| acc * x).to_string()
}

pub const IMPL: DayImpl = DayImpl {
    a: Some(solve_a),
    b: Some(solve_b),
};
