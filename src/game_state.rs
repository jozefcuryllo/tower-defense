use ggez::{Context, GameResult, event};
use ggez::input::mouse::MouseButton;
use crate::entities::*;
use crate::map::*;
use crate::renderer::GameRenderer;

pub struct MainState {
    pub map: GameMap,
    pub towers: Vec<Tower>,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub gold: u32,
    pub health: u32,
    pub wave: u32,
    pub wave_spawn_timer: f32,
    pub enemies_to_spawn: u32,
    pub selected_type: TowerType,
    pub cursor_pos: [f32; 2],
    pub is_game_over: bool,
}

impl MainState {
    pub fn new(_ctx: &mut Context) -> GameResult<MainState> {
        Ok(MainState {
            map: GameMap::new(),
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: 400,
            health: 20,
            wave: 0,
            wave_spawn_timer: 0.0,
            enemies_to_spawn: 0,
            selected_type: TowerType::Basic,
            cursor_pos: [0.0, 0.0],
            is_game_over: false,
        })
    }

    pub fn restart(&mut self) {
        self.towers.clear();
        self.enemies.clear();
        self.projectiles.clear();
        self.gold = 400;
        self.health = 20;
        self.wave = 0;
        self.wave_spawn_timer = 0.0;
        self.enemies_to_spawn = 0;
        self.is_game_over = false;
    }

    pub fn start_next_wave(&mut self) {
        if self.is_game_over { return; }
        self.wave += 1;
        self.enemies_to_spawn = 5 + self.wave * 2;
    }

    pub fn spawn_enemy(&mut self) {
        let hp = 40.0 + (self.wave as f32 * 15.0);
        let speed = 80.0 + (self.wave as f32 * 5.0).min(100.0);
        self.enemies.push(Enemy {
            x: self.map.path[0].0,
            y: self.map.path[0].1,
            health: hp,
            max_health: hp,
            path_index: 1,
            speed,
        });
    }

    pub fn update_entities(&mut self, dt: f32) {
        if self.is_game_over { return; }

        for enemy in &mut self.enemies {
            if enemy.path_index < self.map.path.len() {
                let target = self.map.path[enemy.path_index];
                let dist = ((target.0 - enemy.x).powi(2) + (target.1 - enemy.y).powi(2)).sqrt();
                if dist < enemy.speed * dt {
                    enemy.path_index += 1;
                } else {
                    enemy.x += (target.0 - enemy.x) / dist * enemy.speed * dt;
                    enemy.y += (target.1 - enemy.y) / dist * enemy.speed * dt;
                }
            }
        }

        for tower in &mut self.towers {
            tower.cooldown -= dt;
            let stats = tower.t_type.stats(tower.level);
            if tower.cooldown <= 0.0 {
                if let Some(target) = self.enemies.iter().find(|e| {
                    ((e.x - (tower.x + GRID_SIZE / 2.0)).powi(2) + (e.y - (tower.y + GRID_SIZE / 2.0)).powi(2)).sqrt() <= stats.range
                }) {
                    let (dmg_b, splash) = match tower.t_type {
                        TowerType::Basic => (20.0, 0.0),
                        TowerType::Sniper => (100.0, 0.0),
                        TowerType::Splash => (30.0, 60.0),
                    };
                    self.projectiles.push(Projectile {
                        x: tower.x + GRID_SIZE / 2.0,
                        y: tower.y + GRID_SIZE / 2.0,
                        target_x: target.x,
                        target_y: target.y,
                        damage: dmg_b * (1.0 + (tower.level as f32 - 1.0) * 0.5),
                        splash_radius: splash,
                    });
                    tower.cooldown = 1.0 / stats.fire_rate;
                }
            }
        }

        self.projectiles.retain_mut(|p| {
            let dist = ((p.target_x - p.x).powi(2) + (p.target_y - p.y).powi(2)).sqrt();
            let travel = 450.0 * dt;
            if dist <= travel {
                for e in &mut self.enemies {
                    let edist = ((e.x - p.target_x).powi(2) + (e.y - p.target_y).powi(2)).sqrt();
                    if edist <= p.splash_radius || edist <= 20.0 {
                        e.health -= p.damage;
                    }
                }
                false
            } else {
                p.x += (p.target_x - p.x) / dist * travel;
                p.y += (p.target_y - p.y) / dist * travel;
                true
            }
        });

        self.enemies.retain(|e| {
            let reached_end = e.path_index >= self.map.path.len();
            if reached_end { self.health = self.health.saturating_sub(1); }
            let is_dead = e.health <= 0.0;
            if is_dead && !reached_end { self.gold += 15; }
            !reached_end && !is_dead
        });

        if self.health == 0 { self.is_game_over = true; }
    }
}

impl event::EventHandler for MainState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.is_game_over { return Ok(()); }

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

        self.update_entities(dt);

        let m = ctx.mouse.position();
        let screen_rect = ctx.gfx.window().inner_size();
        self.cursor_pos = [
            m.x * (WINDOW_WIDTH / screen_rect.width as f32),
            m.y * (WINDOW_HEIGHT / screen_rect.height as f32)
        ];
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        GameRenderer::draw(self, ctx)
    }

    fn key_down_event(&mut self, _ctx: &mut Context, input: ggez::input::keyboard::KeyInput, _repeat: bool) -> GameResult {
        match input.keycode {
            Some(ggez::input::keyboard::KeyCode::Key1) => self.selected_type = TowerType::Basic,
            Some(ggez::input::keyboard::KeyCode::Key2) => self.selected_type = TowerType::Sniper,
            Some(ggez::input::keyboard::KeyCode::Key3) => self.selected_type = TowerType::Splash,
            Some(ggez::input::keyboard::KeyCode::R) => if self.is_game_over { self.restart(); },
            _ => (),
        }
        Ok(())
    }

    fn mouse_button_down_event(&mut self, ctx: &mut Context, btn: MouseButton, x: f32, y: f32) -> GameResult {
        if self.is_game_over { return Ok(()); }
        let screen_rect = ctx.gfx.window().inner_size();
        let lx = x * (WINDOW_WIDTH / screen_rect.width as f32);
        let ly = y * (WINDOW_HEIGHT / screen_rect.height as f32);
        let tx = (lx / GRID_SIZE).floor() * GRID_SIZE;
        let ty = (ly / GRID_SIZE).floor() * GRID_SIZE;

        if btn == MouseButton::Left {
            let stats = self.selected_type.stats(1);
            let occupied = self.towers.iter().any(|t| t.x == tx && t.y == ty);
            if self.gold >= stats.cost && !self.map.is_on_path(tx + GRID_SIZE/2.0, ty + GRID_SIZE/2.0) && !occupied {
                self.towers.push(Tower { x: tx, y: ty, cooldown: 0.0, t_type: self.selected_type, level: 1 });
                self.gold -= stats.cost;
            }
        } else if btn == MouseButton::Right {
            if let Some(tower) = self.towers.iter_mut().find(|t| t.x == tx && t.y == ty) {
                if self.gold >= 150 {
                    tower.level += 1;
                    self.gold -= 150;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_state() -> MainState {
        MainState {
            map: GameMap::new(),
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: 400,
            health: 20,
            wave: 0,
            wave_spawn_timer: 0.0,
            enemies_to_spawn: 0,
            selected_type: TowerType::Basic,
            cursor_pos: [0.0, 0.0],
            is_game_over: false,
        }
    }

    #[test]
    fn test_game_over_at_zero_health() {
        let mut state = setup_test_state();
        state.health = 1;
        state.enemies.push(Enemy {
            x: state.map.path[state.map.path.len()-1].0,
            y: state.map.path[state.map.path.len()-1].1,
            health: 10.0,
            max_health: 10.0,
            path_index: state.map.path.len(),
            speed: 100.0,
        });
        
        state.update_entities(0.1);
        assert_eq!(state.health, 0);
        assert!(state.is_game_over);
    }

    #[test]
    fn test_enemy_gold_reward() {
        let mut state = setup_test_state();
        let initial_gold = state.gold;
        state.enemies.push(Enemy {
            x: 100.0,
            y: 100.0,
            health: 10.0,
            max_health: 10.0,
            path_index: 1,
            speed: 0.0,
        });
        state.projectiles.push(Projectile {
            x: 100.0,
            y: 100.0,
            target_x: 100.0,
            target_y: 100.0,
            damage: 20.0,
            splash_radius: 0.0,
        });

        state.update_entities(0.1);
        assert_eq!(state.gold, initial_gold + 15);
        assert!(state.enemies.is_empty());
    }

    #[test]
    fn test_restart_logic() {
        let mut state = setup_test_state();
        state.health = 0;
        state.is_game_over = true;
        state.gold = 0;
        state.towers.push(Tower { x: 0.0, y: 0.0, cooldown: 0.0, t_type: TowerType::Basic, level: 1 });
        
        state.restart();
        
        assert_eq!(state.health, 20);
        assert_eq!(state.gold, 400);
        assert!(!state.is_game_over);
        assert!(state.towers.is_empty());
    }
}