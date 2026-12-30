"""Parse QASM2 text and print syntax trees."""

import pathlib

from rich.console import Console

from . import ast as ast
from .print import Printer as Printer
from .visitor import Visitor as Visitor


def __getattr__(name: str):
    """Expose the parser and builder without requiring Lark at import time."""
    if name == "Build":
        from .build import Build

        return Build
    if name == "lark_parser":
        from .parser import qasm2_parser

        return qasm2_parser
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


def loads(txt: str):
    """Parse QASM2 text into a syntax tree using the optional QASM2 extra."""
    # PyQrack uses the QASM2 types without needing the optional Lark parser.
    from .build import Build
    from .parser import qasm2_parser as lark_parser

    raw = lark_parser.parse(txt)
    return Build().build_mainprogram(raw)


def loadfile(file: str | pathlib.Path):
    """Parse a QASM2 file into a syntax tree."""
    with open(file) as f:
        return loads(f.read())


def pprint(node: ast.Node, *, console: Console | None = None, no_color: bool = False):
    """Print a QASM2 syntax tree to the console."""
    if console:
        printer = Printer(console)
    else:
        printer = Printer()
    printer.console.no_color = no_color
    printer.visit(node)


def spprint(node: ast.Node, *, console: Console | None = None, no_color: bool = False):
    """Return a formatted QASM2 syntax tree as a string."""
    if console:
        printer = Printer(console)
    else:
        printer = Printer()

    printer.console.no_color = no_color
    with printer.string_io() as stream:
        printer.visit(node)
        return stream.getvalue()
