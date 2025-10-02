use macroquad::prelude::*;

// Define colors
pub const LIGHTBLUE: Color = Color::new(0.0, 1.0, 1.0, 1.0);
pub const YELLOW: Color = Color::new(1.0, 1.0, 0.0, 1.0);
pub const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);
pub const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
pub const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
pub const ORANGE: Color = Color::new(1.0, 0.65, 0.0, 1.0);
pub const MAGENTA: Color = Color::new(1.0, 0.0, 1.0, 1.0);

// Tetromino struct
#[derive(Clone)]
pub struct Tetromino {
    pub shape: Vec<(i32, i32)>,
    pub color: Color,
}

// All pieces
pub fn all_tetrominoes() -> Vec<Tetromino> {
    vec![
        Tetromino { shape: vec![(0,0),(1,0),(0,1),(1,1)], color: YELLOW }, // O
        Tetromino { shape: vec![(0,0),(1,0),(2,0),(1,1)], color: BLUE },   // T
        Tetromino { shape: vec![(0,0),(1,0),(1,1),(2,1)], color: GREEN },  // S
        Tetromino { shape: vec![(0,1),(1,1),(1,0),(2,0)], color: RED },    // Z
        Tetromino { shape: vec![(0,0),(0,1),(1,1),(2,1)], color: ORANGE }, // L
        Tetromino { shape: vec![(2,0),(0,1),(1,1),(2,1)], color: MAGENTA },// J
        Tetromino { shape: vec![(0,0),(1,0),(2,0),(3,0)], color: LIGHTBLUE } // I
    ]
}
