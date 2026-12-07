pub mod days;

/// Reads the puzzle input for the given day from `inputs/dayXX.txt`.
pub fn read_input(day: u32) -> String {
    let path = format!("{}/inputs/day{:02}.txt", env!("CARGO_MANIFEST_DIR"), day);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Failed to read {path}: {e}"))
}
