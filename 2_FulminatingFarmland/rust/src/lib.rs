pub struct Solution;

enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Solution {
    pub fn travel_distance(instructions: String) -> i32 {
        Self::calculate_distance(instructions)
    }

    pub fn rearranged_travel_distance(instructions: String) -> i32 {
        let mut sorted: Vec<char> = instructions.chars().collect();
        sorted.sort_unstable_by_key(|&instruction| {
            (-Self::get_color_position(Some(instruction))).rem_euclid(6)
        });
        let instructions: String = sorted.into_iter().collect();
        Self::calculate_distance(instructions)
    }

    fn calculate_distance(instructions: String) -> i32 {
        let mut previous = Some('r');
        let mut distance = 0;
        for instruction in instructions.chars() {
            let current = Some(instruction);
            distance += Self::get_distance(previous, current);
            previous = current;
        }
        distance
    }

    fn get_distance(previous: Option<char>, current: Option<char>) -> i32 {
        let to = Self::get_color_position(current);
        let from = Self::get_color_position(previous);
        (to - from - 1).rem_euclid(6) + 1
    }

    fn get_color_position(instruction: Option<char>) -> i32 {
        (match instruction {
            Some('r') => Color::Red,
            Some('o') => Color::Orange,
            Some('y') => Color::Yellow,
            Some('g') => Color::Green,
            Some('b') => Color::Blue,
            Some('v') => Color::Violet,
            None => panic!("Unknown color: {:?}", instruction),
            _ => panic!("Unknown color: {:?}", instruction),
        }) as i32
    }
}
