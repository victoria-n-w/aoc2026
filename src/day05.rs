use std::{
    collections::{HashMap, hash_map::Entry},
    num::ParseIntError,
};

use crate::solve::DayImpl;

pub const IMPL: DayImpl = DayImpl {
    a: Some(solve_a),
    b: Some(solve_b),
};

fn solve_a(input: String) -> String {
    let moves = parse(input).expect("Can't parse input");

    let visited = bfs(0, moves, |_, distance| distance >= 3);

    visited.keys().sum::<i32>().to_string()
}

fn solve_b(input: String) -> String {
    let moves = parse(input).expect("Can't parse input");

    let visited = bfs(0, moves, |x, _| (x / 10_000) > 0);

    visited.keys().sum::<i32>().to_string()
}

enum Move {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

impl Move {
    fn from_str(x: &str) -> Result<Move, String> {
        let s = x
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("Invalid move: {x:?}"))?;

        match s {
            "oct" => Ok(Move::Octal),
            "bksp" => Ok(Move::Backspace),
            s if s.starts_with("*") => s[1..]
                .parse()
                .map(Move::Multiply)
                .map_err(|err| format!("bad number in multiplication {s:?}: {err}")),
            s if s.starts_with("/") => s[1..]
                .parse()
                .map(Move::Divide)
                .map_err(|err| format!("bad number in division {s:?}: {err}")),
            _ => {
                if let Some((a_str, b_str)) = s.split_once("->") {
                    Ok(Move::replace(a_str, b_str)
                        .map_err(|e| format!("bad integer in replace: {s:?} {e}"))?)
                } else {
                    Ok(Move::Append(s.parse().map_err(|e| {
                        format!("invalid integer in append: {s} {e}")
                    })?))
                }
            }
        }
    }

    fn replace(a_str: &str, b_str: &str) -> Result<Move, ParseIntError> {
        let a = a_str.parse()?;
        let b = b_str.parse()?;

        Ok(Move::Replace(a, b))
    }

    fn apply(&self, other: i32) -> i32 {
        match self {
            Move::Append(x) => other * 10 + x,
            Move::Multiply(x) => other * x,
            Move::Divide(x) => other / x, // trunacates trailing
            Move::Replace(a, b) => other
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Move::Octal => format!("{other:o}").parse().unwrap(),
            Move::Backspace => other / 10,
        }
    }
}

fn parse(input: String) -> Result<Vec<Move>, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    parts.into_iter().map(Move::from_str).collect()
}

fn bfs<F>(start: i32, moveset: Vec<Move>, skip: F) -> HashMap<i32, u32>
where
    F: Fn(i32, u32) -> bool,
{
    let mut visited = std::collections::HashMap::<i32, u32>::from([(start, 0)]);
    let mut q = std::collections::VecDeque::<(i32, u32)>::from([(start, 0)]);

    while let Some((x, distance)) = q.pop_front() {
        for m in &moveset {
            let new = m.apply(x);
            let new_distance = distance + 1;
            if let Entry::Vacant(e) = visited.entry(new)
                && !skip(new, new_distance)
            {
                e.insert(distance + 1);
                q.push_back((new, distance + 1));
            }
        }
    }

    visited
}
