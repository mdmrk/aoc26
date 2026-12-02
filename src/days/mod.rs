mod d01;
mod d02;

pub fn get_days() -> Vec<Box<dyn Day>> {
    vec![Box::new(d01::D01), Box::new(d02::D02)]
}

pub trait Day {
    fn problem(&self) -> &'static str;
    fn input(&self) -> &'static str;
    fn part1(&self, input: &String) -> usize;
    fn part2(&self, input: &String) -> usize;
}
