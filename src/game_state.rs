use ggez::{Context, GameResult};
use crate::entities::*;
use crate::map::*;
use crate::difficulty::Difficulty;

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
    pub difficulty: Difficulty,
}

impl MainState {
    pub fn new(_ctx: &mut Context, difficulty: Difficulty) -> GameResult<MainState> {
        Ok(MainState {
            map: GameMap::new(),
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: difficulty.initial_gold(),
            health: difficulty.initial_health(),
            wave: 0,
            wave_spawn_timer: 0.0,
            enemies_to_spawn: 0,
            selected_type: TowerType::Basic,
            cursor_pos: [0.0, 0.0],
            is_game_over: false,
            difficulty,
        })
    }

    pub fn restart(&mut self) {
        self.towers.clear();
        self.enemies.clear();
        self.projectiles.clear();
        self.gold = self.difficulty.initial_gold();
        self.health = self.difficulty.initial_health();
        self.wave = 0;
        self.wave_spawn_timer = 0.0;
        self.enemies_to_spawn = 0;
        self.is_game_over = false;
    }

    pub fn start_next_wave(&mut self) {
        if self.is_game_over { return; }
        self.wave += 1;
        let base_count = match self.difficulty {
            Difficulty::Easy => 3,
            Difficulty::Medium => 5,
            Difficulty::Hard => 7,
        };
        self.enemies_to_spawn = base_count + self.wave * 2;
    }

    pub fn peek_next_enemy_type(&self) -> EnemyType {
        let n = self.wave + 1;
        if n % 5 == 0 { EnemyType::Tank }
        else if n % 3 == 0 { EnemyType::Fast }
        else { EnemyType::Normal }
    }

    pub fn spawn_enemy(&mut self) {
        let mult = self.difficulty.enemy_hp_multiplier();
        let e_type = if self.wave % 5 == 0 { EnemyType::Tank } 
                     else if self.wave % 3 == 0 { EnemyType::Fast } 
                     else { EnemyType::Normal };

        let (hp_b, spd_b) = match e_type {
            EnemyType::Normal => (40.0, 80.0),
            EnemyType::Fast => (25.0, 140.0),
            EnemyType::Tank => (120.0, 50.0),
        };

        let hp = (hp_b + (self.wave as f32 * 15.0)) * mult;
        let speed = spd_b + (self.wave as f32 * 2.0).min(100.0);

        self.enemies.push(Enemy {
            x: self.map.path[0].0,
            y: self.map.path[0].1,
            health: hp,
            max_health: hp,
            path_index: 1,
            speed,
            e_type,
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
                        source_tower_type: tower.t_type,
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
                        let mult = p.source_tower_type.damage_multiplier(e.e_type);
                        e.health -= p.damage * mult;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_state() -> MainState {
        MainState::new_test(Difficulty::Medium)
    }

    impl MainState {
        fn new_test(difficulty: Difficulty) -> Self {
            MainState {
                map: GameMap::new(),
                towers: Vec::new(),
                enemies: Vec::new(),
                projectiles: Vec::new(),
                gold: difficulty.initial_gold(),
                health: difficulty.initial_health(),
                wave: 0,
                wave_spawn_timer: 0.0,
                enemies_to_spawn: 0,
                selected_type: TowerType::Basic,
                cursor_pos: [0.0, 0.0],
                is_game_over: false,
                difficulty,
            }
        }
    }

    #[test]
    fn test_difficulty_scaling() {
        let easy = MainState::new_test(Difficulty::Easy);
        let hard = MainState::new_test(Difficulty::Hard);
        assert!(easy.gold > hard.gold);
        assert!(easy.health > hard.health);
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
            e_type: EnemyType::Normal,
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
            e_type: EnemyType::Normal,
        });
        state.projectiles.push(Projectile {
            x: 100.0,
            y: 100.0,
            target_x: 100.0,
            target_y: 100.0,
            damage: 20.0,
            splash_radius: 0.0,
            source_tower_type: TowerType::Basic,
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
        
        assert_eq!(state.health, state.difficulty.initial_health());
        assert_eq!(state.gold, state.difficulty.initial_gold());
        assert!(!state.is_game_over);
        assert!(state.towers.is_empty());
    }
}