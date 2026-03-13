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
    pub upgrade_cost: u32,
    pub range: f32,
    pub fire_rate: f32,
    pub color: Color,
}

impl TowerType {
    pub fn stats(&self, level: u32) -> TowerStats {
        let level_f = level as f32;
        let stats_mult = 1.0 + (level_f - 1.0).powf(0.7) * 0.3;
        let cost_mult = level_f.powf(1.2);

        match self {
            TowerType::Basic => TowerStats {
                cost: 100,
                upgrade_cost: (100.0 * cost_mult) as u32,
                range: 150.0 * stats_mult,
                fire_rate: 1.0 * stats_mult,
                color: Color::new(0.1, 0.8, 0.1, 1.0),
            },
            TowerType::Sniper => TowerStats {
                cost: 250,
                upgrade_cost: (200.0 * cost_mult) as u32,
                range: 350.0 * stats_mult,
                fire_rate: 0.5 * stats_mult,
                color: Color::new(0.1, 0.1, 0.9, 1.0),
            },
            TowerType::Splash => TowerStats {
                cost: 200,
                upgrade_cost: (180.0 * cost_mult) as u32,
                range: 120.0 * stats_mult,
                fire_rate: 0.7 * stats_mult,
                color: Color::new(0.9, 0.5, 0.1, 1.0),
            },
        }
    }

    pub fn projectile_style(&self) -> (Color, f32, bool) {
        match self {
            TowerType::Basic => (Color::YELLOW, 4.0, false),
            TowerType::Sniper => (Color::new(0.0, 1.0, 1.0, 1.0), 2.5, false),
            TowerType::Splash => (Color::new(1.0, 0.3, 0.0, 1.0), 8.0, true),
        }
    }

    pub fn damage_multiplier(&self, enemy_type: EnemyType) -> f32 {
        match (self, enemy_type) {
            (TowerType::Sniper, EnemyType::Tank) => 2.5,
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
    pub source_tower_type: TowerType,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tower_stats_scaling() {
        let t_type = TowerType::Basic;
        let s1 = t_type.stats(1);
        let s2 = t_type.stats(2);
        assert!(s2.upgrade_cost > s1.upgrade_cost);
        assert!(s2.range > s1.range);
    }

    #[test]
    fn test_projectile_styles() {
        let (c1, _, is_sq1) = TowerType::Basic.projectile_style();
        let (c3, _, is_sq3) = TowerType::Splash.projectile_style();
        assert_ne!(c1, c3);
        assert_eq!(is_sq1, false);
        assert_eq!(is_sq3, true);
    }

    #[test]
    fn test_damage_multipliers() {
        assert_eq!(TowerType::Sniper.damage_multiplier(EnemyType::Tank), 2.5);
    }
}