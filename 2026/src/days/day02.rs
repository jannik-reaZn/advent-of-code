//! Solution for Day 2
//!
//! This module contains the logic for solving both parts of day 2.
//! Tests are included in this file using #[cfg(test)].

use std::collections::HashMap;

const COLOR_COUNT: i32 = 6;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    fn distance(self, to: Color) -> i32 {
        let diff = to as i32 - self as i32;
        // Wrap onto 1..=COLOR_COUNT: shift down by 1 so rem_euclid yields 0..COLOR_COUNT,
        // then shift back up, so a diff of 0 means a full loop (COLOR_COUNT), not 0.
        (diff - 1).rem_euclid(COLOR_COUNT) + 1
    }

    fn max_distance(colors: &HashMap<Color, u32>, from: Color) -> Option<(Color, i32)> {
        colors
            .keys()
            .map(|&to| (to, from.distance(to)))
            .max_by_key(|&(_, distance)| distance)
    }

    fn count_colors(colors: &str) -> Result<HashMap<Color, u32>, String> {
        let mut colors_count = HashMap::new();
        for c in colors.chars() {
            let color = Color::try_from(c)?;
            *colors_count.entry(color).or_insert(0) += 1;
        }
        Ok(colors_count)
    }
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(format!("The character {value} is not a valid color")),
        }
    }
}

pub fn part1(input: &str) -> Result<i32, String> {
    let mut total_distance = 0;
    let mut from = Color::Red;
    for c in input.trim().chars() {
        let to = Color::try_from(c)?;
        total_distance += from.distance(to);
        from = to;
    }
    Ok(total_distance)
}

pub fn part2(input: &str) -> Result<i32, String> {
    let mut total_distance = 0;
    let mut from = Color::Red;
    let mut count = Color::count_colors(input.trim())?;
    while !count.is_empty() {
        let Some((color, dist)) = Color::max_distance(&count, from) else {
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
    #[case(Color::Red, Color::Red, 6)]
    #[case(Color::Red, Color::Orange, 1)]
    #[case(Color::Blue, Color::Green, 5)]
    #[case(Color::Violet, Color::Red, 1)]
    fn test_color_distance(#[case] from: Color, #[case] to: Color, #[case] distance: i32) {
        assert_eq!(from.distance(to), distance);
    }

    #[rstest]
    #[case(Color::Red, 0)]
    #[case(Color::Orange, 1)]
    #[case(Color::Yellow, 2)]
    #[case(Color::Green, 3)]
    #[case(Color::Blue, 4)]
    #[case(Color::Violet, 5)]
    fn test_color_discriminant(#[case] color: Color, #[case] expected: i32) {
        assert_eq!(color as i32, expected);
    }

    #[rstest]
    #[case('r', Ok(Color::Red))]
    #[case('v', Ok(Color::Violet))]
    #[case('x', Err("The character x is not a valid color".to_string()))]
    #[case('R', Err("The character R is not a valid color".to_string()))]
    fn test_try_from(#[case] c: char, #[case] expected: Result<Color, String>) {
        assert_eq!(Color::try_from(c), expected);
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
            Color::count_colors("rox"),
            Err("The character x is not a valid color".to_string())
        );
    }

    #[rstest]
    #[case("vvv", HashMap::from([(Color::Violet, 3)]))]
    #[case("vvr", HashMap::from([(Color::Violet, 2), (Color::Red, 1)]))]
    fn test_count_colors(#[case] colors: &str, #[case] color_count: HashMap<Color, u32>) {
        assert_eq!(Color::count_colors(colors), Ok(color_count));
    }

    #[rstest]
    #[case(HashMap::new(), Color::Red, None)]
    #[case(HashMap::from([(Color::Orange, 1)]), Color::Red, Some((Color::Orange, 1)))]
    #[case(HashMap::from([(Color::Orange, 1), (Color::Violet, 1)]), Color::Red, Some((Color::Violet, 5)))]
    #[case(HashMap::from([(Color::Red, 1), (Color::Orange, 3)]), Color::Red, Some((Color::Red, 6)))]
    fn test_max_distance(
        #[case] colors: HashMap<Color, u32>,
        #[case] from: Color,
        #[case] expected: Option<(Color, i32)>,
    ) {
        assert_eq!(Color::max_distance(&colors, from), expected);
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] distance: i32) {
        assert_eq!(part2(input), Ok(distance));
    }
}
