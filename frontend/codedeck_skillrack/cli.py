"""Command-line entry point: forward to the CLI or browse interactively."""

from __future__ import annotations

import sys

from . import backend, formatting, ui
from .backend import BackendError

MAIN_MENU = [
    ("Problems", "problems"),
    ("Daily Challenge/Test", "daily"),
    ("Stats", "stats"),
    ("Leaderboards", "leaderboards"),
    ("Medals", "medals"),
    ("Profile", "profile"),
    ("Quit", "quit"),
]

DAILY_MENU = [
    ("Daily Challenge", "DC"),
    ("Daily Test", "DT"),
]

STATS_MENU = [
    ("MCQ reports", "mcq"),
    ("Code reports", "code"),
    ("Score analysis", "score"),
    ("Time analysis", "time"),
]


def main(argv: list[str] | None = None) -> int:
    """Entry point: ``codedeck [-- flags for codedeck-skillrack]``."""
    args = list(sys.argv[1:] if argv is None else argv)
    try:
        if args:
            return _forward(args)
        return _menu()
    except BackendError as error:
        print(f"{error.code}: {error}", file=sys.stderr)
        return error.exit_code or 1
    except ui.UIError as error:
        print(str(error), file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130


def _forward(args: list[str]) -> int:
    print(formatting.render(backend.run(args)))
    return 0


def _menu() -> int:
    while True:
        choice = ui.choose("CodeDeck SkillRack", MAIN_MENU)
        if choice == "quit":
            return 0
        if choice == "problems":
            _problems()
        elif choice == "stats":
            _stats()
        elif choice == "daily":
            _daily()
        elif choice == "profile":
            print(formatting.render(backend.run(["profile", "show"])))
        else:
            print(formatting.render(backend.run([choice])))


def _problems() -> None:
    levels = backend.run(["problems", "levels"]).get("levels", [])
    level = ui.choose(
        "Level",
        [
            (f"{item.get('label') or item.get('href')}", item.get("lev"))
            for item in levels
        ],
    )
    if level is None:
        level = int(ui.text("Level number"))
    categories = backend.run(["problems", "categories", "--level", level]).get("categories", [])
    category = ui.choose(
        "Category",
        [(item.get("title") or item.get("description", ""), item["index"]) for item in categories],
    )
    tracks = backend.run(
        ["problems", "tracks", "--level", level, "--category", category]
    ).get("tracks", [])
    track = ui.choose("Track", [(item.get("title", ""), item["index"]) for item in tracks])
    sets = backend.run(
        ["problems", "sets", "--level", level, "--category", category, "--track", track]
    ).get("sets", [])
    set_index = ui.choose(
        "Set",
        [
            (f"{item.get('title', '')} ({item.get('challenges_count', '?')})", item["index"])
            for item in sets
        ],
    )
    problems = backend.run(
        [
            "problems",
            "list",
            "--level",
            level,
            "--category",
            category,
            "--track",
            track,
            "--set",
            set_index,
        ]
    ).get("problems", [])
    selected = ui.choose(
        "Problem",
        [
            (f"{item.get('title', '')} (Id-{item.get('program_id', '?')})", item)
            for item in problems
        ],
        fuzzy=True,
    )
    selector = (
        ["--program-id", selected["program_id"]]
        if selected.get("program_id") is not None
        else ["--problem", selected["index"]]
    )
    detail = backend.run(
        [
            "problems",
            "show",
            "--level",
            level,
            "--category",
            category,
            "--track",
            track,
            "--set",
            set_index,
            *selector,
        ]
    )
    print(formatting.render(detail))


def _daily() -> None:
    kind = ui.choose("Daily", DAILY_MENU)
    print(formatting.render(backend.run(["daily", "show", "--kind", kind])))


def _stats() -> None:
    kind = ui.choose("Stats", STATS_MENU)
    print(formatting.render(backend.run(["stats", kind])))


if __name__ == "__main__":
    raise SystemExit(main())
