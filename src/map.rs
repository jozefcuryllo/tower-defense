pub const WINDOW_WIDTH: f32 = 800.0;
pub const WINDOW_HEIGHT: f32 = 600.0;
pub const GRID_SIZE: f32 = 40.0;

pub struct GameMap {
    pub path: Vec<(f32, f32)>,
}

impl GameMap {
    pub fn new() -> Self {
        Self {
            path: vec![
                (0.0, 300.0),
                (200.0, 300.0),
                (200.0, 100.0),
                (600.0, 100.0),
                (600.0, 500.0),
                (800.0, 500.0),
            ],
        }
    }

    pub fn is_on_path(&self, x: f32, y: f32) -> bool {
        for i in 0..self.map_path_segments().len() {
            let (p1, p2) = self.map_path_segments()[i];
            let buffer = GRID_SIZE / 2.0;
            
            let min_x = p1.0.min(p2.0) - buffer;
            let max_x = p1.0.max(p2.0) + buffer;
            let min_y = p1.1.min(p2.1) - buffer;
            let max_y = p1.1.max(p2.1) + buffer;

            if x >= min_x && x <= max_x && y >= min_y && y <= max_y {
                return true;
            }
        }
        false
    }

    fn map_path_segments(&self) -> Vec<((f32, f32), (f32, f32))> {
        let mut segments = Vec::new();
        for i in 0..self.path.len() - 1 {
            segments.push((self.path[i], self.path[i+1]));
        }
        segments
    }
}