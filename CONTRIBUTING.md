# Contributing

Bug reports and pull requests are welcome. For a new feature, please open an issue first.

Before you send a pull request:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Add a test for what you change, and a line in `CHANGELOG.md`.
