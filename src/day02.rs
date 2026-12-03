use crate::solve::DayImpl;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
}

const NUMBER_OF_COLORS: i32 = 6;

impl Color {
    fn from_char(x: char) -> Option<Color> {
        match x {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }

    const fn position(&self) -> i32 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    const fn jump(&self, target: &Color) -> i32 {
        let difference = target.position() - self.position();
        match difference {
            x if x > 0 => x,
            _ => difference + NUMBER_OF_COLORS,
        }
    }
}

fn parse(input: String) -> Result<Vec<Color>, String> {
    input.chars().try_fold(Vec::new(), |mut acc, x| {
        acc.push(Color::from_char(x).ok_or(format!("Invalid color {}", x))?);
        Ok(acc)
    })
}

fn calculate_distance(instructions: Vec<Color>) -> i32 {
    let (sum, _) = instructions
        .into_iter()
        .fold((0i32, Color::Red), |(acc, current_color), c| {
            (acc + current_color.jump(&c), c)
        });

    sum
}

fn solve_a(input: String) -> String {
    let instructions = parse(input.trim_end().to_string()).expect("Invalid color");
    let sum = calculate_distance(instructions);

    sum.to_string()
}

fn solve_b(input: String) -> String {
    let mut instructions = parse(input.trim_end().to_string()).expect("Invalid color");
    instructions.sort();

    let sum = calculate_distance(instructions);

    sum.to_string()
}

pub const IMPL: DayImpl = DayImpl {
    a: Some(solve_a),
    b: Some(solve_b),
};
