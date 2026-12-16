//! Native document operations. The renderer never supplies a filesystem path.
mod export;
mod pages;
pub mod reading;
use lopdf::{
    dictionary,
    encryption::crypt_filters::{Aes256CryptFilter, CryptFilter},
    Document, EncryptionState, EncryptionVersion, Object, ObjectId, Permissions, Stream,
};
use rand::RngExt;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashSet},
    io::Write,
    path::Path,
    sync::Arc,
};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MAX: usize = 256 * 1024 * 1024;
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Job {
    op: String,
    sizes: Vec<usize>,
    order: String,
    rotation: i64,
    turns: Vec<i64>,
    points: Vec<(f32, f32)>,
    indices: Vec<u32>,
    margin: u32,
    password: String,
    dimensions: Vec<(u32, u32)>,
    title: String,
    author: String,
    subject: String,
}
fn pages(s: &str, n: usize) -> Result<Vec<usize>> {
    if n == 0 {
        return Err("سند بدون صفحه است".into());
    }
    if s.trim().is_empty() {
        return Ok((1..=n).collect());
    }
    let mut seen = HashSet::new();
    let mut out = vec![];
    for item in s.split(',') {
        let (a, b) = item.split_once('-').unwrap_or((item, item));
        let parse = |x: &str| {
            x.trim()
                .parse::<usize>()
                .ok()
                .filter(|v| (1..=n).contains(v))
                .ok_or("شمارهٔ صفحه نامعتبر است")
        };
        let (a, b) = (parse(a)?, parse(b)?);
        for i in 0..=a.abs_diff(b) {
            let p = if a > b { a - i } else { a + i };
            if !seen.insert(p) {
                return Err("شمارهٔ صفحه تکراری است".into());
            }
            out.push(p);
        }
    }
    Ok(out)
}

fn load(data: &[u8]) -> Result<Document> {
    let d = Document::load_mem(data)?;
    if d.is_encrypted() || d.encryption_state.is_some() {
        return Err("این عملیات روی سند رمزدار پشتیبانی نمی‌شود".into());
    }
    if d.page_iter().next().is_none() {
        return Err("صفحه‌ای پیدا نشد".into());
    }
    Ok(d)
}
// Resolve page attributes before detaching a page from its old page tree.
fn inherited(d: &Document, mut id: ObjectId, key: &[u8]) -> Result<Option<Object>> {
    for _ in 0..128 {
        let dict = d.get_dictionary(id)?;
        if let Ok(o) = dict.get(key) {
            return Ok(Some(o.clone()));
        }
        match dict.get(b"Parent") {
            Ok(p) => id = p.as_reference()?,
            Err(_) => return Ok(None),
        }
    }
    Err("ساختار صفحات نامعتبر است".into())
}
fn make_catalog(doc: &mut Document, root: ObjectId, ids: Vec<ObjectId>) {
    let kids = ids.into_iter().map(Object::Reference).collect::<Vec<_>>();
    doc.objects.insert(
        root,
        dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}.into(),
    );
    let cat = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>root});
    doc.trailer.set("Root", cat);
}
fn assemble(job: &Job, inputs: impl IntoIterator<Item = Result<Document>>) -> Result<Document> {
    if ![0, 90, 180, 270].contains(&job.rotation) {
        return Err("زاویه نامعتبر است".into());
    }
    let mut dest = Document::with_version("1.7");
    let root = dest.new_object_id();
    let mut all = vec![];
    for input in inputs {
        let mut d = input?;
        d.renumber_objects_with(dest.max_id + 1);
        let ids = d.page_iter().collect::<Vec<_>>();
        let selection = pages(&job.order, ids.len())?;
        if !job.turns.is_empty()
            && (job.turns.len() != ids.len()
                || job.turns.iter().any(|r| ![0, 90, 180, 270].contains(r)))
        {
            return Err("زاویه نامعتبر است".into());
        }
        for i in selection {
            let id = ids[i - 1];
            for attr in ["MediaBox", "CropBox", "Rotate", "Resources"] {
                if let Some(value) = inherited(&d, id, attr.as_bytes())? {
                    d.get_dictionary_mut(id)?.set(attr, value);
                }
            }
            let old = d
                .get_dictionary(id)?
                .get(b"Rotate")
                .and_then(|v| d.dereference(v))
                .and_then(|(_, v)| v.as_i64())
                .unwrap_or_default();
            let pg = d.get_dictionary_mut(id)?;
            pg.set("Parent", root);
            pg.set(
                "Rotate",
                (old.rem_euclid(360)
                    + job.rotation
                    + job.turns.get(i - 1).copied().unwrap_or_default())
                    % 360,
            );
            all.push(id);
        }
        dest.max_id = d.max_id;
        dest.objects.append(&mut d.objects);
    }
    make_catalog(&mut dest, root, all);
    dest.prune_objects();
    Ok(dest)
}
fn images(job: &Job, inputs: &[&[u8]]) -> Result<Document> {
    if inputs.len() != job.dimensions.len()
        || (!job.points.is_empty() && job.points.len() != inputs.len())
    {
        return Err("اندازهٔ تصویر مشخص نیست".into());
    }
    let mut d = Document::with_version("1.7");
    let root = d.new_object_id();
    let mut ids = Vec::new();
    for (data, &(w, h)) in inputs.iter().zip(&job.dimensions) {
        if !data.starts_with(&[255, 216, 255]) || w == 0 || h == 0 || w > 10000 || h > 10000 {
            return Err("تصویر نامعتبر است".into());
        }
        let img=d.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Image","Width"=>w,"Height"=>h,"ColorSpace"=>"DeviceRGB","BitsPerComponent"=>8,"Filter"=>"DCTDecode"},data.to_vec()));
        let scale = 842.0 / (w.max(h) as f32);
        let (x, y) = job
            .points
            .get(ids.len())
            .copied()
            .unwrap_or((w as f32 * scale, h as f32 * scale));
        if ![x, y].into_iter().all(|v| (0.01..=14400.).contains(&v)) {
            return Err("اندازهٔ تصویر مشخص نیست".into());
        }
        let content = d.add_object(Stream::new(
            dictionary! {},
            format!("q {x:.4} 0 0 {y:.4} 0 0 cm /Photo Do Q").into_bytes(),
        ));
        ids.push(d.add_object(dictionary!{"Type"=>"Page","Parent"=>root,"MediaBox"=>vec![0.into(),0.into(),x.into(),y.into()],"Resources"=>dictionary!{"XObject"=>dictionary!{"Photo"=>img}},"Contents"=>content}));
    }
    make_catalog(&mut d, root, ids);
    Ok(d)
}
fn protect(d: &mut Document, pass: &str) -> Result<()> {
    if !(8..=127).contains(&pass.len()) || pass.trim().chars().count() < 8 {
        return Err("رمز باید دست‌کم ۸ نویسه و حداکثر ۱۲۷ بایت باشد".into());
    }
    let filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let mut key = [0u8; 32];
    rand::rng().fill(&mut key);
    let state = EncryptionState::try_from(EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(b"StdCF".to_vec(), filter)]),
        file_encryption_key: &key,
        stream_filter: b"StdCF".to_vec(),
        string_filter: b"StdCF".to_vec(),
        owner_password: pass,
        user_password: pass,
        permissions: Permissions::all(),
    })?;
    d.version = "2.0".to_string();
    d.encrypt(&state)?;
    Ok(())
}
pub fn process(bytes: &[u8]) -> Result<Vec<u8>> {
    let prefix = bytes.get(..4).ok_or("Missing header")?;
    let len = u32::from_le_bytes(prefix.try_into()?) as usize;
    if len > 1024 * 1024 || bytes.len() > MAX + len + 4 {
        return Err("حداکثر حجم ورودی ۲۵۶ مگابایت است".into());
    }
    let job: Job = serde_json::from_slice(bytes.get(4..4 + len).ok_or("Short header")?)?;
    let mut rest = &bytes[4 + len..];
    if job.sizes.is_empty() || job.sizes.len() > 500 {
        return Err("تعداد ورودی نامعتبر است".into());
    }
    let mut inputs = Vec::new();
    for &size in &job.sizes {
        if size == 0 || size > rest.len() {
            return Err("داده ناقص است".into());
        }
        inputs.push(&rest[..size]);
        rest = &rest[size..];
    }
    if !rest.is_empty() {
        return Err("Unexpected data".into());
    }
    let mut d = match job.op.as_str() {
        "crop" | "watermark" | "numbers" => {
            let mut d = load(inputs[0])?;
            pages::transform(&mut d, &job, &inputs)?;
            d
        }
        "ocr" if inputs.len() == job.points.len() && inputs.len() <= 100 => {
            let mut d = assemble(&Job::default(), inputs.iter().map(|x| load(x)))?;
            pages::fit_ocr(&mut d, &job.points)?;
            d
        }
        "images" => images(&job, &inputs)?,
        "pngzip" => return export::png_archive(&job.indices, &inputs),
        "assemble" => assemble(&job, inputs.iter().map(|x| load(x)))?,
        "docx" if inputs.len() == 1 => return export::docx(inputs[0]),
        "split" if inputs.len() == 1 => return export::split(inputs[0]),
        "protect" | "compress" | "metadata" if inputs.len() == 1 => {
            let mut d = load(inputs[0])?;
            if job.op == "metadata" {
                let info= d.add_object(dictionary!{"Title"=>lopdf::text_string(&job.title),"Author"=>lopdf::text_string(&job.author),"Subject"=>lopdf::text_string(&job.subject)});
                d.trailer.set("Info", info);
            }
            d.prune_objects();
            d.compress();
            if job.op == "protect" {
                protect(&mut d, &job.password)?;
            }
            d
        }
        _ => return Err("عملیات نامعتبر است".into()),
    };
    let mut output = vec![];
    d.save_to(&mut output)?;
    if job.op == "compress" && output.len() >= inputs[0].len() {
        return Err("فایل از قبل فشرده است و کوچک‌تر نشد".into());
    }
    Ok(output)
}
pub fn save_new(path: &Path, data: &[u8], ext: &str) -> Result<()> {
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
        || data.is_empty()
    {
        return Err("پسوند یا محتوای فایل نامعتبر است".into());
    }
    if path.exists() {
        return Err("برای حفظ نسخهٔ قبلی، نام تازه‌ای انتخاب کنید".into());
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("مسیر نامعتبر است")?)?;
    file.write_all(data)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        assert_eq!(pages("3-1, 5", 5).unwrap(), [3, 2, 1, 5]);
        assert_eq!(pages("", 2).unwrap(), [1, 2]);
        for s in ["0", "2,2", "1-3,3", "-1", "1,", "6", "2-999999999"] {
            assert!(pages(s, 5).is_err());
        }
    }
    #[test]
    fn new_only() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("نمونه.pdf");
        save_new(&p, b"abc", "pdf").unwrap();
        assert!(save_new(&p, b"def", "pdf").is_err());
        assert!(save_new(&dir.path().join("a.exe"), b"def", "pdf").is_err());
        assert_eq!(std::fs::read(p).unwrap(), b"abc");
    }
    #[test]
    fn bad_input() {
        for data in [&b""[..], b"bad", b"1234", b"\x04\0\0\0abcd"] {
            assert!(process(data).is_err());
        }
    }
}
pub mod locale;
pub mod search;
pub mod session;
