#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn initial_gold(&self) -> u32 {
        match self {
            Difficulty::Easy => 600,
            Difficulty::Medium => 400,
            Difficulty::Hard => 250,
        }
    }
    pub fn initial_health(&self) -> u32 {
        match self {
            Difficulty::Easy => 30,
            Difficulty::Medium => 20,
            Difficulty::Hard => 10,
        }
    }
    pub fn enemy_hp_multiplier(&self) -> f32 {
        match self {
            Difficulty::Easy => 0.8,
            Difficulty::Medium => 1.0,
            Difficulty::Hard => 1.3,
        }
    }
}