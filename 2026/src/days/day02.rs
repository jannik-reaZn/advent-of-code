/// Solution for Day 2
///
/// This module contains the logic for solving both parts of day 2.
/// Tests are included in this file using #[cfg(test)].

#[derive(Clone, Copy)]
pub enum Colors {
    R, // red
    O, // orange
    Y, // yellow
    G, // green
    B, // blue
    V, // violet
}

impl Colors {
    pub fn distance(from: Colors, to: Colors) -> i32 {
        let diff = to as i32 - from as i32;
        if diff <= 0 {
            return diff + 6;
        }
        diff
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Colors::R),
            'o' => Some(Colors::O),
            'y' => Some(Colors::Y),
            'g' => Some(Colors::G),
            'b' => Some(Colors::B),
            'v' => Some(Colors::V),
            _ => None,
        }
    }
}

pub fn part1(input: &str) -> i32 {
    let mut total_distance = 0;
    let mut from = Colors::R;
    for c in input.trim().chars() {
        let to = Colors::from_char(c).expect("invalid color in input");
        total_distance += Colors::distance(from, to);
        from = to;
    }
    total_distance
}

pub fn part2(input: &str) -> i32 {
    // TODO: Implement part 2
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(Colors::R, Colors::R, 6)]
    #[case(Colors::R, Colors::O, 1)]
    #[case(Colors::B, Colors::G, 5)]
    #[case(Colors::V, Colors::R, 1)]
    fn test_color_distance(#[case] from: Colors, #[case] to: Colors, #[case] distance: i32) {
        assert_eq!(Colors::distance(from, to), distance);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] distance: i32) {
        assert_eq!(part1(input), distance);
    }

    #[test]
    fn test_part2_example() {
        let input = "your test input here";
        assert_eq!(part2(input), 0);
    }
}
