use crate::difficulty::Difficulty;
use crate::entities::{Enemy, EnemyType};
use crate::map::GameMap;

pub struct WaveManager;

impl WaveManager {
    pub fn get_enemy_count(wave: u32, difficulty: Difficulty) -> u32 {
        let base_count = match difficulty {
            Difficulty::Easy => 3,
            Difficulty::Medium => 5,
            Difficulty::Hard => 7,
        };
        base_count + wave * 2
    }

    pub fn create_enemy(wave: u32, difficulty: Difficulty, map: &GameMap, spawn_idx: u32) -> Enemy {
        let mult = difficulty.enemy_hp_multiplier();
        let e_type = if wave >= 10 && spawn_idx % 7 == 0 { EnemyType::Tank }
                     else if wave >= 3 && spawn_idx % 4 == 0 { EnemyType::Fast }
                     else { EnemyType::Normal };

        let (hp_b, spd_b) = match e_type {
            EnemyType::Normal => (45.0, 85.0),
            EnemyType::Fast => (25.0, 150.0),
            EnemyType::Tank => (150.0, 55.0),
        };

        let hp = (hp_b + (wave as f32 * 18.0)) * mult;
        let speed = spd_b + (wave as f32 * 2.5).min(120.0);

        Enemy {
            x: map.path[0].0,
            y: map.path[0].1,
            health: hp,
            max_health: hp,
            path_index: 1,
            speed,
            e_type,
        }
    }
}