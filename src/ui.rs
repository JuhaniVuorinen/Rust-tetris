use macroquad::prelude::*;

/// Draw the game over UI and return the clickable rectangles for Restart, Quit, and Reset Highscore
pub fn draw_game_over_ui() -> (Rect, Rect, Rect) {
    let screen_w = screen_width();
    let screen_h = screen_height();
    let btn_width = 120.0;
    let btn_height = 50.0;
    let spacing = 20.0;
    let total_height = btn_height * 3.0 + spacing * 2.0 + 50.0 + 40.0; // buttons + spacing + title
    let center_x = screen_w / 2.0;
    let center_y = screen_h / 2.0;

    // Center title
    draw_text(
        "GAME OVER",
        center_x - 120.0,
        center_y - total_height / 2.0 + 40.0,
        50.0,
        RED,
    );

    // Buttons
    let btn_start_y = center_y - btn_height * 1.5;
    let restart_rect = Rect::new(center_x - btn_width / 2.0, btn_start_y, btn_width, btn_height);
    draw_rectangle(restart_rect.x, restart_rect.y, restart_rect.w, restart_rect.h, GREEN);
    draw_text("Restart", restart_rect.x + 10.0, restart_rect.y + 35.0, 30.0, BLACK);

    let quit_rect = Rect::new(center_x - btn_width / 2.0, btn_start_y + btn_height + spacing, btn_width, btn_height);
    draw_rectangle(quit_rect.x, quit_rect.y, quit_rect.w, quit_rect.h, RED);
    draw_text("Quit", quit_rect.x + 25.0, quit_rect.y + 35.0, 30.0, BLACK);

    let reset_hs_rect = Rect::new(center_x - btn_width / 2.0, btn_start_y + (btn_height + spacing) * 2.0, btn_width, btn_height);
    draw_rectangle(reset_hs_rect.x, reset_hs_rect.y, reset_hs_rect.w, reset_hs_rect.h, YELLOW);
    draw_text("Reset Highscore", reset_hs_rect.x + 2.0, reset_hs_rect.y + 35.0, 22.0, BLACK);

    (restart_rect, quit_rect, reset_hs_rect)
}

/// Draw the start menu and return clickable Rects for Start and Quit
pub fn draw_start_menu_ui() -> (Rect, Rect) {
    let screen_center_x = screen_width() / 2.0;

    // Start button
    let start_rect = Rect::new(screen_center_x - 100.0, 200.0, 200.0, 60.0);
    draw_rectangle(start_rect.x, start_rect.y, start_rect.w, start_rect.h, GREEN);
    draw_text("START", start_rect.x + 50.0, start_rect.y + 40.0, 40.0, BLACK);

    // Quit button
    let quit_rect = Rect::new(screen_center_x - 100.0, 300.0, 200.0, 60.0);
    draw_rectangle(quit_rect.x, quit_rect.y, quit_rect.w, quit_rect.h, RED);
    draw_text("QUIT", quit_rect.x + 60.0, quit_rect.y + 40.0, 40.0, BLACK);

    (start_rect, quit_rect)
}

/// Show the start menu and return true if Start is clicked, false if Quit is clicked
pub async fn show_start_menu() -> bool {
    loop {
        clear_background(BLACK);
        let (start_rect, quit_rect) = draw_start_menu_ui();
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse_pos = mouse_position();
            if start_rect.contains(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                return true;
            }
            if quit_rect.contains(Vec2::new(mouse_pos.0, mouse_pos.1)) {
                return false;
            }
        }
        next_frame().await;
    }
}
