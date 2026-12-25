# ccat

`ccat` is a colorful alternative to `cat`. It highlights source code and renders Markdown in the terminal using [Rich](https://rich.readthedocs.io/).

## Install

```bash
python -m pip install .
```

Or install it in editable mode while developing:

```bash
python -m pip install -e .
```

## Usage

```bash
ccat README.md                 # Render Markdown
ccat src/main.py               # Highlight source code
ccat -n src/main.py            # Include source line numbers
ccat --theme friendly app.js   # Choose a Pygments theme
git diff | ccat                # Read from standard input
cat README.md | ccat --markdown # Render Markdown from standard input
ccat --raw README.md           # Print the original text without formatting
```

Use `--no-color` when output should stay formatted but contain no terminal colors. Pass `-` as a filename to read standard input in a list of files.

## Development

Run from the source tree without installing the command:

```bash
PYTHONPATH=src python -m ccat README.md
```

Requires Python 3.9 or newer.

## License

MIT
