use iced::Color as Rgba;

pub const BACKGROUND: Rgba = hex(0x1e1e1e);
pub const SURFACE: Rgba = hex(0x2a2a2a);
pub const TEXT: Rgba = hex(0xffffff);

const fn hex(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}
