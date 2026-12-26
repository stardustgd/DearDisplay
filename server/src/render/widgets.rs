use super::{canvas::Canvas, data::Data, text};
use embedded_graphics::{
    draw_target::Clipped, prelude::*, primitives::Rectangle,
};
use u8g2_fonts::{FontRenderer, fonts};

pub type Target<'a> = Clipped<'a, Canvas>;

pub trait Widget {
    /// Draw inside `area`. Anything outside it is clipped.
    fn render(&self, data: &Data, area: Rectangle, t: &mut Target);

    /// False if some content would be cut off in `area`.
    fn fits(&self, _data: &Data, _area: Rectangle) -> bool {
        true
    }
}

const BIG: FontRenderer = FontRenderer::new::<fonts::u8g2_font_logisoso62_tn>()
    .with_ignore_unknown_chars(true);
const TITLE: FontRenderer = FontRenderer::new::<fonts::u8g2_font_helvB24_tf>()
    .with_ignore_unknown_chars(true);
const BODY: FontRenderer = FontRenderer::new::<fonts::u8g2_font_helvR18_tf>()
    .with_ignore_unknown_chars(true);

fn top_center(area: Rectangle, dy: i32) -> Point {
    Point::new(area.center().x, area.top_left.y + dy)
}

#[derive(serde::Deserialize)]
pub struct Date;

impl Widget for Date {
    fn render(&self, data: &Data, area: Rectangle, t: &mut Target) {
        text::centered(&TITLE, &data.date, top_center(area, 10), t);
    }
}

#[derive(serde::Deserialize)]
pub struct Weather;

impl Widget for Weather {
    fn render(&self, data: &Data, area: Rectangle, t: &mut Target) {
        let Some(w) = &data.weather else {
            return text::centered(&BODY, "Weather unavailable", top_center(area, 20), t);
        };
        text::centered(&BIG, &w.temp.to_string(), top_center(area, 10), t);
        text::centered(&TITLE, &w.place, top_center(area, 90), t);
        text::centered(&BODY, &w.summary, top_center(area, 128), t);

        let column = area.size.width as i32 / w.days.len().max(1) as i32;
        for (i, d) in w.days.iter().enumerate() {
            let x = area.top_left.x + column * i as i32 + column / 2;
            let y = area.top_left.y + 180;
            text::centered(&TITLE, &d.name, Point::new(x, y), t);
            let range = format!("{}° / {}°", d.high, d.low);
            text::centered(&BODY, &range, Point::new(x, y + 38), t);
        }
    }
}

#[derive(serde::Deserialize)]
pub struct Message;

const LINE: i32 = 34;

impl Message {
    /// The wrapped lines, and how many of them `area` has room for.
    fn lines(data: &Data, area: Rectangle) -> (Vec<String>, usize) {
        let message = text::plain(&data.message);
        let lines = text::wrap(&BODY, &message, area.size.width.saturating_sub(32));
        (lines, (area.size.height as i32 / LINE).max(0) as usize)
    }
}

impl Widget for Message {
    fn render(&self, data: &Data, area: Rectangle, t: &mut Target) {
        let (lines, room) = Self::lines(data, area);
        let shown = lines.len().min(room);
        let mut y = (area.size.height as i32 - shown as i32 * LINE) / 2;
        for line in &lines[..shown] {
            text::centered(&BODY, line, top_center(area, y), t);
            y += LINE;
        }
    }

    fn fits(&self, data: &Data, area: Rectangle) -> bool {
        let (lines, room) = Self::lines(data, area);
        // A single very long word can also overflow sideways.
        lines.len() <= room && lines.iter().all(|l| text::width(&BODY, l) <= area.size.width)
    }
}
