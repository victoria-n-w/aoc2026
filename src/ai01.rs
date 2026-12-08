// Zero-shot AI file, as a curiosity
use std::collections::HashMap;

use crate::solve::DayImpl;

pub const IMPL: DayImpl = DayImpl {
    a: Some(part_a),
    b: Some(part_b),
};

fn parse(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().unwrap_or_else(|e| panic!("bad id {l:?}: {e}")))
        .collect()
}

/// Product of the three most (or least) common IDs
/// (ties on count broken by ID so the output is deterministic).
fn product_of_top3(input: &str, most_common: bool) -> String {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for id in parse(input) {
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| {
        let by_count = if most_common {
            b.1.cmp(&a.1)
        } else {
            a.1.cmp(&b.1)
        };
        by_count.then(a.0.cmp(&b.0))
    });

    assert!(ranked.len() >= 3, "need at least 3 distinct ids");

    // Warn if 3rd and 4th place are tied — the "top three" would be ambiguous.
    if ranked.len() > 3 && ranked[2].1 == ranked[3].1 {
        eprintln!(
            "warning: tie for 3rd place between {} and {} ({} each)",
            ranked[2].0, ranked[3].0, ranked[2].1
        );
    }

    ranked[..3]
        .iter()
        .map(|&(id, _)| id as u128)
        .product::<u128>()
        .to_string()
}

fn part_a(input: String) -> String {
    product_of_top3(&input, true)
}

fn part_b(input: String) -> String {
    product_of_top3(&input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_a() {
        assert_eq!(part_a(EXAMPLE.to_string()), "186276");
    }

    #[test]
    fn example_b() {
        assert_eq!(part_b(EXAMPLE.to_string()), "193050");
    }
}
