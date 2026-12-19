# Python frontend

Companion UI for the Rust `codedeck-skillrack` CLI. It only invokes the
binary (found via `CODDECK_SKILLRACK_BIN` or `PATH`), adds InquirerPy prompts
with fuzzy problem search, and formats the JSON output. It never talks to
SkillRack directly and never stores credentials.

```sh
pip install -e frontend          # installs InquirerPy + the `codedeck` command
cargo build -p codedeck-site     # builds target/debug/codedeck-skillrack
export CODDECK_SKILLRACK_BIN=$PWD/target/debug/codedeck-skillrack

codedeck                        # interactive menu
codedeck problems levels        # any CLI arguments are forwarded, JSON rendered
```

Without InquirerPy (or outside a TTY) prompts fall back to plain numbered
input; forwarded commands still work non-interactively.

Tests (offline, fake binary):

```sh
PYTHONPATH=frontend python3 -m unittest discover -s frontend/tests -p 'test_*.py'
```
