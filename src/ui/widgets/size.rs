use egui::Margin;

#[derive(Default)]
pub enum Size {
    Small,
    #[default]
    Medium,
}

impl Size {
    pub fn inner_margin(&self) -> Margin {
        match self {
            Size::Small => egui::Margin::symmetric(5, 5),
            Size::Medium => egui::Margin::symmetric(10, 10),
        }
    }
}
