# rlpenc-cli

A small Rust RLP encoder for learning how Ethereum's Recursive Length Prefix format works. It reads comma-separated hex byte strings, supports nested lists with brackets, and prints the encoded bytes as lowercase hex.

## Quick start

Clone the repository and run the example from the project brief:

```sh
git clone https://github.com/lnyhc7/rlpenc-cli
cd rlpenc-cli
cargo run -- 0x01,0x02,0x03
```

The output is one line of hex:

```text
c3010203
```

The first byte, `c3`, says the payload is a list with three bytes. The rest are the bytes `01`, `02`, and `03`.

## What the input means

Each item is either a byte string written as `0x...` or a list written with `[` and `]`.

- `0x01` is one byte.
- `0x0102` is two bytes.
- `[0x01,0x02]` is a list containing two byte strings.
- `[0x01,0x02],0x03` is a top-level list containing that inner list and one byte string.

Top-level input is always encoded as a list. That is why `0x01,0x02,0x03` becomes a list instead of three separate encodings.

## More examples

| Input | Output | Note |
| --- | --- | --- |
| `0x7f` | `c17f` | one low byte in a list |
| `0x80` | `c28180` | one high byte needs a prefix |
| `0x01,0x02,0x03` | `c3010203` | the main example |
| `[0x01,0x02],0x03` | `c4c2010203` | nested list |
| `[]` | `c1c0` | a list containing an empty list |

A single byte below `0x80` encodes as itself. Longer byte strings get a prefix based on their length. Lists get a different prefix family, which is why list encodings usually start with `c0` through `f7`.

## Input rules

- Hex literals must start with `0x` or `0X`.
- Hex digits must come in pairs, so `0x1` is rejected and `0x01` is accepted.
- Commas separate items. Spaces and tabs are ignored.
- A list must close with `]`.
- The command accepts exactly one input string.

Errors are printed to stderr and exit with status `1`. Bad command-line shape exits with status `2`.

## Project layout

```text
Cargo.toml      package metadata and empty dependency list
src/lib.rs      encoder, parser, hex helper, inline unit tests
src/main.rs     command-line wrapper
README.md       this guide
```

The encoder uses only the Rust standard library. There are no crates to download and no build script.

## Development and tests

Run the inline unit tests:

```sh
cargo test
```

Check formatting and lints:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

This project is intentionally small. If you are learning RLP, start with `encode_bytes` and `encode_length` in `src/lib.rs`, then follow how `encode_list` builds the payload before adding the list prefix.

## Limitations

The parser is a teaching tool, not a full Ethereum client. It does not decode RLP, validate canonical integer forms, or handle streaming input. The license is MIT; see `LICENSE`.
