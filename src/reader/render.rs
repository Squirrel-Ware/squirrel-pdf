use squirrel_pdf::{session::raster, Result};
use std::{
    io::Cursor,
    path::PathBuf,
    sync::mpsc::{self, Sender},
};
use tao::event_loop::EventLoopProxy;
use windows::{
    core::HSTRING,
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Graphics::Imaging::BitmapEncoder,
    Storage::{
        StorageFile,
        Streams::{Buffer, DataReader, InMemoryRandomAccessStream, InputStreamOptions},
    },
    Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED},
};
#[derive(Clone, PartialEq, Debug)]
pub struct Job {
    pub path: PathBuf,
    pub page: u32,
    pub area: (i32, i32),
    pub zoom: i32,
    pub width: bool,
    pub turns: u8,
}
pub struct Image {
    pub count: u32,
    pub pixels: Vec<u8>,
    pub size: (i32, i32),
    pub display: (i32, i32),
}
pub type Response = (Job, std::result::Result<Image, String>);
fn paint(d: &PdfDocument, j: &Job) -> Result<Image> {
    let count = d.PageCount()?;
    if count == 0 {
        return Err("No pages".into());
    }
    let page = d.GetPage(j.page.clamp(1, count) - 1)?;
    let size = page.Size()?;
    let (w, h) = (size.Width as f64, size.Height as f64);
    if !(w > 0. && h > 0. && w.is_finite() && h.is_finite()) {
        return Err("Invalid size".into());
    }
    let swap = !j.turns.is_multiple_of(2);
    let (w, h) = if swap { (h, w) } else { (w, h) };
    let (aw, ah) = j.area;
    let base = if j.width {
        aw as f64
    } else {
        (aw as f64).min(ah as f64 * w / h)
    };
    let width = (base * j.zoom as f64 / 100.).clamp(1., 30000.);
    let display = (width as i32, (width * h / w).clamp(1., 30000.) as i32);
    let (rx, ry) = raster(w, h, width);
    let (x, y) = if swap { (ry, rx) } else { (rx, ry) };
    let opts = PdfPageRenderOptions::new()?;
    opts.SetDestinationWidth(x)?;
    opts.SetDestinationHeight(y)?;
    opts.SetBitmapEncoderId(BitmapEncoder::PngEncoderId()?)?;
    let stream = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&stream, &opts)?.get()?;
    page.Close()?;
    let len = u32::try_from(stream.Size()?)?;
    if len > 32000000 {
        return Err("Page too large".into());
    }
    let buf = stream
        .GetInputStreamAt(0)?
        .ReadAsync(&Buffer::Create(len)?, len, InputStreamOptions::None)?
        .get()?;
    let mut bytes = vec![0; len as usize];
    DataReader::FromBuffer(&buf)?.ReadBytes(&mut bytes)?;
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = decoder.read_info()?;
    if r.info().width != x || r.info().height != y {
        return Err("Unexpected page dimensions".into());
    }
    let mut pixels = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut pixels)?;
    if info.color_type == png::ColorType::Rgb {
        let mut out = Vec::with_capacity((x * y * 4) as usize);
        for p in pixels.chunks_exact(3) {
            out.extend([p[2], p[1], p[0], 255])
        }
        pixels = out;
    } else if info.color_type == png::ColorType::Rgba {
        for p in pixels.chunks_exact_mut(4) {
            p.swap(0, 2);
            if p[3] < 255 {
                let a = p[3] as u16;
                for c in &mut p[..3] {
                    *c = ((*c as u16 * a) / 255 + 255 - a) as u8;
                }
            }
        }
    } else {
        return Err("Unsupported bitmap".into());
    }
    Ok(Image {
        count,
        pixels: squirrel_pdf::session::turn_pixels(pixels, x, y, j.turns),
        size: (rx as i32, ry as i32),
        display,
    })
}
pub fn worker(proxy: EventLoopProxy<super::Message>) -> Sender<Vec<Job>> {
    let (tx, rx) = mpsc::channel::<Vec<Job>>();
    std::thread::spawn(move || {
        let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
        let mut docs: Vec<(PathBuf, PdfDocument)> = vec![];
        while let Ok(mut jobs) = rx.recv() {
            if jobs.is_empty() {
                docs.clear()
            }
            while let Ok(new) = rx.try_recv() {
                if new.is_empty() {
                    docs.clear()
                }
                jobs = new
            }
            docs.retain(|(p, _)| jobs.iter().any(|j| j.path == *p));
            for job in jobs {
                let result = (|| -> Result<Image> {
                    if init.is_err() {
                        return Err("WinRT unavailable".into());
                    }
                    if !docs.iter().any(|(p, _)| p == &job.path) {
                        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(
                            job.path.as_os_str(),
                        ))?
                        .get()?;
                        let pdf = PdfDocument::LoadFromFileAsync(&file)?.get()?;
                        docs.push((job.path.clone(), pdf));
                    }
                    paint(&docs.iter().find(|t| t.0 == job.path).unwrap().1, &job)
                })()
                .map_err(|e| e.to_string());
                if proxy
                    .send_event(super::Message::Paint((job, result)))
                    .is_err()
                {
                    return;
                }
            }
        }
    });
    tx
}
