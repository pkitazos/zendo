## lint

> Run clippy for Linux and macOS

```bash
set -e
cargo clippy --target x86_64-unknown-linux-gnu --all-targets -- -D warnings
cargo clippy --target aarch64-apple-darwin --all-targets -- -D warnings
```

## ci

> Run the same checks as GitHub Actions

```bash
set -e
cargo fmt --check
cargo clippy --target x86_64-unknown-linux-gnu --all-targets --locked -- -D warnings
cargo clippy --target aarch64-apple-darwin --all-targets --locked -- -D warnings
cargo test --locked
```
