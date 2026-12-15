//! Solution for Day 2
//!
//! This module contains the logic for solving both parts of day 2.
//! Tests are included in this file using #[cfg(test)].

use std::collections::HashMap;

const COLOR_COUNT: i32 = 6;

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
    pub fn distance(self, to: Colors) -> i32 {
        let diff = to as i32 - self as i32;
        // Wrap onto 1..=COLOR_COUNT: shift down by 1 so rem_euclid yields 0..COLOR_COUNT,
        // then shift back up, so a diff of 0 means a full loop (COLOR_COUNT), not 0.
        (diff - 1).rem_euclid(COLOR_COUNT) + 1
    }

    pub fn max_distance(colors: &HashMap<Colors, i32>, from: Colors) -> Option<(Colors, i32)> {
        colors
            .keys()
            .map(|&to| (to, from.distance(to)))
            .max_by_key(|&(_, distance)| distance)
    }

    pub fn count_colors(colors: &str) -> Result<HashMap<Colors, i32>, String> {
        let mut colors_count = HashMap::new();
        for c in colors.chars() {
            let color = Colors::try_from(c)?;
            *colors_count.entry(color).or_insert(0) += 1;
        }
        Ok(colors_count)
    }
}

impl TryFrom<char> for Colors {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Colors::R),
            'o' => Ok(Colors::O),
            'y' => Ok(Colors::Y),
            'g' => Ok(Colors::G),
            'b' => Ok(Colors::B),
            'v' => Ok(Colors::V),
            _ => Err(format!("The character {value} is not a valid color")),
        }
    }
}

pub fn part1(input: &str) -> Result<i32, String> {
    let mut total_distance = 0;
    let mut from = Colors::R;
    for c in input.trim().chars() {
        let to = Colors::try_from(c)?;
        total_distance += from.distance(to);
        from = to;
    }
    Ok(total_distance)
}

pub fn part2(input: &str) -> Result<i32, String> {
    let mut total_distance = 0;
    let mut from = Colors::R;
    let mut count = Colors::count_colors(input.trim())?;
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
    Ok(total_distance)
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
        assert_eq!(from.distance(to), distance);
    }

    #[rstest]
    #[case('r', Ok(Colors::R))]
    #[case('v', Ok(Colors::V))]
    #[case('x', Err("The character x is not a valid color".to_string()))]
    #[case('R', Err("The character R is not a valid color".to_string()))]
    fn test_try_from(#[case] c: char, #[case] expected: Result<Colors, String>) {
        assert_eq!(Colors::try_from(c), expected);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] distance: i32) {
        assert_eq!(part1(input), Ok(distance));
    }

    #[test]
    fn test_part1_invalid_input() {
        assert_eq!(
            part1("rox"),
            Err("The character x is not a valid color".to_string())
        );
    }

    #[test]
    fn test_count_colors_invalid_input() {
        assert_eq!(
            Colors::count_colors("rox"),
            Err("The character x is not a valid color".to_string())
        );
    }

    #[rstest]
    #[case("vvv", HashMap::from([(Colors::V, 3)]))]
    #[case("vvr", HashMap::from([(Colors::V, 2), (Colors::R, 1)]))]
    fn test_count_colors(#[case] colors: &str, #[case] color_count: HashMap<Colors, i32>) {
        assert_eq!(Colors::count_colors(colors), Ok(color_count));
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
        assert_eq!(part2(input), Ok(distance));
    }
}
