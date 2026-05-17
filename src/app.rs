use crate::quarter::QuarterData;
use color_eyre::Result;

pub struct App {
    pub data: QuarterData,
    pub selected_pillar: usize,
}

impl App {
    pub fn new() -> Result<Self> {
        // This gets the absolute path to your project root folder at compile time
        let root_dir = env!("CARGO_MANIFEST_DIR");
        let yaml_path = format!("{}/config/config.example.yaml", root_dir);

        let data = QuarterData::load(&yaml_path)?;
        Ok(Self {
            data,
            selected_pillar: 0,
        })
    }

    pub fn next_pillar(&mut self) {
        if self.selected_pillar + 1 < self.data.pillars.len() {
            self.selected_pillar += 1;
        }
    }

    pub fn previous_pillar(&mut self) {
        if self.selected_pillar > 0 {
            self.selected_pillar -= 1;
        }
    }

    pub fn selected_pillar(&self) -> &crate::quarter::Pillar {
        &self.data.pillars[self.selected_pillar]
    }
}
