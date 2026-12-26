use super::{canvas::Canvas, data::Data, widgets::*};
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
};

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Date(Date),
    Weather(Weather),
    Message(Message),
}

impl Kind {
    fn widget(&self) -> &dyn Widget {
        match self {
            Kind::Date(w) => w,
            Kind::Weather(w) => w,
            Kind::Message(w) => w,
        }
    }
}

#[derive(serde::Deserialize)]
pub struct Slot {
    #[serde(flatten)]
    kind: Kind,
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    #[serde(default)]
    border: bool,
}

pub type Frame = Canvas;

pub fn render(slots: &[Slot], data: &Data) -> Frame {
    let mut canvas = Canvas::new();
    for s in slots {
        let area = Rectangle::new(Point::new(s.x, s.y), Size::new(s.w, s.h));
        if s.border {
            let Ok(()) = area
                .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2))
                .draw(&mut canvas);
        }
        s.kind.widget().render(data, area, &mut canvas.clipped(&area));
    }
    canvas
}

pub fn fits(slots: &[Slot], data: &Data) -> bool {
    slots.iter().all(|s| {
        let area = Rectangle::new(Point::new(s.x, s.y), Size::new(s.w, s.h));
        s.kind.widget().fits(data, area)
    })
}
