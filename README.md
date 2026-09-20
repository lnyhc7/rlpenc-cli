# rlpenc-cli

A small Rust RLP encoder for learning how Ethereum's Recursive Length Prefix format works.

## Quick start

```sh
cargo run -- 0x01,0x02,0x03
```

Output:

```text
c3010203
```

Run tests with `cargo test`.
