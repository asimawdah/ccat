# ccat

**ccat** is a colorful alternative to `cat`, written in Rust. It detects source languages and applies terminal syntax highlighting using Syntect.

## Features

- Syntax highlighting for a wide range of languages.
- Bundled themes, with selectable theme names.
- Read one or many files, or accept piped data from standard input.
- Optional line numbers and language override.
- Raw output and no-color modes for scripts and redirected output.

## Installation

Install the [Rust toolchain](https://www.rust-lang.org/tools/install), then:

```bash
git clone https://github.com/asimawdah/ccat.git
cd ccat
cargo install --path .
```

Or build a local release binary:

```bash
cargo build --release
./target/release/ccat --help
```

## Usage

```bash
ccat src/main.rs
ccat -n src/main.rs
ccat --theme base16-ocean.dark Cargo.toml
ccat --language JSON config.json
git diff | ccat
cat README.md | ccat
ccat --raw file.txt
ccat --no-color file.rs
ccat file1.rs file2.py
```

When no file is supplied, `ccat` reads standard input. Use `-` to explicitly read stdin among multiple files.

## Options

| Option | Description |
|---|---|
| `-n, --line-numbers` | Show line numbers |
| `--theme NAME` | Select a bundled Syntect theme |
| `--language NAME` | Force a language (e.g. Rust, JSON, Python) |
| `--no-color` | Disable ANSI colors |
| `--raw` | Print input without syntax highlighting |
| `-h, --help` | Show help |
| `-V, --version` | Show version |

## Development

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## License

MIT. See [LICENSE](LICENSE).
