/// Solution for Day 1
///
/// This module contains the logic for solving both parts of day 1.
/// Tests are included in this file using #[cfg(test)].
use std::collections::HashMap;

pub fn part1(input: &str) -> u32 {
    let numbers = input.lines().map(|line| line.parse().unwrap()).collect();
    let count = count(numbers);
    let max = max(count, 3);

    let mut multiplied = 1;
    for m in max {
        multiplied *= m
    }
    multiplied
}

/// Takes a vector as input and count the number of appearances of each number.
/// Returns a hashmap.
pub fn count(input: Vec<u32>) -> HashMap<u32, u32> {
    let mut numbers_count = HashMap::new();
    for number in input {
        numbers_count.entry(number).or_insert(0);
        numbers_count.insert(number, numbers_count[&number] + 1);
    }
    numbers_count
}

pub fn max(count: HashMap<u32, u32>, n: usize) -> Vec<u32> {
    // 1. HashMap -> Vec of tuples
    let mut pairs: Vec<(u32, u32)> = count.into_iter().collect();
    // 2. Sort by count, highest first.
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    // 3. Keep the first n
    pairs
        .into_iter()
        .take(n)
        .map(|(number, _)| number)
        .collect()
}

pub fn min(count: HashMap<u32, u32>, n: usize) -> Vec<u32> {
    // 1. HashMap -> Vec of tuples
    let mut pairs: Vec<(u32, u32)> = count.into_iter().collect();
    // 2. Sort by count, highest first.
    pairs.sort_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));

    // 3. Keep the first n
    pairs
        .into_iter()
        .take(n)
        .map(|(number, _)| number)
        .collect()
}

pub fn part2(input: &str) -> u32 {
    let numbers = input.lines().map(|line| line.parse().unwrap()).collect();
    let count = count(numbers);
    let min = min(count, 3);

    let mut multiplied = 1;
    for m in min {
        multiplied *= m
    }
    multiplied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let path = format!("{}/inputs/day01_test.txt", env!("CARGO_MANIFEST_DIR"));
        let input = std::fs::read_to_string(path).unwrap();
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_count() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let output = HashMap::from([(57, 6), (55, 1), (76, 4), (78, 3), (45, 2), (43, 5)]);
        assert_eq!(count(input), output)
    }

    #[test]
    fn test_max() {
        let counts = HashMap::from([(1, 5), (2, 1), (3, 4), (4, 4), (5, 2)]);
        assert_eq!(max(counts, 3), vec![1, 3, 4]);
    }
    #[test]
    fn test_part2() {
        let path = format!("{}/inputs/day01_test.txt", env!("CARGO_MANIFEST_DIR"));
        let input = std::fs::read_to_string(path).unwrap();
        assert_eq!(part2(&input), 193050);
    }
}
