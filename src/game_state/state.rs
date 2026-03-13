use crate::difficulty::Difficulty;
use crate::entities::*;
use crate::game_state::update;
use crate::game_state::wave_manager::WaveManager;
use crate::map::*;
use ggez::audio::SoundData;
use ggez::{Context, GameResult};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum GameEvent {
    Shoot(TowerType),
    EnemyHit,
    EnemyDied,
    GameOver,
}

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
    pub audio_cache: HashMap<String, SoundData>,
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
            audio_cache: HashMap::new(),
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
        if self.is_game_over {
            return;
        }
        self.wave += 1;
        self.enemies_to_spawn = WaveManager::get_enemy_count(self.wave, self.difficulty);
    }

    pub fn peek_next_enemy_type(&self) -> EnemyType {
        let n = self.wave + 1;
        if n % 5 == 0 {
            EnemyType::Tank
        } else if n % 3 == 0 {
            EnemyType::Fast
        } else {
            EnemyType::Normal
        }
    }

    pub fn spawn_enemy(&mut self) {
        let enemy =
            WaveManager::create_enemy(self.wave, self.difficulty, &self.map, self.enemies_to_spawn);
        self.enemies.push(enemy);
    }

    pub fn update_entities(&mut self, dt: f32) -> Vec<GameEvent> {
        update::update_all_entities(self, dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_state() -> MainState {
        let mut map = GameMap::new();
        map.path = vec![(0.0, 0.0), (2000.0, 2000.0)];
        MainState {
            map,
            towers: Vec::new(),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            gold: 500,
            health: 20,
            wave: 0,
            wave_spawn_timer: 0.0,
            enemies_to_spawn: 0,
            selected_type: TowerType::Basic,
            cursor_pos: [0.0, 0.0],
            is_game_over: false,
            difficulty: Difficulty::Medium,
            audio_cache: HashMap::new(),
        }
    }

    #[test]
    fn test_sniper_still_shoots_projectile() {
        let mut state = setup_test_state();
        let pos = 100.0;
        state.towers.push(Tower {
            x: pos,
            y: pos,
            cooldown: 0.0,
            t_type: TowerType::Sniper,
            level: 1,
        });
        state.enemies.push(Enemy {
            x: pos + 100.0,
            y: pos + 100.0,
            health: 10000.0,
            max_health: 10000.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });

        state.update_entities(0.1);
        assert_eq!(state.projectiles.len(), 1, "Pocisk powinien istnieć w locie");

        state.update_entities(2.0);
        assert_eq!(
            state.projectiles.len(),
            0,
            "Pocisk powinien zniknąć po trafieniu"
        );
        assert!(state.enemies[0].health < 10000.0);
    }

    #[test]
    fn test_splash_aura_logic() {
        let mut state = setup_test_state();
        state.towers.push(Tower {
            x: 100.0,
            y: 100.0,
            cooldown: 0.0,
            t_type: TowerType::Splash,
            level: 1,
        });
        state.enemies.push(Enemy {
            x: 110.0,
            y: 110.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        state.update_entities(0.1);
        assert!(state.enemies[0].health < 100.0);
    }

    #[test]
    fn test_restart_logic() {
        let mut state = setup_test_state();
        state.gold = 0;
        state.restart();
        assert_eq!(state.gold, state.difficulty.initial_gold());
    }

    #[test]
    fn test_game_over_at_zero_health() {
        let mut state = setup_test_state();
        state.health = 1;
        state.enemies.push(Enemy {
            x: 2000.0,
            y: 2000.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 2,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        state.update_entities(0.1);
        assert!(state.is_game_over);
    }

    #[test]
    fn test_difficulty_scaling() {
        let mut state_e = setup_test_state();
        state_e.difficulty = Difficulty::Easy;
        state_e.restart();
        let mut state_h = setup_test_state();
        state_h.difficulty = Difficulty::Hard;
        state_h.restart();
        assert!(state_e.gold > state_h.gold);
    }

    #[test]
    fn test_mixed_wave_logic() {
        let mut state = setup_test_state();
        state.wave = 15;
        state.enemies_to_spawn = 7;
        state.spawn_enemy();
        assert_eq!(state.enemies[0].e_type, EnemyType::Tank);
    }

    #[test]
    fn test_game_over_logic() {
        let mut state = setup_test_state();
        state.health = 0;
        state.update_entities(0.1);
        assert!(state.is_game_over);
    }

    #[test]
    fn test_splash_damage_area() {
        let mut state = setup_test_state();
        state.towers.push(Tower {
            x: 100.0,
            y: 100.0,
            cooldown: 0.0,
            t_type: TowerType::Splash,
            level: 1,
        });
        state.enemies.push(Enemy {
            x: 105.0,
            y: 105.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        state.enemies.push(Enemy {
            x: 115.0,
            y: 115.0,
            health: 100.0,
            max_health: 100.0,
            path_index: 1,
            speed: 0.0,
            e_type: EnemyType::Normal,
        });
        state.update_entities(0.1);
        assert!(state.enemies[0].health < 100.0);
        assert!(state.enemies[1].health < 100.0);
    }

    #[test]
    fn test_tower_selection() {
        let mut state = setup_test_state();
        state.selected_type = TowerType::Sniper;
        assert_eq!(state.selected_type, TowerType::Sniper);
    }

    #[test]
    fn test_wave_progression() {
        let mut state = setup_test_state();
        state.start_next_wave();
        assert_eq!(state.wave, 1);
    }
}