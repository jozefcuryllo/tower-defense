use crate::game_state::state::MainState;
use crate::map::{GRID_SIZE, WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::menu::{GameMenu, UpgradeDetails};
use ggez::{
    Context, GameResult,
    graphics::{self, Canvas, Color, DrawParam, Mesh, Rect},
};

pub struct GameRenderer;

impl GameRenderer {
    pub fn draw(state: &MainState, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::BLACK);

        let window_size = ctx.gfx.window().inner_size();
        let scale_x = window_size.width as f32 / WINDOW_WIDTH;
        let scale_y = window_size.height as f32 / WINDOW_HEIGHT;
        let scale = scale_x.min(scale_y);

        let offset_x = (window_size.width as f32 - (WINDOW_WIDTH * scale)) / 2.0;
        let offset_y = (window_size.height as f32 - (WINDOW_HEIGHT * scale)) / 2.0;

        canvas.set_screen_coordinates(Rect::new(
            -offset_x / scale,
            -offset_y / scale,
            window_size.width as f32 / scale,
            window_size.height as f32 / scale,
        ));

        for i in 0..state.map.path.len() - 1 {
            let p1 = state.map.path[i];
            let p2 = state.map.path[i + 1];
            let line = Mesh::new_line(
                ctx,
                &[[p1.0, p1.1], [p2.0, p2.1]],
                GRID_SIZE,
                Color::from_rgb(35, 35, 35),
            )?;
            canvas.draw(&line, DrawParam::default());
        }

        let mut hovered_upgrade: Option<UpgradeDetails> = None;

        for t in &state.towers {
            let stats = t.t_type.stats(t.level);
            let mesh = Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(0.0, 0.0, GRID_SIZE, GRID_SIZE),
                stats.color,
            )?;
            canvas.draw(&mesh, DrawParam::default().dest([t.x, t.y]));
            canvas.draw(
                &graphics::Text::new(format!("L{}", t.level)),
                DrawParam::default().dest([t.x + 2.0, t.y + 2.0]),
            );

            if state.cursor_pos[0] >= t.x
                && state.cursor_pos[0] <= t.x + GRID_SIZE
                && state.cursor_pos[1] >= t.y
                && state.cursor_pos[1] <= t.y + GRID_SIZE
            {
                hovered_upgrade =
                    Some(GameMenu::get_upgrade_details(state.gold, t.t_type, t.level));
                let r_mesh = Mesh::new_circle(
                    ctx,
                    graphics::DrawMode::stroke(2.0),
                    [t.x + GRID_SIZE / 2.0, t.y + GRID_SIZE / 2.0],
                    stats.range,
                    0.1,
                    Color::from_rgba(255, 255, 255, 60),
                )?;
                canvas.draw(&r_mesh, DrawParam::default());
            }
        }

        for e in &state.enemies {
            let mesh = Mesh::new_circle(
                ctx,
                graphics::DrawMode::fill(),
                [e.x, e.y],
                12.0,
                0.1,
                e.e_type.color(),
            )?;
            canvas.draw(&mesh, DrawParam::default());
            let ratio = (e.health / e.max_health).max(0.0);
            let bar_bg = Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(e.x - 15.0, e.y - 20.0, 30.0, 4.0),
                Color::new(0.2, 0.0, 0.0, 1.0),
            )?;
            let bar_fg = Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(e.x - 15.0, e.y - 20.0, 30.0 * ratio, 4.0),
                Color::new(0.0, 1.0, 0.0, 1.0),
            )?;
            canvas.draw(&bar_bg, DrawParam::default());
            canvas.draw(&bar_fg, DrawParam::default());
        }

        for p in &state.projectiles {
            let (color, size, is_square) = p.source_tower_type.projectile_style();
            let mesh = if is_square {
                Mesh::new_rectangle(
                    ctx,
                    graphics::DrawMode::fill(),
                    Rect::new(p.x - size / 2.0, p.y - size / 2.0, size, size),
                    color,
                )?
            } else {
                Mesh::new_circle(
                    ctx,
                    graphics::DrawMode::fill(),
                    [p.x, p.y],
                    size,
                    0.1,
                    color,
                )?
            };
            canvas.draw(&mesh, DrawParam::default());
        }

        if let Some(details) = hovered_upgrade {
            Self::draw_upgrade_tooltip(ctx, &mut canvas, state.cursor_pos, details)?;
        } else {
            let tx = (state.cursor_pos[0] / GRID_SIZE).floor() * GRID_SIZE;
            let ty = (state.cursor_pos[1] / GRID_SIZE).floor() * GRID_SIZE;
            let s_stats = state.selected_type.stats(1);
            let on_p = state
                .map
                .is_on_path(tx + GRID_SIZE / 2.0, ty + GRID_SIZE / 2.0);
            let occ = state.towers.iter().any(|t| t.x == tx && t.y == ty);
            let can_p = state.gold >= s_stats.cost && !on_p && !occ;

            let p_color = if can_p {
                Color::from_rgba(0, 255, 0, 80)
            } else {
                Color::from_rgba(255, 0, 0, 80)
            };
            let p_mesh = Mesh::new_rectangle(
                ctx,
                graphics::DrawMode::fill(),
                Rect::new(tx, ty, GRID_SIZE, GRID_SIZE),
                p_color,
            )?;
            canvas.draw(&p_mesh, DrawParam::default());

            if can_p {
                let r_preview = Mesh::new_circle(
                    ctx,
                    graphics::DrawMode::stroke(1.0),
                    [tx + GRID_SIZE / 2.0, ty + GRID_SIZE / 2.0],
                    s_stats.range,
                    0.1,
                    Color::from_rgba(255, 255, 255, 30),
                )?;
                canvas.draw(&r_preview, DrawParam::default());
            }
        }

        let ui_text = GameMenu::format_ui_full(
            state.gold,
            state.health,
            state.wave,
            state.selected_type,
            state.peek_next_enemy_type(),
        );
        canvas.draw(
            &graphics::Text::new(ui_text),
            DrawParam::default().dest([15.0, 15.0]),
        );

        if state.is_game_over {
            let mut go = graphics::Text::new("GAME OVER - PRESS R TO RESTART");
            go.set_scale(40.0);
            canvas.draw(
                &go,
                DrawParam::default().dest([100.0, 250.0]).color(Color::RED),
            );
        }

        canvas.finish(ctx)
    }

    fn draw_upgrade_tooltip(
        ctx: &mut Context,
        canvas: &mut Canvas,
        pos: [f32; 2],
        d: UpgradeDetails,
    ) -> GameResult {
        let tooltip_rect = Rect::new(pos[0] + 20.0, pos[1] - 20.0, 180.0, 110.0);
        let bg = Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            tooltip_rect,
            Color::from_rgba(20, 20, 25, 220),
        )?;
        let border = Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::stroke(2.0),
            tooltip_rect,
            if d.can_afford {
                Color::GREEN
            } else {
                Color::RED
            },
        )?;

        canvas.draw(&bg, DrawParam::default());
        canvas.draw(&border, DrawParam::default());

        let info = format!(
            "UPGRADE Lvl {} -> {}\n\
             Range: {:.0} -> {:.0}\n\
             Rate: {:.1} -> {:.1}\n\
             Cost: {}$\n\
             {}",
            d.current_lv,
            d.next_lv,
            d.current_range,
            d.next_range,
            d.current_rate,
            d.next_rate,
            d.cost,
            if d.can_afford {
                "[RMB] UPGRADE"
            } else {
                "NOT ENOUGH GOLD"
            }
        );

        let text = graphics::Text::new(info);
        canvas.draw(
            &text,
            DrawParam::default().dest([pos[0] + 30.0, pos[1] - 10.0]),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_scaling_logic_calculation() {
        let win_w = 1600.0;
        let win_h = 900.0;
        let base_w = 800.0;
        let base_h = 600.0;

        let scale_x: f64 = win_w / base_w;
        let scale_y: f64 = win_h / base_h;
        let scale: f64 = scale_x.min(scale_y);

        assert!(scale > 1.0);
        assert_eq!(scale, 1.5);
    }

    #[test]
    fn test_letterboxing_offsets() {
        let win_w: f64 = 1920.0;
        let win_h: f64 = 1080.0;
        let base_w: f64 = 800.0;
        let base_h: f64 = 600.0;

        let scale: f64 = (win_w / base_w).min(win_h / base_h);
        let offset_x: f64 = (win_w - (base_w * scale)) / 2.0;

        assert!(offset_x > 0.0);
    }
}
