//! Text to an Astracode code and back.
//!
//! [Astraencode](https://github.com/gorilskij/astraencode) turns the text into bits,
//! [Astracode](https://github.com/gorilskij/astracode) turns the bits into a code; this
//! crate puts a version in front, so that a reader knows how the rest was made.
//!
//! ```no_run
//! let svg = astracode_text::svg("Grüß Gott!", 1, &Default::default()).unwrap();
//! ```
//!
//! # Payload
//!
//! A code's payload is a string of bits:
//!
//! * The first two are the **version**. `01` is this one; `10` will be the next; `11`
//!   means a longer version number follows (defined by a later version); `00` is reserved.
//! * In version `01`, the rest is a stream of Astraencode's version 01 (Astraencode
//!   v0.1.0) without its own two version bits: the version here stands for both.
//!
//! A reader rejects a version it does not know. Each version stands for one release of
//! each library and never changes; anything that would read differently is a new version.
//!
//! Text is put in Unicode normalisation form C first, so that a letter and a combining
//! mark become the one character the text models know. What a code gives back is that
//! normalised text.

use astracode::format::{code, svg as draw, FormatError, Payload};
use astracode::scan::Code;
use unicode_normalization::UnicodeNormalization;

pub use astracode::format::svg::{Centre, Style};

/// The version this crate writes: the first two bits of every payload.
pub const VERSION: [bool; 2] = [false, true];

/// The version bits Astraencode's streams start with, for each version here.
const ASTRAENCODE_VERSION: [bool; 2] = [false, true];

/// Why a payload does not read as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The payload is of a version this crate does not know (or too short to have one).
    Version,
    /// The payload is not valid text of its version.
    Invalid,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Version => "a payload of a version this reader does not know",
            Error::Invalid => "not a valid text payload",
        })
    }
}

impl std::error::Error for Error {}

/// The payload for a text.
pub fn payload(text: &str) -> Payload {
    let text: String = text.nfc().collect();
    let stream = astraencode::encode(&text);
    debug_assert_eq!(stream[..2], ASTRAENCODE_VERSION);
    Payload::from_bits(VERSION.iter().copied().chain(stream[2..].iter().copied()))
}

/// The text of a payload.
pub fn text(payload: &Payload) -> Result<String, Error> {
    let bits: Vec<bool> = payload.bits().collect();
    if bits.len() < 2 || bits[..2] != VERSION {
        return Err(Error::Version);
    }
    let stream: Vec<bool> = ASTRAENCODE_VERSION.iter().copied().chain(bits[2..].iter().copied()).collect();
    astraencode::decode(&stream).map_err(|_| Error::Invalid)
}

/// The text of a scanned code.
pub fn read(code: &Code) -> Result<String, Error> {
    text(&code.payload)
}

/// The star symbols of a code for a text, ring by ring, with error-correction level
/// `level` (0 to 3) in the rings beyond the first.
pub fn rings(text: &str, level: u8) -> Result<Vec<Vec<u8>>, FormatError> {
    code::encode(&payload(text), level)
}

/// A code for a text, drawn as SVG.
pub fn svg(text: &str, level: u8, style: &Style) -> Result<String, FormatError> {
    Ok(draw::svg(&rings(text, level)?, style))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for t in ["", "Hello!", "Grüß Gott, Herr Müller.", "Καλημέρα σας!", "שלום עולם", "https://europa.eu"] {
            let p = payload(t);
            assert_eq!(p.bits().take(2).collect::<Vec<_>>(), VERSION);
            assert_eq!(text(&p).as_deref(), Ok(t));
        }
    }

    #[test]
    fn normalises() {
        assert_eq!(payload("e\u{301}"), payload("é"));
        assert_eq!(text(&payload("e\u{301}")).unwrap(), "é");
    }

    #[test]
    fn other_versions() {
        let bits: Vec<bool> = payload("Hello!").bits().collect();
        for version in [[false, false], [true, false], [true, true]] {
            let other = Payload::from_bits(version.into_iter().chain(bits[2..].iter().copied()));
            assert_eq!(text(&other), Err(Error::Version));
        }
        assert_eq!(text(&Payload::from_bits([false])), Err(Error::Version));
    }
}
