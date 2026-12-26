use crate::render::{
    data::{self, Data},
    layout,
};
use std::time::Duration;
use tokio::{sync::RwLock, time::Instant};

/// Older readings are shown as unavailable rather than passed off as current.
const MAX_AGE: Duration = Duration::from_secs(3 * 60 * 60);

pub struct App {
    pub weather: RwLock<Option<(data::Weather, Instant)>>,
    pub timezone: chrono_tz::Tz,
    pub slots: Vec<layout::Slot>,
    pub message: RwLock<String>,
    pub message_path: String,
    pub device_token: Option<String>,
}

impl App {
    pub async fn frame(&self) -> layout::Frame {
        let now = chrono::Utc::now().with_timezone(&self.timezone);
        let data = Data {
            date: now.format("%A, %B %-d").to_string(),
            weather: self
                .weather
                .read()
                .await
                .as_ref()
                .filter(|(_, fetched)| fetched.elapsed() < MAX_AGE)
                .map(|(w, _)| w.clone()),
            message: self.message.read().await.clone(),
        };
        layout::render(&self.slots, &data)
    }
}
