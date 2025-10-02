use macroquad::prelude::*;
use std::fs;
use std::path::Path;

/// Tracks the score, level, and high score
pub struct Score {
    pub lines_cleared: u32,
    pub points: u32,
    pub level: u32,
    pub highscore: u32,
    pub file_path: String,
}

impl Score {
    pub fn new(file_path: &str) -> Self {
        // Try to read highscore from file
        let highscore = if Path::new(file_path).exists() {
            fs::read_to_string(file_path)
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(0)
        } else {
            0
        };

        Score {
            lines_cleared: 0,
            points: 0,
            level: 1,
            highscore,
            file_path: file_path.to_string(),
        }
    }

    /// Call this when `n` rows are cleared at once
    pub fn add_lines(&mut self, n: u32) {
        self.lines_cleared += n;
        self.points += match n {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => n * 200,
        };

        // Update level every 10 lines
        self.level = 1 + self.lines_cleared / 10;

        // Update highscore
        if self.points > self.highscore {
            self.highscore = self.points;
            self.save_highscore();
        }
    }

    /// Save high score to file
    pub fn save_highscore(&self) {
        let _ = fs::write(&self.file_path, self.highscore.to_string());
    }

    /// Current fall speed based on level
    pub fn fall_speed(&self) -> f32 {
        let base_speed = 0.5;
        (base_speed - 0.05 * (self.level - 1) as f32).max(0.05)
    }

    /// Draw score, level, highscore
    pub fn draw(&self, grid_width: f32) {
        let x = grid_width + 20.0;
        draw_text(&format!("Score: {}", self.points), x, 50.0, 30.0, YELLOW);
        draw_text(&format!("Lines: {}", self.lines_cleared), x, 90.0, 25.0, WHITE);
        draw_text(&format!("Level: {}", self.level), x, 130.0, 25.0, GREEN);
        draw_text(&format!("High Score: {}", self.highscore), x, 170.0, 25.0, ORANGE);
    }
}
