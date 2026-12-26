use embedded_graphics::{pixelcolor::BinaryColor, prelude::*};

pub const WIDTH: u32 = 800;
pub const HEIGHT: u32 = 480;
const STRIDE: usize = WIDTH as usize / 8;

/// 1 bit per pixel, MSB first, 1 = black: the format the firmware already draws.
pub struct Canvas {
    pub buf: Vec<u8>,
}

impl Canvas {
    pub fn new() -> Self {
        Self { buf: vec![0; STRIDE * HEIGHT as usize] }
    }

    pub fn png(&self) -> anyhow::Result<Vec<u8>> {
        let img = image::GrayImage::from_fn(WIDTH, HEIGHT, |x, y| {
            let bit = self.buf[y as usize * STRIDE + x as usize / 8] & (0x80 >> (x % 8));
            image::Luma([if bit != 0 { 0 } else { 255 }])
        });
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png)?;
        Ok(out.into_inner())
    }
}

impl OriginDimensions for Canvas {
    fn size(&self) -> Size {
        Size::new(WIDTH, HEIGHT)
    }
}

impl DrawTarget for Canvas {
    type Color = BinaryColor;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<BinaryColor>>,
    {
        for Pixel(p, color) in pixels {
            if p.x < 0 || p.y < 0 || p.x >= WIDTH as i32 || p.y >= HEIGHT as i32 {
                continue;
            }
            let byte = &mut self.buf[p.y as usize * STRIDE + p.x as usize / 8];
            let mask = 0x80 >> (p.x % 8);
            if color.is_on() { *byte |= mask } else { *byte &= !mask }
        }
        Ok(())
    }
}
