//! End to end: text to a drawn code, the drawing to pixels, the pixels scanned, back to text.

use astracode::scan::{scan_rgb8, Options};
use astracode_text::{read, svg, Style};

fn scan_text(text: &str, level: u8) -> String {
    let style = Style::default();
    let tree = resvg::usvg::Tree::from_str(&svg(text, level, &style).unwrap(), &resvg::usvg::Options::default()).unwrap();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(style.size, style.size).unwrap();
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let pixels: Vec<u8> = pixmap.data().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let codes = scan_rgb8(style.size as usize, style.size as usize, &pixels, &Options::default());
    assert_eq!(codes.len(), 1, "{text:?}: one code");
    read(&codes[0]).unwrap()
}

#[test]
fn text_to_code_to_text() {
    for text in [
        "Hi",
        "Grüß Gott, Herr Müller.",
        "Καλημέρα σας!",
        "Sign up at https://www.astra-europa.eu/join today.",
        "שלום עולם",
        "Ein längerer Satz, damit der Code mehrere Ringe braucht und die Fehlerkorrektur der äußeren Ringe mitspielt.",
    ] {
        assert_eq!(scan_text(text, 1), text);
    }
}
