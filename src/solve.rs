pub type Solver = fn(String) -> String;

pub struct DayImpl {
    pub a: Option<Solver>,
    pub b: Option<Solver>,
}
