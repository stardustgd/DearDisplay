use crate::render::{data::Data, layout};
use tokio::sync::RwLock;

pub struct App {
    pub slots: Vec<layout::Slot>,
    pub message: RwLock<String>,
    pub message_path: String,
    pub device_token: Option<String>,
}

impl App {
    pub async fn frame(&self) -> layout::Frame {
        let now = chrono::Utc::now().with_timezone(&chrono_tz::America::Los_Angeles);
        let data = Data {
            date: now.format("%A, %B %-d").to_string(),
            weather: None, // TODO: filled by the Open-Meteo task
            message: self.message.read().await.clone(),
        };
        layout::render(&self.slots, &data)
    }
}
