use ggez::graphics::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TowerType {
    Basic,
    Sniper,
    Splash,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyType {
    Normal,
    Fast,
    Tank,
}

pub struct TowerStats {
    pub cost: u32,
    pub range: f32,
    pub fire_rate: f32,
    pub color: Color,
}

impl TowerType {
    pub fn stats(&self, level: u32) -> TowerStats {
        let multiplier = 1.0 + (level as f32 - 1.0) * 0.5;
        match self {
            TowerType::Basic => TowerStats {
                cost: 100,
                range: 150.0 * multiplier,
                fire_rate: 1.0 * multiplier,
                color: Color::new(0.1, 0.8, 0.1, 1.0),
            },
            TowerType::Sniper => TowerStats {
                cost: 250,
                range: 350.0 * multiplier,
                fire_rate: 0.5 * multiplier,
                color: Color::new(0.1, 0.1, 0.9, 1.0),
            },
            TowerType::Splash => TowerStats {
                cost: 200,
                range: 100.0 * multiplier,
                fire_rate: 0.8 * multiplier,
                color: Color::new(0.9, 0.5, 0.1, 1.0),
            },
        }
    }

    pub fn damage_multiplier(&self, enemy_type: EnemyType) -> f32 {
        match (self, enemy_type) {
            (TowerType::Sniper, EnemyType::Tank) => 2.0,
            (TowerType::Splash, EnemyType::Fast) => 1.5,
            (TowerType::Basic, EnemyType::Normal) => 1.2,
            _ => 1.0,
        }
    }
}

pub struct Tower {
    pub x: f32,
    pub y: f32,
    pub cooldown: f32,
    pub t_type: TowerType,
    pub level: u32,
}

pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub health: f32,
    pub max_health: f32,
    pub path_index: usize,
    pub speed: f32,
    pub e_type: EnemyType,
}

impl EnemyType {
    pub fn color(&self) -> Color {
        match self {
            EnemyType::Normal => Color::RED,
            EnemyType::Fast => Color::new(1.0, 1.0, 0.0, 1.0),
            EnemyType::Tank => Color::new(0.5, 0.0, 0.5, 1.0),
        }
    }
}

pub struct Projectile {
    pub x: f32,
    pub y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub damage: f32,
    pub splash_radius: f32,
    pub source_tower_type: TowerType,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tower_stats_scaling() {
        let t_type = TowerType::Basic;
        let stats_l2 = t_type.stats(2);
        assert_eq!(stats_l2.range, 150.0 * 1.5);
    }

    #[test]
    fn test_enemy_type_colors() {
        assert_ne!(EnemyType::Normal.color(), EnemyType::Fast.color());
    }

    #[test]
    fn test_damage_multipliers() {
        assert_eq!(TowerType::Sniper.damage_multiplier(EnemyType::Tank), 2.0);
        assert_eq!(TowerType::Basic.damage_multiplier(EnemyType::Tank), 1.0);
    }
}