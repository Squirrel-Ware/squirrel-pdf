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

fn is_rtl(c: char) -> bool {
    matches!(
        c,
        '\u{0600}'..='\u{06ff}'
            | '\u{0750}'..='\u{077f}'
            | '\u{0870}'..='\u{089f}'
            | '\u{08a0}'..='\u{08ff}'
    ) && c.is_alphabetic()
}

fn visual_order(query: &str) -> String {
    let words: Vec<&str> = query.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = words.len();

    while i > 0 {
        i -= 1;
        let word = words[i];

        if word.chars().any(is_rtl) {
            let mut runs: Vec<(bool, String)> = Vec::new();

            for c in word.chars() {
                let rtl = is_rtl(c);
                if let Some((kind, run)) = runs.last_mut() {
                    if *kind == rtl {
                        run.push(c);
                        continue;
                    }
                }
                runs.push((rtl, c.to_string()));
            }

            let mut reversed = String::new();

            for (rtl, run) in runs.into_iter().rev() {
                if rtl {
                    reversed.extend(run.chars().rev());
                } else {
                    reversed.push_str(&run);
                }
            }

            result.push(reversed);
        } else {
            let end = i + 1;
            while i > 0 && !words[i - 1].chars().any(is_rtl) {
                i -= 1;
            }
            result.extend(words[i..end].iter().map(|w| (*w).to_owned()));
        }
    }

    result.join(" ")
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
    // PDF text may use logical or visual RTL order,
    // with either shaped glyphs or ordinary Unicode.
    let visual = query.chars().any(is_rtl).then(|| visual_order(&query));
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
        let line = fold(&line);
        matches.has_text |= !line.is_empty();
        if line.contains(&query) || visual.as_ref().is_some_and(|q| line.contains(q)) {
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
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/persian-search.pdf");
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
