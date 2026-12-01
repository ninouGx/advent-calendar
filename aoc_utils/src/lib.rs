mod direction;
mod display;
mod grid;
mod position;
mod registry;

pub use direction::Direction;
pub use display::{clear_screen_and_move_cursor, display_grid, display_grid_animated};
pub use grid::Grid;
pub use position::Position;
pub use registry::{Day, Solver, Year, trailing_number};

/// Creates all unique pairs from a slice of items.
/// Returns a vector of tuples containing references to pairs of items.
///
/// # Example
/// ```
/// let items = vec![1, 2, 3];
/// let pairs = aoc_utils::create_pairs(&items);
/// assert_eq!(pairs, vec![(&1, &2), (&1, &3), (&2, &3)]);
/// ```
pub fn create_pairs<T>(items: &[T]) -> Vec<(&T, &T)> {
    let mut pairs = Vec::new();
    for i in 0..items.len() {
        for j in i + 1..items.len() {
            pairs.push((&items[i], &items[j]));
        }
    }
    pairs
}
