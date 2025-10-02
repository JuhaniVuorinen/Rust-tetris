// src/movement.rs
use macroquad::prelude::*;
use crate::grid::{check_collision, COLS, ROWS};
use crate::pieces::Tetromino;

pub fn handle_input(
    piece: &mut Tetromino,
    piece_x: &mut i32,
    piece_y: &mut i32,
    grid: &[[Option<Color>; COLS]; ROWS],
    landed: bool,
    turn_sound: &macroquad::audio::Sound,
) {
    if landed { return; }

    // Left/Right movement
    if is_key_pressed(KeyCode::Left) && !check_collision(grid, piece, *piece_x - 1, *piece_y) {
        *piece_x -= 1;
    }
    if is_key_pressed(KeyCode::Right) && !check_collision(grid, piece, *piece_x + 1, *piece_y) {
        *piece_x += 1;
    }

    // Rotate with wall kick (Up, Enter, X)
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::X) {
        // Prevent yellow 2x2 (O) from rotating
        if piece.color == crate::pieces::YELLOW {
            // Do nothing
        } else {
            // Rotate clockwise
            let rotated_shape: Vec<(i32, i32)> = piece.shape.iter().map(|&(x, y)| (y, -x)).collect();
            let mut rotated = false;
            if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x, *piece_y) {
                piece.shape = rotated_shape;
                rotated = true;
            }
            else if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x - 1, *piece_y) {
                piece.shape = rotated_shape;
                *piece_x -= 1;
                rotated = true;
            }
            else if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x + 1, *piece_y) {
                piece.shape = rotated_shape;
                *piece_x += 1;
                rotated = true;
            }
            if rotated {
                macroquad::audio::play_sound(turn_sound, macroquad::audio::PlaySoundParams { looped: false, volume: 0.7 });
            }
        }
    }

    // Rotate counter-clockwise with Z
    if is_key_pressed(KeyCode::Z) {
        // Prevent yellow 2x2 (O) from rotating
        if piece.color == crate::pieces::YELLOW {
            // Do nothing
        } else {
            // Rotate counter-clockwise
            let rotated_shape: Vec<(i32, i32)> = piece.shape.iter().map(|&(x, y)| (-y, x)).collect();
            let mut rotated = false;
            if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x, *piece_y) {
                piece.shape = rotated_shape;
                rotated = true;
            }
            else if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x - 1, *piece_y) {
                piece.shape = rotated_shape;
                *piece_x -= 1;
                rotated = true;
            }
            else if !check_collision(grid, &Tetromino { shape: rotated_shape.clone(), color: piece.color }, *piece_x + 1, *piece_y) {
                piece.shape = rotated_shape;
                *piece_x += 1;
                rotated = true;
            }
            if rotated {
                macroquad::audio::play_sound(turn_sound, macroquad::audio::PlaySoundParams { looped: false, volume: 0.7 });
            }
        }
    }
}