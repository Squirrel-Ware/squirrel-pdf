use squirrel_pdf::search::find;
use std::path::Path;

#[test]
fn diagnose_search() {
    for file in ["Guide-FA.pdf", "tests/fixtures/persian-search.pdf"] {
        println!("\n===== {} =====", file);

        let doc = lopdf::Document::load(file).unwrap();

        for page in [1, 4] {
            if !doc.get_pages().contains_key(&page) {
                continue;
            }

            println!("PAGE {} RAW TEXT:", page);

            for chunk in doc.extract_text_chunks(&[page]) {
                match chunk {
                    Ok(text) => {
                        let sample: String = text.chars().take(2500).collect();
                        println!("{:?}", sample);
                    }
                    Err(e) => println!("EXTRACT ERROR: {}", e),
                }
            }
        }

        for query in [
            "\u{635}\u{641}\u{62d}\u{647}",
            "\u{648}\u{6cc}\u{631}\u{627}\u{6cc}\u{634}",
            "\u{645}\u{6cc}\u{627}\u{646}\u{628}\u{631}",
            "Squirrel",
            "PDF",
            "Ctrl",
            "0.9.0",
        ] {
            match find(Path::new(file), query, || false) {
                Ok(m) => println!(
                    "{:?}: pages={:?}, has_text={}, partial={}",
                    query, m.pages, m.has_text, m.partial
                ),
                Err(e) => println!("{:?}: ERROR: {}", query, e),
            }
        }
    }

    panic!("DIAGNOSTIC COMPLETE - intentional failure");
}
