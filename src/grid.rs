use macroquad::prelude::*;
use crate::pieces::Tetromino;

pub const COLS: usize = 10;
pub const ROWS: usize = 20;

// Check collision with walls or existing blocks
pub fn check_collision(
    grid: &[[Option<Color>; COLS]; ROWS],
    piece: &Tetromino,
    x: i32,
    y: i32,
) -> bool {
    for &(bx, by) in &piece.shape {
        let gx = x + bx;
        let gy = y + by;

        if gx < 0 || gx >= COLS as i32 || gy >= ROWS as i32 {
            return true;
        }
        if gy >= 0 && grid[gy as usize][gx as usize].is_some() {
            return true;
        }
    }
    false
}

// Clear full rows
pub fn clear_full_rows(grid: &mut [[Option<Color>; COLS]; ROWS]) -> u32 {
    let mut cleared = 0;
    let mut y = ROWS as i32 - 1;
    while y >= 0 {
        if grid[y as usize].iter().all(|&cell| cell.is_some()) {
            for row in (1..=y as usize).rev() {
                grid[row] = grid[row-1];
            }
            grid[0] = [None; COLS];
            cleared += 1;
        } else {
            y -= 1;
        }
    }
    cleared
}
