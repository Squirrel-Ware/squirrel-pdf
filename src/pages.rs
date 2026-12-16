use crate::{inherited, Job, Result};
use lopdf::{dictionary, Dictionary, Document, Object, Stream};

fn nested(d: &Document, parent: &Dictionary, name: &[u8]) -> Result<Dictionary> {
    Ok(match parent.get(name) {
        Ok(v) => d.dereference(v)?.1.as_dict()?.clone(),
        Err(_) => Dictionary::new(),
    })
}
fn add_resource(
    resources: &mut Dictionary,
    d: &Document,
    group: &str,
    key: &str,
    obj: Object,
) -> Result<String> {
    let mut sub = nested(d, resources, group.as_bytes())?;
    let mut alias = key.to_owned();
    while sub.has(alias.as_bytes()) {
        alias.push('X')
    }
    sub.set(alias.as_str(), obj);
    resources.set(group, sub);
    Ok(alias)
}
pub(super) fn transform(d: &mut Document, job: &Job, inputs: &[&[u8]]) -> Result<()> {
    let op = job.op.as_str();
    let stamp = if op == "watermark" {
        if inputs.len() != 2 || inputs[1].len() != 1200 * 200 {
            return Err("Invalid stamp".into());
        }
        let alpha=d.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Image","Width"=>1200,"Height"=>200,"BitsPerComponent"=>8,"ColorSpace"=>"DeviceGray"},inputs[1].to_vec()));
        Some(d.add_object(Stream::new(dictionary!{"Type"=>"XObject","Subtype"=>"Image","Width"=>1200,"Height"=>200,"BitsPerComponent"=>8,"ColorSpace"=>"DeviceGray","SMask"=>alpha},vec![64;1200*200])))
    } else {
        None
    };
    for (n, id) in d.get_pages() {
        let a = inherited(d, id, b"CropBox")?
            .or(inherited(d, id, b"MediaBox")?)
            .ok_or("Missing page bounds")?;
        let v = d.dereference(&a)?.1.as_array()?;
        if v.len() != 4 {
            return Err("Invalid page rectangle".into());
        }
        let mut b = [0f32; 4];
        for (p, item) in b.iter_mut().zip(v) {
            *p = d.dereference(item)?.1.as_float()?
        }
        let [x, y, right, top] = b;
        let (w, h) = (right - x, top - y);
        if !(w > 0. && h > 0. && w.is_finite() && h.is_finite()) {
            return Err("Invalid page size".into());
        }
        if op == "crop" {
            if !(1..=35).contains(&job.margin) {
                return Err("Invalid crop".into());
            }
            let m = job.margin as f32 / 100.;
            let edges: Vec<Object> = [x + w * m, y + h * m, right - w * m, top - h * m]
                .into_iter()
                .map(Object::from)
                .collect();
            d.get_dictionary_mut(id)?.set("CropBox", edges);
            continue;
        }
        let mut res = match inherited(d, id, b"Resources")? {
            Some(v) => d.dereference(&v)?.1.as_dict()?.clone(),
            None => Dictionary::new(),
        };
        let rotation = inherited(d, id, b"Rotate")?
            .and_then(|v| d.dereference(&v).ok()?.1.as_i64().ok())
            .unwrap_or(0)
            .rem_euclid(360);
        let (matrix, width, height) = match rotation {
            90 => (format!("0 1 -1 0 {right:.4} {y:.4}"), h, w),
            180 => (format!("-1 0 0 -1 {right:.4} {top:.4}"), w, h),
            270 => (format!("0 -1 1 0 {x:.4} {top:.4}"), h, w),
            _ => (format!("1 0 0 1 {x:.4} {y:.4}"), w, h),
        };
        let optext = if let Some(obj) = stamp {
            let alias = add_resource(&mut res, d, "XObject", "SquirrelStamp", obj.into())?;
            let span = width.min(height) * 0.72;
            let (u, v) = (span * 0.8660254, span * 0.5);
            format!(
                "{u:.4} {v:.4} {:.4} {:.4} {:.4} {:.4} cm /{alias} Do",
                -v / 6.,
                u / 6.,
                width / 2. - u / 2. + v / 12.,
                height / 2. - v / 2. - u / 12.
            )
        } else {
            let alias = add_resource(
                &mut res,
                d,
                "Font",
                "SquirrelNum",
                dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"}.into(),
            )?;
            let sz = (width.min(height) * 0.023).min(14.);
            format!(
                "0.2 g BT /{alias} {sz:.3} Tf {:.3} {:.3} Td ({n}) Tj ET",
                width / 2. - sz * 0.278 * n.to_string().len() as f32,
                sz
            )
        };
        let mut contents: Vec<Object> = d
            .get_page_contents(id)
            .into_iter()
            .map(Object::Reference)
            .collect();
        if contents.is_empty() && d.get_dictionary(id)?.has(b"Contents") {
            return Err("Unsupported page content".into());
        }
        contents.insert(
            0,
            d.add_object(Stream::new(dictionary! {}, b"q\n".to_vec()))
                .into(),
        );
        contents.push(
            d.add_object(Stream::new(
                dictionary! {},
                format!("\nQ q {matrix} cm {optext} Q\n").into_bytes(),
            ))
            .into(),
        );
        let pg = d.get_dictionary_mut(id)?;
        pg.set("Resources", res);
        pg.set("Contents", contents);
    }
    d.compress();
    Ok(())
}

// Tesseract works in integer DPI. Fit its image and invisible text together
// so fractional sizes and the raster cap do not change the PDF page dimensions.
pub(super) fn fit_ocr(d: &mut Document, points: &[(f32, f32)]) -> Result<()> {
    let ids = d.page_iter().collect::<Vec<_>>();
    if ids.len() != points.len() || ids.len() > 100 {
        return Err("Invalid OCR page count".into());
    }
    for (id, &(w, h)) in ids.into_iter().zip(points) {
        let bounds = d.get_dictionary(id)?.get(b"MediaBox")?.as_array()?;
        if bounds.len() != 4 || bounds[0].as_float()? != 0.0 || bounds[1].as_float()? != 0.0 {
            return Err("Invalid OCR bounds".into());
        }
        let (x, y) = (bounds[2].as_float()?, bounds[3].as_float()?);
        if ![w, h, x, y].iter().all(|n| (0.01..=14400.).contains(n)) {
            return Err("Invalid OCR size".into());
        }
        let mut streams: Vec<Object> = d
            .get_page_contents(id)
            .into_iter()
            .map(Object::Reference)
            .collect();
        if streams.is_empty() {
            return Err("Missing OCR page".into());
        }
        let start = format!("q {:.9} 0 0 {:.9} 0 0 cm\n", w / x, h / y);
        streams.insert(
            0,
            d.add_object(Stream::new(dictionary! {}, start.into_bytes()))
                .into(),
        );
        streams.push(
            d.add_object(Stream::new(dictionary! {}, b"\nQ\n".to_vec()))
                .into(),
        );
        let pg = d.get_dictionary_mut(id)?;
        pg.set("MediaBox", vec![0.into(), 0.into(), w.into(), h.into()]);
        pg.set("Contents", streams);
    }
    Ok(())
}
