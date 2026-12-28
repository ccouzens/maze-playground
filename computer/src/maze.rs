pub mod printers;
use printers::{BitmapRenderer, BlockPrinter, BoxDrawingPrinter};

pub mod generators;
/// A rectangular grid of cells with passageways or walls connecting or isolating them in the 4 cardinal directions
///
/// The top left corner cell has coordinates x=0, y=0.
/// The top right corner cell has coordinates x=width-1, y=0.
/// The bottom left corner cell has coordinates x=0, y=height-1.
/// The bottom right corner cell has coordinates x=width-1, y=height-1.
pub struct Maze {
    width: usize,
    height: usize,

    /// Array of bools representing walls. `true` is a wall. `false` is a passage.
    ///
    /// Walls are indexed as per below. There are `width * (height -1)` horizontal walls and `(width -1) * height` vertical walls for a total of `2 * width * height - width - height`.
    ///
    /// ```text
    /// ┌───┬───┬───┐
    /// │   │   │   │
    /// │   6   9   │
    /// ├─0─┬─2─┬─4─┤
    /// │   │   │   │
    /// │   7  10   │
    /// ├─1─┬─3─┬─5─┤
    /// │   │   │   │
    /// │   8  11   │
    /// └───┴───┴───┘
    /// ```
    walls: Vec<bool>,

    /// Array of indices representing the user's path through the maze.
    ///
    /// The first entry in the bottom left corner and if they solve it the last entry will be the top right corner.
    /// If the user backtracks, then entries are popped from the end.
    /// If the user progresses forwards, then new entries are pushed to the end.
    path: Vec<(usize, usize)>,
}
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MazeNewError {
    #[error("inputs exceed index")]
    Large,
}

impl Maze {
    pub fn new(width: usize, height: usize) -> Result<Self, MazeNewError> {
        if width == 0 || height == 0 {
            return Ok(Self {
                width: 0,
                height: 0,
                walls: vec![],
                path: vec![],
            });
        }
        let wall_size = usize::checked_add(
            usize::checked_mul(width, height - 1).ok_or(MazeNewError::Large)?,
            usize::checked_mul(width - 1, height).ok_or(MazeNewError::Large)?,
        )
        .ok_or(MazeNewError::Large)?;

        Ok(Self {
            width,
            height,
            walls: vec![true; wall_size],
            path: vec![(0, height - 1)],
        })
    }

    pub fn as_block_printer(&'_ self) -> BlockPrinter<'_> {
        BlockPrinter { maze: self }
    }

    pub fn as_box_drawing_printer(&'_ self) -> BoxDrawingPrinter<'_> {
        BoxDrawingPrinter { maze: self }
    }

    pub fn as_bitmap_printer(&'_ self) -> BitmapRenderer<'_> {
        BitmapRenderer { maze: self }
    }

    /// Create an SVG path representing the walls of this maze in cell coordinates,
    /// with `(0, 0)` at the top left and `(width, height)` at the bottom right.
    /// https://developer.mozilla.org/en-US/docs/Web/SVG/Attribute/d#path_commands
    pub fn walls_to_svg_path(&self) -> String {
        let mut output = String::new();

        // vertical walls
        for x in 0..=self.width {
            let mut y = 0;
            while y < self.height {
                let y1 = y;

                while self.displayed_as_vertical_wall(x, y) {
                    y += 1;
                }

                if y1 != y {
                    output.push('M');
                    push_usize(&mut output, x);
                    output.push(' ');
                    push_usize(&mut output, y1);
                    output.push('V');
                    push_usize(&mut output, y);
                }

                y += 1;
            }
        }

        // horizontal walls
        for y in 0..=self.height {
            let mut x = 0;
            while x < self.width {
                let x1 = x;

                while self.displayed_as_horizontal_wall(x, y) {
                    x += 1;
                }

                if x1 != x {
                    output.push('M');
                    push_usize(&mut output, x1);
                    output.push(' ');
                    push_usize(&mut output, y);
                    output.push('H');
                    push_usize(&mut output, x);
                }

                x += 1;
            }
        }

        output
    }

    pub fn path_to_svg_path(&self) -> String {
        if self.width == 0 || self.height == 0 {
            return String::new();
        }

        let mut output = String::from("M0 ");
        push_half(&mut output, self.height - 1);

        // `None` represents the virtual entry point immediately left of `(0, height - 1)`.
        let mut prev: Option<(usize, usize)> = None;
        let mut path_iter = self.path.iter().copied().peekable();
        while let Some(cell) = path_iter.next() {
            let is_corner = match path_iter.peek() {
                Some(&next) => {
                    let prev_y = prev.map_or(self.height - 1, |p| p.1);
                    let same_col = prev.is_some_and(|p| p.0 == next.0);
                    let same_row = prev_y == next.1;
                    !same_col && !same_row
                }
                None => true,
            };

            if is_corner {
                if prev.is_none_or(|p| p.0 != cell.0) {
                    output.push('H');
                    push_half(&mut output, cell.0);
                } else {
                    output.push('V');
                    push_half(&mut output, cell.1);
                }
                prev = Some(cell);
            }
        }

        if self.path.last().copied() == Some((self.width - 1, 0)) {
            output.push('H');
            push_usize(&mut output, self.width);
        }

        output
    }

    fn wall_index_between(
        &self,
        cell_a_x: usize,
        cell_a_y: usize,
        cell_b_x: usize,
        cell_b_y: usize,
    ) -> Option<usize> {
        if cell_a_x >= self.width
            || cell_b_x >= self.width
            || cell_a_y >= self.height
            || cell_b_y >= self.height
        {
            return None;
        }
        if cell_a_x == cell_b_x {
            // Down from cell a
            if cell_a_y + 1 == cell_b_y {
                return Some(cell_a_y + cell_a_x * (self.height - 1));
            }
            // Up from cell a
            if cell_a_y == cell_b_y + 1 {
                return Some(cell_b_y + cell_a_x * (self.height - 1));
            }
        }

        if cell_a_y == cell_b_y {
            let horizontal_wall_offset = self.width * (self.height - 1);
            // Right from cell a
            if cell_a_x + 1 == cell_b_x {
                return Some(horizontal_wall_offset + cell_a_y + cell_a_x * self.height);
            }
            // Left from cell a
            if cell_a_x == cell_b_x + 1 {
                return Some(horizontal_wall_offset + cell_a_y + cell_b_x * self.height);
            }
        }
        None
    }

    fn move_to_neighbour(&mut self, cell_x: usize, cell_y: usize) -> bool {
        if self.path.iter().nth_back(1).cloned() == Some((cell_x, cell_y)) {
            self.path.pop();
            true
        } else if let Some(&(cx, cy)) = self.path.last() {
            if self.is_connected_pair(cell_x, cell_y, cx, cy) {
                self.path.push((cell_x, cell_y));
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn move_to_cell(&mut self, new_x: usize, new_y: usize) -> bool {
        use std::cmp::Ordering::*;
        if let Some(&(x, y)) = self.path.last() {
            let (direction, mut steps) = match (
                x.abs_diff(new_x).cmp(&y.abs_diff(new_y)),
                x.cmp(&new_x),
                y.cmp(&new_y),
            ) {
                (_, Equal, Equal) => return true,
                (Greater, Greater, _) => (3, x - new_x),
                (Greater, Less, _) => (1, new_x - x),
                (Less, _, Greater) => (0, y - new_y),
                (Less, _, Less) => (2, new_y - y),
                (_, _, _) => return false,
            };
            while self.move_direction(direction) && steps > 1 {
                steps -= 1;
            }
            true
        } else {
            false
        }
    }

    pub fn move_direction(&mut self, direction: u32) -> bool {
        if let Some(&(x, y)) = self.path.last() {
            let (x, y) = match direction {
                0 => (x, y.saturating_sub(1)),
                1 => (x + 1, y),
                2 => (x, y + 1),
                3 => (x.saturating_sub(1), y),
                _ => (x, y),
            };
            self.move_to_neighbour(x, y)
        } else {
            false
        }
    }

    pub fn is_solved(&self) -> bool {
        self.path.last().cloned() == Some((self.width - 1, 0))
    }

    fn is_connected_pair(
        &self,
        cell_a_x: usize,
        cell_a_y: usize,
        cell_b_x: usize,
        cell_b_y: usize,
    ) -> bool {
        let wall_index = self.wall_index_between(cell_a_x, cell_a_y, cell_b_x, cell_b_y);
        match wall_index {
            None => false,
            Some(i) => !self.walls[i],
        }
    }

    fn displayed_as_horizontal_wall(&self, x: usize, y: usize) -> bool {
        if x >= self.width {
            return false;
        }
        match y {
            0 => true,
            _ if y < self.height => !self.is_connected_pair(x, y - 1, x, y),
            _ if y == self.height => true,
            _ => false,
        }
    }

    fn displayed_as_vertical_wall(&self, x: usize, y: usize) -> bool {
        if y >= self.height {
            return false;
        }
        match x {
            0 => y + 1 != self.height,
            _ if x < self.width => !self.is_connected_pair(x - 1, y, x, y),
            _ if x == self.width => y != 0,
            _ => false,
        }
    }

    pub fn connect_pair(
        &mut self,
        cell_a_x: usize,
        cell_a_y: usize,
        cell_b_x: usize,
        cell_b_y: usize,
    ) -> bool {
        let wall_index = self.wall_index_between(cell_a_x, cell_a_y, cell_b_x, cell_b_y);
        match wall_index {
            None => false,
            Some(i) => {
                self.walls[i] = false;
                true
            }
        }
    }

    pub fn every_cell(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let width = self.width;
        let height = self.height;

        (0..(width * height)).map(move |i| (i % width, i / width))
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn walls(&self) -> &[bool] {
        &self.walls
    }
}

fn push_usize(output: &mut String, mut value: usize) {
    const MAX_DIGITS: usize = usize::MAX.ilog10() as usize + 1;
    let mut buf = [0u8; MAX_DIGITS];
    let mut start = buf.len();
    for (i, slot) in buf.iter_mut().enumerate().rev() {
        *slot = b'0' + (value % 10) as u8;
        value /= 10;
        start = i;
        if value == 0 {
            break;
        }
    }
    for &byte in &buf[start..] {
        output.push(byte as char);
    }
}

fn push_half(output: &mut String, whole: usize) {
    push_usize(output, whole);
    output.push_str(".5");
}

#[cfg(test)]
mod test {
    use super::Maze;

    fn horizontal_zig() -> Maze {
        let mut maze = Maze::new(3, 2).unwrap();
        maze.connect_pair(0, 1, 0, 0);
        maze.connect_pair(0, 0, 1, 0);
        maze.connect_pair(1, 0, 1, 1);
        maze.connect_pair(1, 1, 2, 1);
        maze.connect_pair(2, 1, 2, 0);
        maze
    }

    #[test]
    fn test_print_horizontal_zig() {
        let expected = r"
███████
█   █  
█ █ █ █
  █   █
███████
"
        .trim_start();

        assert_eq!(expected, format!("{}", horizontal_zig().as_block_printer()));
    }

    #[test]
    fn test_walls_to_svg_path() {
        let maze = horizontal_zig();
        assert_eq!(
            maze.walls_to_svg_path(),
            "M0 0V1M1 1V2M2 0V1M3 1V2M0 0H3M0 2H3"
        );
    }

    #[test]
    fn test_path_to_svg_path_start_and_solved() {
        let mut maze = horizontal_zig();
        assert_eq!(maze.path_to_svg_path(), "M0 1.5H0.5");

        assert!(maze.move_to_cell(0, 0));
        assert!(maze.move_to_cell(1, 0));
        assert_eq!(maze.path_to_svg_path(), "M0 1.5H0.5V0.5H1.5");

        assert!(maze.move_to_cell(1, 1));
        assert!(maze.move_to_cell(2, 1));
        assert!(maze.move_to_cell(2, 0));
        assert_eq!(maze.path_to_svg_path(), "M0 1.5H0.5V0.5H1.5V1.5H2.5V0.5H3");
    }

    #[test]
    fn test_path_to_svg_path_straight_from_entry() {
        let mut maze = Maze::new(3, 2).unwrap();
        maze.connect_pair(0, 1, 1, 1);
        assert!(maze.move_to_cell(1, 1));
        assert_eq!(maze.path_to_svg_path(), "M0 1.5H1.5");
    }
}
