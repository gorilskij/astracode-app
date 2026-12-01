# Astracode text

Text to an [Astracode](https://github.com/gorilskij/astracode) code and back. The text is
turned into bits by [Astraencode](https://github.com/gorilskij/astraencode), the bits into a
code by Astracode, and a version in front of the bits says how they were made.

```rust
let svg = astracode_text::svg("Grüß Gott!", 1, &astracode_text::Style::default())?;
let text = astracode_text::read(&scanned_code)?;    // "Grüß Gott!"
```

```sh
cargo run --release -- make "Grüß Gott!" code.png   # or code.svg, or nothing for stdout
cargo run --release -- read code.png               # Grüß Gott!
```

## Payload

A code's payload starts with a 2-bit version, which says how the rest was made:

| version | the rest |
|---|---|
| `01` | an Astraencode v0.1.0 stream, without Astraencode's own 2 version bits |
| `10` | next |
| `11` | a longer version number follows |
| `00` | reserved |

Each version stands for one release of Astraencode and never changes, so a new Astraencode
gets a new version here and older codes still read. A reader rejects a version it does not
know.

The text is put in Unicode form NFC first, so that a letter and a combining accent become
the one character the text models know.
