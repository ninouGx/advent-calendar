use crate::{ Direction, Position };
use std::{ fmt::Display, str::FromStr };

pub struct Grid {
    pub data: Vec<char>,
    pub cols: usize, // x - left -> right
    pub rows: usize, // y - top -> bottom
}

impl Grid {
    pub fn is_pos_valid(&self, pos: &Position) -> bool {
        pos.x >= 0 && pos.y >= 0 && (pos.x as usize) < self.cols && (pos.y as usize) < self.rows
    }

    pub fn get_index(&self, pos: &Position) -> Option<usize> {
        if !self.is_pos_valid(pos) {
            return None;
        }
        let index = (pos.y as usize) * self.cols + (pos.x as usize);
        Some(index)
    }

    pub fn get(&self, pos: &Position) -> Option<char> {
        let index = self.get_index(pos)?;
        Some(self.data[index])
    }

    pub fn get_position_index(&self, index: usize) -> Position {
        let x = (index % self.cols) as i32;
        let y = (index / self.cols) as i32;
        Position { x, y }
    }

    pub fn set(&mut self, pos: &Position, value: char) {
        if let Some(index) = self.get_index(pos) {
            self.data[index] = value;
        }
    }

    pub fn check_position(&self, pos: &Position, dir: &Direction) -> Option<char> {
        let new_pos = pos.get_adjacent(dir);
        self.get(&new_pos)
    }

    pub fn check_all_directions(&self, pos: &Position) -> Vec<char> {
        Direction::all()
            .filter_map(|dir| self.check_position(pos, &dir))
            .collect()
    }

    // use a rotation matrix to rotate the grid depending on the angle
    //pub fn rotate

    /// Number of terminal lines the `Display` output occupies.
    /// The caller needs this to redraw a frame in place.
    pub fn display_height(&self) -> usize {
        // header + top border + rows + bottom border
        self.rows + 3
    }

    /// Draw the grid over the previous frame to show an evolution.
    /// Clear the screen, home the cursor, then print the grid.
    /// Call this in a loop. Each call overwrites the last frame.
    pub fn draw_frame(&self) {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        // ESC[2J clears the screen. ESC[H homes the cursor top-left.
        let _ = write!(out, "\x1b[2J\x1b[H{self}");
        // stdout is block-buffered. Flush so the frame shows now.
        let _ = out.flush();
    }

    /// Draw the grid over the previous frame without clearing the screen.
    /// Keep this for scrollback. Print the grid once before the loop.
    /// Each call moves the cursor up over the last frame, then redraws.
    pub fn redraw_in_place(&self) {
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        // ESC[<n>A moves the cursor up n lines.
        let _ = write!(out, "\x1b[{}A{self}", self.display_height());
        let _ = out.flush();
    }
}

impl FromStr for Grid {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cols = s
            .lines()
            .next()
            .map(|l| l.len())
            .unwrap_or(0);
        let rows = s.lines().count();

        if rows == 0 {
            return Err("Empty grid".to_string());
        }

        let data: Vec<char> = s
            .lines()
            .flat_map(|line| line.chars())
            .collect();

        Ok(Grid { data, rows, cols })
    }
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // State header, then the grid inside a box border.
        writeln!(f, "Grid {}×{} ({} cells)", self.rows, self.cols, self.data.len())?;
        writeln!(f, "┌{}┐", "─".repeat(self.cols))?;
        for y in 0..self.rows {
            let start = y * self.cols;
            let row: String = self.data[start..start + self.cols].iter().collect();
            writeln!(f, "│{row}│")?;
        }
        write!(f, "└{}┘", "─".repeat(self.cols))?;
        Ok(())
    }
}
