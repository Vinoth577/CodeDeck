"""Python frontend for the codedeck-skillrack JSON CLI.

The package only invokes the Rust binary, adds fuzzy/InquirerPy prompts and
formats the JSON results; it never talks to SkillRack itself.
"""

from .backend import BackendError, binary_path, run
from .formatting import render

__all__ = ["BackendError", "binary_path", "render", "run"]
