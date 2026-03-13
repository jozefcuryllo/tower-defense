use crate::entities::*;
use crate::game_state::audio_synth;
use crate::game_state::state::{GameEvent, MainState};
use crate::map::*;
use crate::renderer::GameRenderer;
use ggez::audio::{self, SoundSource};
use ggez::input::mouse::MouseButton;
use ggez::{Context, GameResult, event};

impl event::EventHandler for MainState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.is_game_over {
            return Ok(());
        }

        if self.enemies_to_spawn > 0 {
            self.wave_spawn_timer -= dt;
            if self.wave_spawn_timer <= 0.0 {
                self.spawn_enemy();
                self.enemies_to_spawn -= 1;
                self.wave_spawn_timer = 0.8;
            }
        } else if self.enemies.is_empty() {
            self.start_next_wave();
        }

        let events = self.update_entities(dt);

        for event in events {
            let cache_key = match event {
                GameEvent::Shoot(t_type) => format!("shoot_{:?}", t_type),
                GameEvent::EnemyHit => "hit".to_string(),
                GameEvent::EnemyDied => "death".to_string(),
                GameEvent::GameOver => "game_over".to_string(),
            };

            let sound_data = if let Some(data) = self.audio_cache.get(&cache_key) {
                data.clone()
            } else {
                let data = audio_synth::generate_event_sound(&event);
                self.audio_cache.insert(cache_key, data.clone());
                data
            };

            let mut source = audio::Source::from_data(ctx, sound_data)?;
            source.play_detached(ctx)?;
        }

        let m = ctx.mouse.position();
        let screen_rect = ctx.gfx.window().inner_size();
        self.cursor_pos = [
            m.x * (WINDOW_WIDTH / screen_rect.width as f32),
            m.y * (WINDOW_HEIGHT / screen_rect.height as f32),
        ];
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        GameRenderer::draw(self, ctx)
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: ggez::input::keyboard::KeyInput,
        _repeat: bool,
    ) -> GameResult {
        match input.keycode {
            Some(ggez::input::keyboard::KeyCode::Key1) => self.selected_type = TowerType::Basic,
            Some(ggez::input::keyboard::KeyCode::Key2) => self.selected_type = TowerType::Sniper,
            Some(ggez::input::keyboard::KeyCode::Key3) => self.selected_type = TowerType::Splash,
            Some(ggez::input::keyboard::KeyCode::R) => {
                if self.is_game_over {
                    self.restart();
                }
            }
            _ => (),
        }
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        ctx: &mut Context,
        btn: MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        if self.is_game_over {
            return Ok(());
        }
        let screen_rect = ctx.gfx.window().inner_size();
        let lx = x * (WINDOW_WIDTH / screen_rect.width as f32);
        let ly = y * (WINDOW_HEIGHT / screen_rect.height as f32);
        let tx = (lx / GRID_SIZE).floor() * GRID_SIZE;
        let ty = (ly / GRID_SIZE).floor() * GRID_SIZE;

        if btn == MouseButton::Left {
            let stats = self.selected_type.stats(1);
            let occupied = self.towers.iter().any(|t| t.x == tx && t.y == ty);
            if self.gold >= stats.cost
                && !self
                    .map
                    .is_on_path(tx + GRID_SIZE / 2.0, ty + GRID_SIZE / 2.0)
                && !occupied
            {
                self.towers.push(Tower {
                    x: tx,
                    y: ty,
                    cooldown: 0.0,
                    t_type: self.selected_type,
                    level: 1,
                });
                self.gold -= stats.cost;
            }
        } else if btn == MouseButton::Right {
            if let Some(tower) = self.towers.iter_mut().find(|t| t.x == tx && t.y == ty) {
                let upgrade_cost = tower.t_type.stats(tower.level).upgrade_cost;
                if self.gold >= upgrade_cost {
                    tower.level += 1;
                    self.gold -= upgrade_cost;
                }
            }
        }
        Ok(())
    }
}