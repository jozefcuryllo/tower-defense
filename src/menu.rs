use crate::entities::{TowerType, EnemyType};

pub struct UpgradeDetails {
    pub current_lv: u32,
    pub next_lv: u32,
    pub cost: u32,
    pub current_range: f32,
    pub next_range: f32,
    pub current_rate: f32,
    pub next_rate: f32,
    pub can_afford: bool,
}

pub struct GameMenu;

impl GameMenu {
    pub fn get_upgrade_details(gold: u32, t_type: TowerType, level: u32) -> UpgradeDetails {
        let cur = t_type.stats(level);
        let next = t_type.stats(level + 1);
        UpgradeDetails {
            current_lv: level,
            next_lv: level + 1,
            cost: cur.upgrade_cost,
            current_range: cur.range,
            next_range: next.range,
            current_rate: cur.fire_rate,
            next_rate: next.fire_rate,
            can_afford: gold >= cur.upgrade_cost,
        }
    }

    pub fn format_ui_full(
        gold: u32,
        health: u32,
        wave: u32,
        selected_type: TowerType,
        next_enemy: EnemyType,
    ) -> String {
        format!(
            "GOLD: {} | HP: {} | WAVE: {}\n\
             NEXT ENEMY: {:?}\n\
             [1] BASIC [2] SNIPER [3] SPLASH\n\
             SELECTED: {:?}\n\
             [RMB] UPGRADE | [LMB] PLACE",
            gold, health, wave, next_enemy, selected_type
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{TowerType, EnemyType};

    #[test]
    fn test_upgrade_details_cost_scaling() {
        let d1 = GameMenu::get_upgrade_details(1000, TowerType::Basic, 1);
        let d2 = GameMenu::get_upgrade_details(1000, TowerType::Basic, 2);
        assert!(d2.cost > d1.cost);
    }

    #[test]
    fn test_ui_contains_next_enemy() {
        let text = GameMenu::format_ui_full(100, 20, 1, TowerType::Basic, EnemyType::Fast);
        assert!(text.contains("Fast"));
    }
}