mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;
mod d07;
mod d08;
mod d09;
mod d10;
mod d11;
mod d12;

pub fn get_days() -> Vec<Box<dyn Day>> {
    vec![
        Box::new(d01::D01),
        Box::new(d02::D02),
        Box::new(d03::D03),
        Box::new(d04::D04),
        Box::new(d05::D05),
        Box::new(d06::D06),
        Box::new(d07::D07),
        Box::new(d08::D08),
        Box::new(d09::D09),
        Box::new(d10::D10),
        Box::new(d11::D11),
        Box::new(d12::D12),
    ]
}

pub trait Day {
    fn problem(&self) -> &'static str;
    fn input(&self) -> &'static str;
    fn part1(&self, input: &String) -> usize;
    fn part2(&self, input: &String) -> usize;
}
