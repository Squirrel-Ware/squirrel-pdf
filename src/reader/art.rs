// CPU-side resources. The native window never needs a browser or external assets.
use std::sync::OnceLock;
pub fn image(input: &'static [u8]) -> Vec<u8> {
    let mut png = png::Decoder::new(input)
        .read_info()
        .expect("bundled drawing");
    let mut data = vec![0; png.output_buffer_size()];
    let info = png.next_frame(&mut data).expect("bundled drawing");
    data.truncate(info.buffer_size());
    data
}
pub fn landscape(fa: bool) -> &'static [u8] {
    static BANNER: [OnceLock<Vec<u8>>; 2] = [OnceLock::new(), OnceLock::new()];
    BANNER[usize::from(fa)].get_or_init(|| {
        let data = image(include_bytes!("../../design/harbor.png"));
        let mut pixels = vec![0; 1920 * 472 * 4];
        for (i, p) in data.chunks_exact(3).enumerate() {
            let x = if fa { 1919 - i % 1920 } else { i % 1920 };
            let n = (i / 1920 * 1920 + x) * 4;
            pixels[n..n + 4].copy_from_slice(&[p[2], p[1], p[0], 255]);
        }
        pixels
    })
}
pub fn symbol(name: &str, ink: u32, back: u32) -> (Vec<u8>, i32) {
    static MASKS: OnceLock<Vec<u8>> = OnceLock::new();
    static LOGO: OnceLock<Vec<u8>> = OnceLock::new();
    let logo = name == "logo";
    let size = if logo { 96 } else { 48 };
    let raw = if logo {
        LOGO.get_or_init(|| image(include_bytes!("../../design/logo.png")))
            .as_slice()
    } else {
        let icons = MASKS.get_or_init(|| image(include_bytes!("../../design/icons.png")));
        let offset = include_str!("../../design/icons.txt")
            .lines()
            .position(|v| v == name)
            .unwrap_or_default()
            * 2304;
        &icons[offset..offset + 2304]
    };
    let mut out = vec![0; size * size * 4];
    let bg = back.to_le_bytes();
    let fg = ink.to_le_bytes();
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let a = if logo { raw[i * 4 + 3] } else { raw[i] } as u32;
        for k in 0..3 {
            let v = if logo { raw[i * 4 + 2 - k] } else { fg[k] };
            px[k] = ((a * v as u32 + (255 - a) * bg[k] as u32 + 127) / 255) as u8;
        }
        px[3] = 255;
    }
    (out, size as i32)
}
