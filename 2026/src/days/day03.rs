//! Solution for Day 3
//!
//! This module contains the logic for solving both parts of day 3.
//! Tests are included in this file using #[cfg(test)].

use std::cmp;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinate {
    row: usize,
    column: usize,
}

pub fn part1(input: &str) -> u32 {
    let forest: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut squares: u32 = 0;
    let row_count = forest.len();
    let col_count = forest[0].len();

    for square_length in 1..cmp::min(row_count, col_count) {
        for row in forest.iter().enumerate() {
            for col in row.1.iter().enumerate() {
                let coordinate = Coordinate {
                    row: row.0,
                    column: col.0,
                };

                if (coordinate.row + square_length >= row_count)
                    || (coordinate.column + square_length >= col_count)
                {
                    break;
                }

                if has_tree_in_corners(&forest, coordinate, square_length + 1) {
                    squares += 1
                } else {
                    continue;
                }
            }
        }
    }

    squares
}

pub fn has_tree_in_corners(
    forest: &Vec<Vec<char>>,
    top_left_coordinate: Coordinate,
    square_length: usize,
) -> bool {
    let tree = '#';
    // square_length counts cells, so the far corner is one cell less away
    let offset = square_length - 1;
    let top_left = forest[top_left_coordinate.row][top_left_coordinate.column];
    let top_right = forest[top_left_coordinate.row][top_left_coordinate.column + offset];
    let bottom_left = forest[top_left_coordinate.row + offset][top_left_coordinate.column];
    let bottom_right =
        forest[top_left_coordinate.row + offset][top_left_coordinate.column + offset];

    if (top_left == tree) && (top_right == tree) && (bottom_left == tree) && (bottom_right == tree)
    {
        return true;
    }
    false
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
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_part1_example(#[case] input: &str, #[case] nof_squares: u32) {
        assert_eq!(part1(input), nof_squares);
    }

    #[rstest]
    #[case(vec![
        vec!['#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['#', '.', '.', '.', '#'],
    ], true)]
    #[case(vec![
        vec!['#', '.', '.', '.', '#'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
        vec!['.', '.', '.', '.', '.'],
    ], false)]
    fn test_has_tree_in_corner(#[case] input: Vec<Vec<char>>, #[case] expected: bool) {
        assert_eq!(
            has_tree_in_corners(&input, Coordinate { row: 0, column: 0 }, 5),
            expected
        );
    }

    #[test]
    fn test_part2_example() {
        let input = "your test input here";
        assert_eq!(part2(input), 0); // Replace with expected result
    }
}
