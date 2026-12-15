use crate::{assemble, load, Job, Result, MAX};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

fn entry(out: &mut ZipWriter<Cursor<Vec<u8>>>, name: &str, bytes: &[u8]) -> Result<()> {
    out.start_file(
        name,
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
    )?;
    out.write_all(bytes)?;
    Ok(())
}

pub fn split(input: &[u8]) -> Result<Vec<u8>> {
    let d = load(input)?;
    let count = d.page_iter().count();
    if count > 100 || input.len().saturating_mul(count) > 1024 * 1024 * 1024 {
        return Err("برای تفکیک، ابتدا با مدیریت صفحات یک بازهٔ کوچک‌تر بسازید".into());
    }
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    let mut size = 0;
    for n in 1..=count {
        let params = Job {
            order: n.to_string(),
            ..Default::default()
        };
        let mut part = assemble(&params, std::iter::once(Ok(d.clone())))?;
        let mut bytes = vec![];
        part.save_to(&mut bytes)?;
        size += bytes.len();
        if size > MAX {
            return Err("حجم صفحات تفکیک‌شده بیش از ۲۵۶ مگابایت است".into());
        }
        entry(&mut out, &format!("page-{n:03}.pdf"), &bytes)?;
    }
    Ok(out.finish()?.into_inner())
}

// Text-only Word export. A form feed marks a PDF page boundary.
pub fn docx(bytes: &[u8]) -> Result<Vec<u8>> {
    let text = std::str::from_utf8(bytes)?;
    if text.len() > 16 * 1024 * 1024 || text.lines().count() > 250000 {
        return Err("متن برای خروجی Word بسیار بزرگ است".into());
    }
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    entry(&mut out,"[Content_Types].xml",br#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#)?;
    entry(&mut out,"_rels/.rels",br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#)?;
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    for (i, page) in text.split('\x0c').enumerate() {
        if i > 0 {
            xml.push_str(r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#);
        }
        for line in page.lines() {
            let rtl = line
                .chars()
                .find(|c| c.is_alphabetic())
                .is_some_and(|c| matches!(c,'\u{590}'..='\u{8ff}'|'\u{fb1d}'..='\u{fefc}'));
            xml.push_str("<w:p>");
            if rtl {
                xml.push_str(r#"<w:pPr><w:bidi/><w:jc w:val="right"/></w:pPr>"#)
            }
            xml.push_str("<w:r>");
            if rtl {
                xml.push_str("<w:rPr><w:rtl/></w:rPr>")
            }
            xml.push_str(r#"<w:t xml:space="preserve">"#);
            for c in line.chars() {
                match c {
                    '&' => xml.push_str("&amp;"),
                    '<' => xml.push_str("&lt;"),
                    '>' => xml.push_str("&gt;"),
                    '\t' => xml.push(' '),
                    '\u{fffe}' | '\u{ffff}' => {}
                    c if !c.is_control() => xml.push(c),
                    _ => {}
                }
            }
            xml.push_str("</w:t></w:r></w:p>");
        }
    }
    xml.push_str("<w:sectPr/></w:body></w:document>");
    entry(&mut out, "word/document.xml", xml.as_bytes())?;
    Ok(out.finish()?.into_inner())
}

pub fn png_archive(indices: &[u32], inputs: &[&[u8]]) -> Result<Vec<u8>> {
    if indices.len() != inputs.len() || indices.len() > 100 {
        return Err("تعداد ورودی نامعتبر است".into());
    }
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (pos, (n, data)) in indices.iter().zip(inputs).enumerate() {
        if *n == 0 || !data.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("تصویر نامعتبر است".into());
        }
        entry(&mut out, &format!("{:03}-page-{n:03}.png", pos + 1), data)?;
    }
    Ok(out.finish()?.into_inner())
}
