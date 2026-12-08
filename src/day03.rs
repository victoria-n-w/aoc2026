use crate::solve::DayImpl;

pub const IMPL: DayImpl = DayImpl {
    a: Some(solve_a),
    b: None,
};

fn solve_a(input: String) -> String {
    let map = parse(input).expect("invalid input");

    let squares = count_squares(map);

    squares.to_string()
}

enum Grid {
    Tree,
    Empty,
}

impl Grid {
    fn from_char(x: char) -> Result<Grid, char> {
        match x {
            '#' => Ok(Grid::Tree),
            '.' => Ok(Grid::Empty),
            _ => Err(x),
        }
    }

    fn is_tree(&self) -> bool {
        match self {
            Grid::Tree => true,
            Grid::Empty => false,
        }
    }
}

fn parse(input: String) -> Result<Vec<Vec<Grid>>, char> {
    input.lines().map(parse_row).collect()
}

fn parse_row(input: &str) -> Result<Vec<Grid>, char> {
    input.chars().map(Grid::from_char).collect()
}

fn count_squares(map: Vec<Vec<Grid>>) -> u32 {
    let mut res: u32 = 0;

    for i in 0..map.len() {
        let row = &map[i];
        #[allow(clippy::needless_range_loop)]
        for j in 0..row.len() {
            if row[j].is_tree() {
                res += count_squares_on(&map, i, j);
            }
        }
    }

    res
}

fn count_squares_on(map: &[Vec<Grid>], start_i: usize, start_j: usize) -> u32 {
    let mut res: u32 = 0;

    let max_value = std::cmp::min(map.len() - start_i, map[start_i].len() - start_j);

    for i in 1..max_value {
        if map[start_i][start_j + i].is_tree()
            && map[start_i + i][start_j].is_tree()
            && map[start_i + i][start_j + i].is_tree()
        {
            res += 1
        }
    }

    res
}
