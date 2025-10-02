use macroquad::audio::*;
mod pieces;
mod grid;
mod ui;
mod score;
mod movement;

use macroquad::prelude::*;
use pieces::{all_tetrominoes, Tetromino};
use grid::{check_collision, clear_full_rows, COLS, ROWS};
use ui::draw_game_over_ui;
use movement::handle_input;
use score::Score;

use ::rand::Rng;
use ::rand::SeedableRng;
use ::rand::rngs::StdRng;

const CELL_SIZE: f32 = 30.0;
const DOWN_SPEED: f32 = 0.05;

#[macroquad::main("Tetris Modular")]
async fn main() {
    // Load end sound effect
    let end_sound = load_sound("assets/End.wav").await.unwrap();
    // Load turn sound effect
    let turn_sound = load_sound("assets/Turn.wav").await.unwrap();
    // Load collapse sound effect
    let collapse_sound = load_sound("assets/Collapse.wav").await.unwrap();
    // Load and play background music
        let music = load_sound("assets/Song.ogg").await.unwrap();
    // Music will be started only during gameplay
    let mut music_playing = false;
    // Show opening menu before starting the game
    if !ui::show_start_menu().await {
        return;
    }
    let mut rng = StdRng::from_entropy();
    let tetrominoes = all_tetrominoes();
    let mut score = Score::new("highscore.txt");

    let (mut current_piece, mut grid, mut piece_x, mut piece_y, mut landed) =
        reset_game(&tetrominoes, &mut rng);
    let mut timer = 0.0;
    let mut game_over = false;

    loop {
        clear_background(BLACK);
        let dt = get_frame_time();
        timer += dt;

        // Calculate scaling and centering for fullscreen
        let screen_w = screen_width();
        let screen_h = screen_height();
        let board_w = COLS as f32 * CELL_SIZE;
        let board_h = ROWS as f32 * CELL_SIZE;
        let scale = f32::min(screen_w / board_w, screen_h / board_h).min(1.5); // limit max scale
        let offset_x = (screen_w - board_w * scale) / 2.0;
        let offset_y = (screen_h - board_h * scale) / 2.0;

        let gravity_speed = if is_key_down(KeyCode::Down) { DOWN_SPEED } else { score.fall_speed() };

        if !game_over {
            if !music_playing {
                play_sound(&music, PlaySoundParams { looped: true, volume: 0.5 });
                music_playing = true;
            }
            handle_input(&mut current_piece, &mut piece_x, &mut piece_y, &grid, landed, &turn_sound);

            // Gravity
            if !landed && timer >= gravity_speed {
                if check_collision(&grid, &current_piece, piece_x, piece_y + 1) {
                    landed = true;
                } else { piece_y += 1; }
                timer = 0.0;
            }

            // Lock piece
            if landed {
                for &(bx, by) in &current_piece.shape {
                    let gx = (piece_x + bx) as usize;
                    let gy = (piece_y + by) as usize;
                    if gy < ROWS && gx < COLS {
                        grid[gy][gx] = Some(current_piece.color);
                    }
                }

                // Clear rows
                let mut cleared_rows = 0;
                for y in (0..ROWS).rev() {
                    if grid[y].iter().all(|&cell| cell.is_some()) {
                        cleared_rows += 1;
                    }
                }
                score.add_lines(cleared_rows);
                if cleared_rows > 0 {
                    play_sound(&collapse_sound, PlaySoundParams { looped: false, volume: 0.7 });
                }
                clear_full_rows(&mut grid);

                // Spawn new piece
                current_piece = tetrominoes[rng.gen_range(0..tetrominoes.len())].clone();
                piece_x = 4;
                piece_y = 0;
                landed = false;

                // Check game over
                if check_collision(&grid, &current_piece, piece_x, piece_y) {
                    game_over = true;
                    stop_sound(&music);
                    play_sound(&end_sound, PlaySoundParams { looped: false, volume: 0.8 });
                    score.save_highscore();
                }
            }

            // Draw landed blocks
            for y in 0..ROWS {
                for x in 0..COLS {
                    if let Some(color) = grid[y][x] {
                        draw_rectangle(
                            offset_x + x as f32 * CELL_SIZE * scale + 1.0 * scale,
                            offset_y + y as f32 * CELL_SIZE * scale + 1.0 * scale,
                            (CELL_SIZE - 2.0) * scale,
                            (CELL_SIZE - 2.0) * scale,
                            color,
                        );
                    }
                }
            }

            // Draw falling piece
            for &(bx, by) in &current_piece.shape {
                draw_rectangle(
                    offset_x + (piece_x + bx) as f32 * CELL_SIZE * scale + 1.0 * scale,
                    offset_y + (piece_y + by) as f32 * CELL_SIZE * scale + 1.0 * scale,
                    (CELL_SIZE - 2.0) * scale,
                    (CELL_SIZE - 2.0) * scale,
                    current_piece.color,
                );
            }

            // Draw grid lines
            for x in 0..=COLS {
                draw_line(
                    offset_x + x as f32 * CELL_SIZE * scale,
                    offset_y,
                    offset_x + x as f32 * CELL_SIZE * scale,
                    offset_y + board_h * scale,
                    2.0 * scale,
                    GRAY,
                );
            }
            for y in 0..=ROWS {
                draw_line(
                    offset_x,
                    offset_y + y as f32 * CELL_SIZE * scale,
                    offset_x + board_w * scale,
                    offset_y + y as f32 * CELL_SIZE * scale,
                    2.0 * scale,
                    GRAY,
                );
            }

            // Draw current score, level, highscore using score.draw
            score.draw(offset_x + board_w * scale + 20.0);

        } else {
            // Stop music if it was playing
            if music_playing {
                stop_sound(&music);
                music_playing = false;
            }
            // Game over UI with scores
            let (restart_rect, quit_rect, reset_hs_rect) = draw_game_over_ui();
            // Move the scores a bit higher
            let score_y = offset_y + board_h * scale / 2.0 - 150.0 * scale;
            let highscore_y = offset_y + board_h * scale / 2.0 - 100.0 * scale;

            draw_text(
            &format!("Your Score: {}", score.points),
            offset_x + board_w * scale + 50.0 * scale,
            score_y,
            30.0 * scale,
            WHITE,
            );
            draw_text(
            &format!("Highscore: {}", score.highscore),
            offset_x + board_w * scale + 50.0 * scale,
            highscore_y,
            30.0 * scale,
            YELLOW,
            );

            if is_mouse_button_pressed(MouseButton::Left) {
                let mouse_pos = mouse_position();
                if restart_rect.contains(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                    let (new_piece, new_grid, x, y, landed_flag) = reset_game(&tetrominoes, &mut rng);
                    current_piece = new_piece;
                    grid = new_grid;
                    piece_x = x;
                    piece_y = y;
                    landed = landed_flag;
                    game_over = false;
                    score.points = 0;
                }
                if quit_rect.contains(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                    break;
                }
                if reset_hs_rect.contains(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                    score.highscore = 0;
                    score.save_highscore();
                }
            }
        }

        next_frame().await;
    }
}

// Helper reset function
fn reset_game(
    tetrominoes: &Vec<Tetromino>,
    rng: &mut StdRng
) -> (Tetromino, [[Option<Color>; COLS]; ROWS], i32, i32, bool) {
    let piece = tetrominoes[rng.gen_range(0..tetrominoes.len())].clone();
    (piece, [[None; COLS]; ROWS], 4, 0, false)
}
