#[derive(Debug, Clone)]
pub struct AudioConfig {
    pub confidence_threshold: f32, // Prag sigurnosti (npr. 12.5)
    pub alpha: f32,                // EMA tromost (0.05 - 1.0)
    pub bleed: f32,                // Potiskivanje harmonika (0.0 - 0.5)
    pub simplify: bool,            // Rhythm mod (true) vs Detailed (false)
    pub selected_idx: usize,       // Trenutno izabrani klizač (0..=3)
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            confidence_threshold: 6.5,
            alpha: 0.35,
            bleed: 0.25,
            simplify: true,
            selected_idx: 0,
        }
    }
}

impl AudioConfig {
    pub fn next_param(&mut self) {
        self.selected_idx = (self.selected_idx + 1) % 4;
    }

    pub fn prev_param(&mut self) {
        self.selected_idx = if self.selected_idx == 0 {
            3
        } else {
            self.selected_idx - 1
        };
    }

    pub fn adjust(&mut self, increase: bool) {
        let dir = if increase { 1.0 } else { -1.0 };
        match self.selected_idx {
            0 => {
                self.confidence_threshold = (self.confidence_threshold + dir * 0.5).clamp(1.0, 25.0)
            }
            1 => self.alpha = (self.alpha + dir * 0.05).clamp(0.05, 1.0),
            2 => self.bleed = (self.bleed + dir * 0.05).clamp(0.0, 0.5),
            3 => self.simplify = !self.simplify,
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ChordReading {
    pub chord_name: String,
    pub confidence: f32,
    pub is_active: bool,
}
