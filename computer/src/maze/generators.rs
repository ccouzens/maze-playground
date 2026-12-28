use alloc::vec;
use rand::RngExt;

use super::Maze;

pub fn generate_maze_with_binary_tree_algorithm(
    rng: &mut impl rand::Rng,
    width: usize,
    height: usize,
) -> Maze {
    let mut maze = Maze::new(width, height).unwrap();
    for (x, y) in maze.every_cell() {
        match (x == width - 1, y == 0) {
            (true, true) => {}
            (false, true) => {
                maze.connect_pair(x, 0, x + 1, 0);
            }
            (true, false) => {
                maze.connect_pair(x, y, x, y - 1);
            }
            (false, false) => {
                let go_up = rng.random();
                maze.connect_pair(
                    x,
                    y,
                    x + if go_up { 0 } else { 1 },
                    y - if go_up { 1 } else { 0 },
                );
            }
        }
    }

    maze
}

pub fn generate_maze_with_sidewinder_algorithm(
    rng: &mut impl rand::Rng,
    width: usize,
    height: usize,
) -> Maze {
    let mut maze = Maze::new(width, height).unwrap();

    for x in 0..width - 1 {
        maze.connect_pair(x, 0, x + 1, 0);
    }

    for y in 1..height {
        let mut block_start = 0;
        for x in 0..width {
            let extend = x != width - 1 && rng.random();
            if extend {
                maze.connect_pair(x, y, x + 1, y);
            } else {
                let up_cell = rng.random_range(block_start..=x);
                maze.connect_pair(up_cell, y, up_cell, y - 1);
                block_start = x + 1;
            }
        }
    }

    maze
}

fn random_neighbour(
    rng: &mut impl rand::Rng,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> (usize, usize) {
    let mut candidates = [None; 4];
    let mut len = 0;
    if x > 0 {
        candidates[0] = Some((x - 1, y));
        len += 1;
    }
    if y > 0 {
        candidates[1] = Some((x, y - 1));
        len += 1;
    }
    if x + 1 < width {
        candidates[2] = Some((x + 1, y));
        len += 1;
    }
    if y + 1 < height {
        candidates[3] = Some((x, y + 1));
        len += 1;
    }
    candidates
        .iter()
        .filter_map(|c| *c)
        .nth(rng.random_range(0..len))
        .unwrap()
}

pub fn generate_maze_with_aldous_broder(
    rng: &mut impl rand::Rng,
    width: usize,
    height: usize,
) -> Maze {
    let mut maze = Maze::new(width, height).unwrap();
    let total_cells = width * height;
    let mut visited = vec![false; total_cells];

    let mut cell = (rng.random_range(0..width), rng.random_range(0..height));
    visited[cell.1 * width + cell.0] = true;
    let mut visited_count = 1;

    while visited_count != total_cells {
        let next_cell = random_neighbour(rng, cell.0, cell.1, width, height);
        let next_idx = next_cell.1 * width + next_cell.0;
        if !visited[next_idx] {
            visited[next_idx] = true;
            visited_count += 1;
            maze.connect_pair(cell.0, cell.1, next_cell.0, next_cell.1);
        }
        cell = next_cell;
    }
    maze
}

fn nth_unvisited(unvisited: &[bool], width: usize, n: usize) -> (usize, usize) {
    let idx = unvisited
        .iter()
        .enumerate()
        .filter(|&(_, &is_unvisited)| is_unvisited)
        .nth(n)
        .unwrap()
        .0;
    (idx % width, idx / width)
}

pub fn generate_maze_with_wilsons_algorithm(
    rng: &mut impl rand::Rng,
    width: usize,
    height: usize,
) -> Maze {
    let mut maze = Maze::new(width, height).unwrap();
    let mut unvisited_count = width * height;
    let mut unvisited = vec![true; unvisited_count];
    let first = nth_unvisited(&unvisited, width, rng.random_range(0..unvisited_count));
    unvisited[first.1 * width + first.0] = false;
    unvisited_count -= 1;

    while unvisited_count > 0 {
        let mut cell = nth_unvisited(&unvisited, width, rng.random_range(0..unvisited_count));
        let mut path = vec![cell];
        while unvisited[cell.1 * width + cell.0] {
            cell = random_neighbour(rng, cell.0, cell.1, width, height);
            if let Some(position) = path.iter().position(|&c| c == cell) {
                path.truncate(position + 1);
            } else {
                path.push(cell);
            }
        }

        for (a, b) in path.iter().zip(path.iter().skip(1)) {
            maze.connect_pair(a.0, a.1, b.0, b.1);
            let idx = a.1 * width + a.0;
            if unvisited[idx] {
                unvisited[idx] = false;
                unvisited_count -= 1;
            }
        }
    }

    maze
}
