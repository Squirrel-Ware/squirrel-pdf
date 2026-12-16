use squirrel_pdf::search::find;
use std::path::Path;

#[test]
fn search_visual_persian_guide() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/persian-visual-search.pdf");

    for query in [
        "\u{648}\u{6cc}\u{631}\u{627}\u{6cc}\u{634}",
        "\u{645}\u{6cc}\u{627}\u{646}\u{628}\u{631}",
        "\u{645}\u{637}\u{627}\u{644}\u{639}\u{647}",
        "\u{627}\u{646}\u{62a}\u{62e}\u{627}\u{628} \u{646}\u{633}\u{62e}\u{647}",
    ] {
        let result = find(&path, query, || false).unwrap();
        assert!(result.has_text);
        assert!(result.pages.contains(&1), "Missing Persian query: {query}");
    }

    assert_eq!(
        find(&path, "Squirrel", || false).unwrap().pages,
        (1..=8).collect::<Vec<u32>>()
    );

    assert_eq!(find(&path, "Ctrl", || false).unwrap().pages, vec![3, 4, 6]);

    assert!(find(&path, "nonexistent-test-phrase", || false)
        .unwrap()
        .pages
        .is_empty());

    assert!(find(&path, "PDF", || true).is_err());
}

#[test]
fn search_legacy_persian_guide() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/persian-search.pdf");

    assert_eq!(
        find(&path, "\u{635}\u{641}\u{62d}\u{647}", || false)
            .unwrap()
            .pages,
        vec![1, 2]
    );
}
