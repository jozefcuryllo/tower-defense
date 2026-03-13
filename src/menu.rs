use crate::entities::{TowerType, EnemyType};

pub struct GameMenu;

impl GameMenu {
    pub fn format_ui_full(
        gold: u32,
        health: u32,
        wave: u32,
        selected_type: TowerType,
        upgrade_info: Option<(u32, u32)>,
        next_enemy: EnemyType,
    ) -> String {
        let mut ui = format!(
            "GOLD: {} | HP: {} | WAVE: {}\n\
             NEXT ENEMY TYPE: {:?}\n\
             [1] BASIC: 100$ {}\n\
             [2] SNIPER: 250$ {}\n\
             [3] SPLASH: 200$ {}\n\
             SELECTED: {:?}",
            gold,
            health,
            wave,
            next_enemy,
            if matches!(selected_type, TowerType::Basic) { "<--" } else { "" },
            if matches!(selected_type, TowerType::Sniper) { "<--" } else { "" },
            if matches!(selected_type, TowerType::Splash) { "<--" } else { "" },
            selected_type
        );

        if let Some((level, cost)) = upgrade_info {
            ui.push_str(&format!("\n\nUPGRADE HOVERED: Lvl {} -> {} (Cost: {}$)", level, level + 1, cost));
            if gold < cost {
                ui.push_str(" [NOT ENOUGH GOLD]");
            } else {
                ui.push_str(" [RMB TO UPGRADE]");
            }
        }
        ui
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{TowerType, EnemyType};

    #[test]
    fn test_ui_contains_next_enemy_info() {
        let text = GameMenu::format_ui_full(200, 20, 1, TowerType::Basic, None, EnemyType::Tank);
        assert!(text.contains("NEXT ENEMY TYPE: Tank"));
    }

    #[test]
    fn test_upgrade_hover_display_logic() {
        let text = GameMenu::format_ui_full(200, 20, 1, TowerType::Basic, Some((1, 150)), EnemyType::Normal);
        assert!(text.contains("UPGRADE HOVERED: Lvl 1 -> 2"));
        assert!(text.contains("Cost: 150$"));
        assert!(text.contains("[RMB TO UPGRADE]"));
    }

    #[test]
    fn test_upgrade_hover_insufficient_gold() {
        let text = GameMenu::format_ui_full(50, 20, 1, TowerType::Basic, Some((1, 150)), EnemyType::Normal);
        assert!(text.contains("[NOT ENOUGH GOLD]"));
        assert!(!text.contains("[RMB TO UPGRADE]"));
    }

    #[test]
    fn test_ui_selection_indicators() {
        let text = GameMenu::format_ui_full(100, 20, 1, TowerType::Sniper, None, EnemyType::Normal);
        assert!(text.contains("SNIPER: 250$ <--"));
        assert!(!text.contains("BASIC: 100$ <--"));
    }

    #[test]
    fn test_ui_formatting_base_stats() {
        let text = GameMenu::format_ui_full(777, 88, 9, TowerType::Splash, None, EnemyType::Fast);
        assert!(text.contains("GOLD: 777"));
        assert!(text.contains("HP: 88"));
        assert!(text.contains("WAVE: 9"));
        assert!(text.contains("SPLASH: 200$ <--"));
    }
}