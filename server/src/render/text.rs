use embedded_graphics::{pixelcolor::BinaryColor, prelude::*};
use u8g2_fonts::{
    FontRenderer,
    types::{FontColor, HorizontalAlignment, VerticalPosition},
};

/// Draws one line, centred on `top_center.x`.
pub fn centered<D>(font: &FontRenderer, s: &str, top_center: Point, t: &mut D)
where
    D: DrawTarget<Color = BinaryColor>,
{
    let _ = font.render_aligned(
        s,
        top_center,
        VerticalPosition::Top,
        HorizontalAlignment::Center,
        FontColor::Transparent(BinaryColor::On),
        t,
    );
}

/// Phone keyboards type curly punctuation, which these Latin-1 fonts lack.
pub fn plain(s: &str) -> String {
    s.replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201c}', '\u{201d}'], "\"")
        .replace(['\u{2013}', '\u{2014}'], "-")
        .replace('\u{2026}', "...")
}

pub fn width(font: &FontRenderer, s: &str) -> u32 {
    font.get_rendered_dimensions(s, Point::zero(), VerticalPosition::Top)
        .ok()
        .and_then(|d| d.bounding_box)
        .map_or(0, |b| b.size.width)
}

/// Greedy word wrap. A single word wider than `max` is left to be clipped.
pub fn wrap(font: &FontRenderer, s: &str, max: u32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in s.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && width(font, &candidate) > max {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = candidate;
            }
        }
        lines.push(line);
    }
    lines
}
