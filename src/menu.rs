use crate::entities::TowerType;

pub struct GameMenu;

impl GameMenu {
    pub fn format_ui_text(
        gold: u32,
        health: u32,
        wave: u32,
        selected_type: TowerType,
    ) -> String {
        format!(
            "GOLD: {} | HP: {} | WAVE: {}\n\
             [1] BASIC: 100$ {}\n\
             [2] SNIPER: 250$ {}\n\
             [3] SPLASH: 200$ {}\n\
             SELECTED: {:?}",
            gold,
            health,
            wave,
            if matches!(selected_type, TowerType::Basic) { "<--" } else { "" },
            if matches!(selected_type, TowerType::Sniper) { "<--" } else { "" },
            if matches!(selected_type, TowerType::Splash) { "<--" } else { "" },
            selected_type
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::TowerType;

    #[test]
    fn test_ui_text_contains_stats() {
        let text = GameMenu::format_ui_text(999, 50, 5, TowerType::Basic);
        assert!(text.contains("GOLD: 999"));
        assert!(text.contains("HP: 50"));
        assert!(text.contains("WAVE: 5"));
    }

    #[test]
    fn test_ui_selection_indicator() {
        let text_basic = GameMenu::format_ui_text(100, 20, 1, TowerType::Basic);
        assert!(text_basic.contains("BASIC: 100$ <--"));
        assert!(!text_basic.contains("SNIPER: 250$ <--"));

        let text_sniper = GameMenu::format_ui_text(100, 20, 1, TowerType::Sniper);
        assert!(text_sniper.contains("SNIPER: 250$ <--"));
        assert!(!text_sniper.contains("BASIC: 100$ <--"));
    }
}