use std::collections::HashMap;

/// Solution for Day 2
///
/// This module contains the logic for solving both parts of day 2.
/// Tests are included in this file using #[cfg(test)].

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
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

    pub fn max_distance(colors: &HashMap<Colors, i32>, from: Colors) -> Option<(Colors, i32)> {
        colors
            .keys()
            .map(|&to| (to, Colors::distance(from, to)))
            .max_by_key(|&(_, distance)| distance)
    }

    pub fn count_colors(colors: Vec<char>) -> HashMap<Colors, i32> {
        let mut colors_count = HashMap::new();
        for c in colors {
            let color = Colors::from_char(c).expect("Invalid color");
            colors_count.entry(color).or_insert(0);
            colors_count.insert(color, colors_count[&color] + 1);
        }
        colors_count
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
    let mut total_distance = 0;
    let mut from = Colors::R;
    let colors: Vec<char> = input.trim().chars().collect();
    let mut count = Colors::count_colors(colors);
    while !count.is_empty() {
        let Some((color, dist)) = Colors::max_distance(&count, from) else {
            break;
        };
        total_distance += dist;
        from = color;

        let remaining = count.get_mut(&color).expect("color must be in map");
        *remaining -= 1;
        if *remaining == 0 {
            count.remove(&color);
        }
    }
    total_distance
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

    #[rstest]
    #[case(vec!['v', 'v', 'v'], HashMap::from([(Colors::V, 3)]))]
    #[case(vec!['v', 'v', 'r'], HashMap::from([(Colors::V, 2), (Colors::R, 1)]))]
    fn test_count_colors(#[case] colors: Vec<char>, #[case] color_count: HashMap<Colors, i32>) {
        assert_eq!(Colors::count_colors(colors), color_count);
    }

    #[rstest]
    #[case(HashMap::new(), Colors::R, None)]
    #[case(HashMap::from([(Colors::O, 1)]), Colors::R, Some((Colors::O, 1)))]
    #[case(HashMap::from([(Colors::O, 1), (Colors::V, 1)]), Colors::R, Some((Colors::V, 5)))]
    #[case(HashMap::from([(Colors::R, 1), (Colors::O, 3)]), Colors::R, Some((Colors::R, 6)))]
    fn test_max_distance(
        #[case] colors: HashMap<Colors, i32>,
        #[case] from: Colors,
        #[case] expected: Option<(Colors, i32)>,
    ) {
        assert_eq!(Colors::max_distance(&colors, from), expected);
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] distance: i32) {
        assert_eq!(part2(input), distance);
    }
}
