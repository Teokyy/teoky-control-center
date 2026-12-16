use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub project: String,
    pub priority: Priority,
    pub done: bool,
    pub created_at: String,
    pub due_at: Option<String>,
    pub last_notified_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority { Low, Normal, High, Urgent }

impl Priority {
    pub fn label(self) -> &'static str {
        match self { Self::Low => "Низкий", Self::Normal => "Обычный", Self::High => "Высокий", Self::Urgent => "Срочно" }
    }
    pub fn color(self) -> egui::Color32 {
        match self {
            Self::Low => egui::Color32::from_rgb(130, 145, 160),
            Self::Normal => egui::Color32::from_rgb(165, 175, 190),
            Self::High => egui::Color32::from_rgb(195, 198, 205),
            Self::Urgent => egui::Color32::from_rgb(225, 228, 234),
        }
    }
}
