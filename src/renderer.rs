use ggez::{Context, GameResult, graphics::{self, Canvas, Color, DrawParam, Mesh, Rect}};
use crate::game_state::MainState;
use crate::map::{GRID_SIZE, WINDOW_WIDTH, WINDOW_HEIGHT};
use crate::menu::GameMenu;

pub struct GameRenderer;

impl GameRenderer {
    pub fn draw(state: &MainState, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::BLACK);
        canvas.set_screen_coordinates(Rect::new(0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT));

        for i in 0..state.map.path.len() - 1 {
            let p1 = state.map.path[i];
            let p2 = state.map.path[i+1];
            let line = Mesh::new_line(ctx, &[[p1.0, p1.1], [p2.0, p2.1]], GRID_SIZE, Color::from_rgb(35, 35, 35))?;
            canvas.draw(&line, DrawParam::default());
        }

        let mut hovered_tower_info = None;
        for t in &state.towers {
            let stats = t.t_type.stats(t.level);
            let mesh = Mesh::new_rectangle(ctx, graphics::DrawMode::fill(), Rect::new(0.0, 0.0, GRID_SIZE, GRID_SIZE), stats.color)?;
            canvas.draw(&mesh, DrawParam::default().dest([t.x, t.y]));
            canvas.draw(&graphics::Text::new(format!("L{}", t.level)), DrawParam::default().dest([t.x + 2.0, t.y + 2.0]));

            if state.cursor_pos[0] >= t.x && state.cursor_pos[0] <= t.x + GRID_SIZE &&
               state.cursor_pos[1] >= t.y && state.cursor_pos[1] <= t.y + GRID_SIZE {
                hovered_tower_info = Some((t.level, 150));
                let r_mesh = Mesh::new_circle(ctx, graphics::DrawMode::stroke(2.0), [t.x + GRID_SIZE/2.0, t.y + GRID_SIZE/2.0], stats.range, 0.1, Color::from_rgba(255, 255, 255, 60))?;
                canvas.draw(&r_mesh, DrawParam::default());
            }
        }

        for e in &state.enemies {
            let mesh = Mesh::new_circle(ctx, graphics::DrawMode::fill(), [e.x, e.y], 12.0, 0.1, e.e_type.color())?;
            canvas.draw(&mesh, DrawParam::default());
            let ratio = (e.health / e.max_health).max(0.0);
            let bar_bg = Mesh::new_rectangle(ctx, graphics::DrawMode::fill(), Rect::new(e.x - 15.0, e.y - 20.0, 30.0, 4.0), Color::new(0.2, 0.0, 0.0, 1.0))?;
            let bar_fg = Mesh::new_rectangle(ctx, graphics::DrawMode::fill(), Rect::new(e.x - 15.0, e.y - 20.0, 30.0 * ratio, 4.0), Color::new(0.0, 1.0, 0.0, 1.0))?;
            canvas.draw(&bar_bg, DrawParam::default());
            canvas.draw(&bar_fg, DrawParam::default());
        }

        for p in &state.projectiles {
            let mesh = Mesh::new_circle(ctx, graphics::DrawMode::fill(), [p.x, p.y], 4.0, 0.1, Color::YELLOW)?;
            canvas.draw(&mesh, DrawParam::default());
        }

        if hovered_tower_info.is_none() {
            let tx = (state.cursor_pos[0] / GRID_SIZE).floor() * GRID_SIZE;
            let ty = (state.cursor_pos[1] / GRID_SIZE).floor() * GRID_SIZE;
            let s_stats = state.selected_type.stats(1);
            let on_p = state.map.is_on_path(tx + GRID_SIZE/2.0, ty + GRID_SIZE/2.0);
            let occ = state.towers.iter().any(|t| t.x == tx && t.y == ty);
            let can_p = state.gold >= s_stats.cost && !on_p && !occ;

            let p_color = if can_p { Color::from_rgba(0, 255, 0, 80) } else { Color::from_rgba(255, 0, 0, 80) };
            let p_mesh = Mesh::new_rectangle(ctx, graphics::DrawMode::fill(), Rect::new(tx, ty, GRID_SIZE, GRID_SIZE), p_color)?;
            canvas.draw(&p_mesh, DrawParam::default());
            
            if can_p {
                let r_preview = Mesh::new_circle(ctx, graphics::DrawMode::stroke(1.0), [tx + GRID_SIZE/2.0, ty + GRID_SIZE/2.0], s_stats.range, 0.1, Color::from_rgba(255, 255, 255, 30))?;
                canvas.draw(&r_preview, DrawParam::default());
            }
        }

        let ui_text = GameMenu::format_ui_full(state.gold, state.health, state.wave, state.selected_type, hovered_tower_info, state.peek_next_enemy_type());
        canvas.draw(&graphics::Text::new(ui_text), DrawParam::default().dest([15.0, 15.0]));

        if state.is_game_over {
            let mut go = graphics::Text::new("GAME OVER - PRESS R TO RESTART");
            go.set_scale(40.0);
            canvas.draw(&go, DrawParam::default().dest([100.0, 250.0]).color(Color::RED));
        }

        canvas.finish(ctx)
    }
}