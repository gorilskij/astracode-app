//! Text to a code and back, on the command line.
//!
//! ```sh
//! astracode-text make "Grüß Gott!" > code.svg    # the code, as SVG
//! astracode-text make "Grüß Gott!" code.png      # or as a PNG
//! astracode-text read photo.jpg                  # the text of each code in a picture
//! ```

use std::process::ExitCode;

use astracode::scan::{scan_rgb8, Options};
use astracode_text::Style;

const USAGE: &str = "usage: astracode-text make TEXT [OUT.svg|OUT.png]\n       astracode-text read IMAGE...";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["make", text] => make(text, None),
        ["make", text, out] => make(text, Some(out)),
        ["read", ref images @ ..] if !images.is_empty() => read(images),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn make(text: &str, out: Option<&str>) -> Result<(), String> {
    let style = Style::default();
    let svg = astracode_text::svg(text, 1, &style).map_err(|e| e.to_string())?;
    match out {
        None => print!("{svg}"),
        Some(path) if path.ends_with(".png") => {
            let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).map_err(|e| e.to_string())?;
            let mut pixmap = resvg::tiny_skia::Pixmap::new(style.size, style.size).ok_or("an empty image")?;
            resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
            pixmap.save_png(path).map_err(|e| format!("{path}: {e}"))?;
        }
        Some(path) => std::fs::write(path, svg).map_err(|e| format!("{path}: {e}"))?,
    }
    Ok(())
}

fn read(images: &[&str]) -> Result<(), String> {
    let mut found = false;
    for path in images {
        let image = image::open(path).map_err(|e| format!("{path}: {e}"))?.into_rgb8();
        let codes = scan_rgb8(image.width() as usize, image.height() as usize, image.as_raw(), &Options::default());
        for code in &codes {
            found = true;
            match astracode_text::read(code) {
                Ok(text) => println!("{text}"),
                Err(e) => eprintln!("{path}: a code, but {e}"),
            }
        }
        if codes.is_empty() {
            eprintln!("{path}: no code found");
        }
    }
    if found { Ok(()) } else { Err("no code found".into()) }
}
