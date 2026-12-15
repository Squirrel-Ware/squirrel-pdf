//! Page-level local search. No text index or query is saved on disk.
use crate::Result;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

fn fold(s: &str) -> String {
    let mut out = String::new();
    let mut space = false;
    for c in s.nfkc().flat_map(char::to_lowercase) {
        let c = match c {
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            'ۀ' | 'ە' => 'ه',
            '۰'..='۹' | '٠'..='٩' => (b'0' + (c as u32 % 16) as u8) as char,
            '\u{640}' | '\u{64b}'..='\u{65f}' | '\u{200c}'..='\u{200f}' => continue,
            c if c.is_whitespace() => {
                space = !out.is_empty();
                continue;
            }
            _ => c,
        };
        if space {
            out.push(' ');
            space = false;
        }
        out.push(c);
    }
    out
}

#[derive(Default, Debug)]
pub struct Matches {
    pub pages: Vec<u32>,
    pub partial: bool,
    pub has_text: bool,
}

pub fn find(path: &Path, text: &str, cancelled: impl Fn() -> bool) -> Result<Matches> {
    let query = fold(text);
    if query.is_empty() || path.metadata()?.len() > 96 * 1024 * 1024 {
        return Err("Use editor".into());
    }
    // Some PDF producers store shaped Arabic glyphs in visual order.
    // Test a second ordering only on pages with presentation forms.
    let visual = query
        .chars()
        .any(|c| matches!(c, '\u{600}'..='\u{6ff}'))
        .then(|| {
            let mut words = Vec::new();
            for word in query.split_whitespace().rev() {
                if word.chars().any(|c| matches!(c, '\u{600}'..='\u{6ff}')) {
                    words.push(word.chars().rev().collect::<String>())
                } else {
                    words.push(word.to_owned())
                }
            }
            words.join(" ")
        });
    let doc = lopdf::Document::load(path)?;
    if doc.is_encrypted() || doc.encryption_state.is_some() {
        return Err("Encrypted".into());
    }
    let count = doc.page_iter().take(2001).count();
    if !(1..=2000).contains(&count) {
        return Err("Use editor".into());
    }
    let mut matches = Matches::default();
    for p in 1..=count as u32 {
        if cancelled() {
            return Err("Cancelled".into());
        }
        let mut line = String::new();
        for chunk in doc.extract_text_chunks(&[p]) {
            if let Ok(chunk) = chunk {
                line.push_str(&chunk)
            } else {
                matches.partial = true
            }
        }
        let shaped = visual.is_some()
            && line
                .chars()
                .any(|c| matches!(c,'\u{fb50}'..='\u{fdff}'|'\u{fe70}'..='\u{fefc}'));
        let line = fold(&line);
        matches.has_text |= !line.is_empty();
        if line.contains(&query) || (shaped && visual.as_ref().is_some_and(|q| line.contains(q))) {
            matches.pages.push(p);
        }
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{dictionary, Document, Stream};
    #[test]
    fn normalization() {
        assert_eq!(fold("  كِتاب\nيک   ۱٢3 TEST "), "کتاب یک 123 test");
        assert_eq!(fold("می‌روم"), fold("میروم"));
    }
    #[test]
    fn search_persian_guide() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Guide-FA.pdf");
        assert!(find(&path, "صفحه", || false).unwrap().pages.contains(&1));
    }
    #[test]
    fn finds_pages() {
        let mut d = Document::with_version("1.7");
        let root = d.new_object_id();
        let font =
            d.add_object(dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica"});
        let mut kids = vec![];
        for word in ["One", "Two", "one"] {
            let contents = d.add_object(Stream::new(
                dictionary! {},
                format!("BT /F1 14 Tf 50 50 Td ({word}) Tj ET").into_bytes(),
            ));
            let id=d.add_object(dictionary!{"Type"=>"Page","Parent"=>root,"Contents"=>contents,"Resources"=>dictionary!{"Font"=>dictionary!{"F1"=>font}}});
            kids.push(id.into());
        }
        d.objects.insert(
            root,
            dictionary! {"Type"=>"Pages","Count"=>3,"Kids"=>kids}.into(),
        );
        let cat = d.add_object(dictionary! {"Type"=>"Catalog","Pages"=>root});
        d.trailer.set("Root", cat);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sample.pdf");
        d.save(&file).unwrap();
        assert_eq!(find(&file, "ONE", || false).unwrap().pages, [1, 3]);
        assert!(find(&file, "one", || true).is_err());
    }
}

#[cfg(test)]
#[test]
fn diagnose_persian_extraction() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Guide-FA.pdf");
    let doc = lopdf::Document::load(&path).unwrap();

    let mut raw = String::new();

    for chunk in doc.extract_text_chunks(&[1]) {
        match chunk {
            Ok(text) => raw.push_str(&text),
            Err(err) => eprintln!("EXTRACTION ERROR: {err:?}"),
        }
    }

    let normalized = fold(&raw);
    let query = fold("\u{635}\u{641}\u{62d}\u{647}");
    let reversed: String = query.chars().rev().collect();

    eprintln!("RAW: {:?}", raw.chars().take(4000).collect::<String>());
    eprintln!(
        "NORMALIZED: {:?}",
        normalized.chars().take(4000).collect::<String>()
    );
    eprintln!("DIRECT MATCH: {}", normalized.contains(&query));
    eprintln!("REVERSE MATCH: {}", normalized.contains(&reversed));
    eprintln!(
        "PRESENTATION FORMS: {}",
        raw.chars()
            .any(|c| matches!(c, '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}'))
    );

    assert!(
        normalized.contains(&query),
        "Diagnostic direct match failed"
    );
}
