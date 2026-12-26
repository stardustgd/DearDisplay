//! Fetches Open-Meteo in the background so rendering never waits on the network.
use crate::{
    render::data::{Day, Weather},
    state::App,
};
use anyhow::Context;
use chrono::NaiveDate;
use std::{sync::Arc, time::Duration};
use tokio::time::Instant;

const REFRESH: Duration = Duration::from_secs(30 * 60);
const RETRY: Duration = Duration::from_secs(2 * 60);

pub struct Config {
    pub url: String,
    pub latitude: f64,
    pub longitude: f64,
    pub place: String,
}

#[derive(serde::Deserialize)]
struct Response {
    current: Current,
    daily: Daily,
}

#[derive(serde::Deserialize)]
struct Current {
    time: String,
    temperature_2m: f64,
    weather_code: u8,
}

#[derive(serde::Deserialize)]
struct Daily {
    time: Vec<NaiveDate>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
}

/// WMO weather codes, as Open-Meteo reports them.
fn describe(code: u8) -> &'static str {
    match code {
        0 => "Clear",
        1 => "Mostly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95..=99 => "Thunderstorm",
        _ => "Unknown",
    }
}

fn convert(r: Response, place: &str) -> Weather {
    // "Today" is the date at the location, not the server's UTC date.
    let today = r.current.time.get(..10).and_then(|d| d.parse::<NaiveDate>().ok());
    let d = r.daily;
    let days = d
        .time
        .iter()
        .zip(d.temperature_2m_max.iter().zip(&d.temperature_2m_min))
        .filter(|(date, _)| today.is_none_or(|t| **date > t))
        .take(5)
        .map(|(date, (high, low))| Day {
            name: date.format("%a").to_string(),
            high: high.round() as i32,
            low: low.round() as i32,
        })
        .collect();
    Weather {
        place: place.to_string(),
        temp: r.current.temperature_2m.round() as i32,
        summary: describe(r.current.weather_code).to_string(),
        days,
    }
}

async fn fetch(client: &reqwest::Client, c: &Config, timezone: &str) -> anyhow::Result<Weather> {
    let response: Response = client
        .get(&c.url)
        .query(&[
            ("latitude", c.latitude.to_string()),
            ("longitude", c.longitude.to_string()),
            ("current", "temperature_2m,weather_code".into()),
            ("daily", "temperature_2m_max,temperature_2m_min".into()),
            ("temperature_unit", "fahrenheit".into()),
            ("timezone", timezone.into()),
            ("forecast_days", "6".into()),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
        .context("unexpected response")?;
    Ok(convert(response, &c.place))
}

pub async fn run(app: Arc<App>, config: Config) -> anyhow::Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    loop {
        let wait = match fetch(&client, &config, app.timezone.name()).await {
            Ok(w) => {
                *app.weather.write().await = Some((w, Instant::now()));
                REFRESH
            }
            Err(e) => {
                // Keep the last good result; state.rs expires it if it gets too old.
                tracing::warn!("weather fetch failed: {e:#}");
                RETRY
            }
        };
        tokio::time::sleep(wait).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_today_and_rounds() {
        let json = r#"{"current":{"time":"2026-12-26T17:00","temperature_2m":57.6,"weather_code":2},
          "daily":{"time":["2026-12-26","2026-12-27"],
          "temperature_2m_max":[60.0,62.5],"temperature_2m_min":[40.0,41.4]}}"#;
        let w = convert(serde_json::from_str(json).unwrap(), "Home");
        assert_eq!((w.temp, w.summary.as_str(), w.days.len()), (58, "Partly cloudy", 1));
        assert_eq!((w.days[0].name.as_str(), w.days[0].high, w.days[0].low), ("Sun", 63, 41));
    }
}
