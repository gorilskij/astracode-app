# Astracode text

Text in, code out, and back. Everything you need to put a message in an
[Astracode](https://github.com/gorilskij/astracode) and read it again.

## What it does

- Squeezes the text with [Astraencode](https://github.com/gorilskij/astraencode): about
  3.3 bits a character, so `Hello!` fits in one ring and `See you at 8 tonight.` in two.
- Draws the code with Astracode, as SVG or PNG.
- Reads it back from a scan.
- Versioned: every payload starts with 2 bits that say how it was made, so the encoder
  can improve without breaking codes already printed.
- Tidies the text first (Unicode NFC), so an `é` typed as `e` plus an accent costs what
  `é` costs.

## Try it

```sh
cargo run --release -- make "Grüß Gott!" code.png   # or code.svg, or nothing for stdout
cargo run --release -- read code.png               # Grüß Gott!
```

From Rust:

```rust
let svg = astracode_text::svg("Grüß Gott!", 1, &astracode_text::Style::default())?;
let text = astracode_text::read(&scanned_code)?;    // "Grüß Gott!"
```

`payload` and `text` go from text to a code's bits and back, if you draw or scan the code
yourself.

## Versions

A code's payload starts with a 2-bit version, which says how the rest was made:

| version | the rest |
|---|---|
| `01` | an Astraencode v0.1.0 stream, without Astraencode's own 2 version bits |
| `10` | next |
| `11` | a longer version number follows |
| `00` | reserved |

Each version stands for one release of Astraencode and never changes: a new Astraencode
gets a new version here, and codes already printed still read. A reader rejects a version
it does not know.

## On your phone

The Android app, [astracode-android](https://github.com/gorilskij/astracode-android), reads
text codes with this crate.
