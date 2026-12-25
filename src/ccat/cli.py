"""Command-line interface for ccat."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import Optional, Sequence, TextIO

from pygments.util import ClassNotFound
from rich.console import Console
from rich.markdown import Markdown
from rich.syntax import Syntax

from . import __version__


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="ccat",
        description="Print files with syntax highlighting and formatted Markdown.",
        epilog="Use '-' as a filename to read from standard input.",
    )
    parser.add_argument(
        "files",
        nargs="*",
        metavar="FILE",
        help="file(s) to display; reads stdin when omitted",
    )
    parser.add_argument(
        "-n",
        "--line-numbers",
        action="store_true",
        help="show line numbers for source files",
    )
    parser.add_argument(
        "--theme",
        default="monokai",
        metavar="NAME",
        help="Pygments theme for syntax highlighting (default: monokai)",
    )
    parser.add_argument(
        "--no-color",
        action="store_true",
        help="disable terminal colors",
    )
    parser.add_argument(
        "--raw",
        action="store_true",
        help="write file contents as-is without formatting",
    )
    parser.add_argument(
        "--markdown",
        action="store_true",
        help="render input as Markdown, including standard input",
    )
    parser.add_argument(
        "--version",
        action="version",
        version=f"%(prog)s {__version__}",
    )
    return parser


def _read_file(name: str, stdin: TextIO) -> str:
    if name == "-":
        return stdin.read()

    return Path(name).read_text(encoding="utf-8", errors="replace")


def _render(console: Console, name: str, content: str, args: argparse.Namespace) -> None:
    if args.raw:
        console.file.write(content)
        return

    is_markdown = name != "-" and Path(name).suffix.lower() in {
        ".md",
        ".markdown",
        ".mdown",
        ".mkd",
    }
    if args.markdown or is_markdown:
        console.print(Markdown(content))
        return

    lexer = Syntax.guess_lexer(name, code=content)
    syntax = Syntax(
        content,
        lexer,
        theme=args.theme,
        line_numbers=args.line_numbers,
        word_wrap=True,
    )
    console.print(syntax)


def main(argv: Optional[Sequence[str]] = None) -> int:
    parser = _parser()
    args = parser.parse_args(argv)

    names = list(args.files)
    if not names:
        if sys.stdin.isatty():
            parser.print_help()
            return 0
        names = ["-"]

    console = Console(no_color=args.no_color)
    failed = False

    for index, name in enumerate(names):
        if len(names) > 1 and index:
            console.print()

        try:
            content = _read_file(name, sys.stdin)
            if len(names) > 1:
                console.rule(name, style="dim")
            _render(console, name, content, args)
        except (ClassNotFound, OSError, UnicodeError) as error:
            failed = True
            console.print(
                f"ccat: {name}: {error}",
                style="bold red",
                stderr=True,
                markup=False,
            )
        except BrokenPipeError:
            return 0

    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())

