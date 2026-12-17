"""Write the save file the web game reads.

The file only holds counts and names: folder paths, function names and their complexity, and
per-day activity totals. Never source code, commit messages, emails or author names. With
`anonymize`, the names are swapped for made-up ones too.
"""

from __future__ import annotations

import hashlib
import json
import shlex
import subprocess
from collections import defaultdict
from datetime import date
from pathlib import Path, PurePosixPath

from .git_integration import Commit, author_email, is_git_repo, read_commits
from .parser import iter_files, scan_project
from .progress import STATE_DIR, player_name

SAVE_FORMAT = "code2quest-save"
SAVE_VERSION = 1
# Limits shared with the game's parser (web/src/game/save.ts).
MAX_PROJECTS = 50
MAX_FOLDERS = 500
MAX_FUNCTIONS = 5000
MAX_DAYS = 3660
MAX_TEXT = 120

LANGUAGES = {
    ".py": "Python",
    ".js": "JavaScript",
    ".mjs": "JavaScript",
    ".ts": "TypeScript",
    ".tsx": "TypeScript",
    ".jsx": "JavaScript",
    ".go": "Go",
    ".rs": "Rust",
    ".java": "Java",
    ".kt": "Kotlin",
    ".c": "C",
    ".h": "C",
    ".cpp": "C++",
    ".hpp": "C++",
    ".cs": "C#",
    ".rb": "Ruby",
    ".php": "PHP",
    ".swift": "Swift",
    ".sh": "Shell",
    ".html": "HTML",
    ".css": "CSS",
    ".md": "Markdown",
}

_SYLLABLES = ["ka", "lo", "mi", "ren", "sa", "tor", "vel", "un", "dra", "fen", "gil", "hor", "is", "jun", "mor", "nax"]


def fantasy_name(text: str, parts: int = 2) -> str:
    """A stable made-up name for `text`, so anonymized saves still look the same between exports."""
    digest = hashlib.sha256(text.encode()).digest()
    return "".join(_SYLLABLES[b % len(_SYLLABLES)] for b in digest[:parts])


def _short(text: str) -> str:
    return text[:MAX_TEXT]


def project_summary(path: Path, anonymize: bool = False) -> dict:
    root = path.resolve()
    result = scan_project(root)
    quests = sorted(result.quests, key=lambda q: -q.complexity)[:MAX_FUNCTIONS]

    folders: dict[str, list] = defaultdict(list)
    for quest in quests:
        folders[str(PurePosixPath(quest.file).parent)].append(quest)
    ordered = sorted(folders.items(), key=lambda item: -max(q.complexity for q in item[1]))[:MAX_FOLDERS]

    def name(text: str, parts: int = 2) -> str:
        return fantasy_name(text, parts) if anonymize else text

    def folder_name(folder: str) -> str:
        if folder == ".":
            return name(root.name, 3)
        return "/".join(name(part) for part in folder.split("/")) if anonymize else folder

    languages: dict[str, int] = defaultdict(int)
    for file in iter_files(root):
        language = LANGUAGES.get(file.suffix.lower())
        if language:
            languages[language] += 1

    return {
        "name": _short(name(root.name, 3)),
        "languages": dict(sorted(languages.items(), key=lambda item: -item[1])[:30]),
        "folders": [
            {
                "path": _short(folder_name(folder)),
                "files": len({q.file for q in items}),
                "functions": [
                    {
                        "name": _short(name(q.function, 3) if anonymize else q.function),
                        "file": "" if anonymize else _short(q.file),
                        "complexity": min(q.complexity, 99),
                    }
                    for q in items
                ],
            }
            for folder, items in ordered
        ],
    }


def daily_activity(commits: list[Commit], tests: dict[str, dict]) -> list[dict]:
    days: dict[str, dict] = {}

    def day(key: str) -> dict:
        return days.setdefault(
            key,
            {
                "day": key,
                "commits": 0,
                "files": 0,
                "tests_passed": 0,
                "tests_failed": 0,
                "prs_merged": 0,
                "issues_closed": 0,
            },
        )

    for commit in commits:
        entry = day(commit.day.isoformat())
        entry["commits"] += 1
        entry["files"] += commit.files
    for key, result in tests.items():
        entry = day(key)
        entry["tests_passed"] += result.get("passed", 0)
        entry["tests_failed"] += result.get("failed", 0)
    return [days[key] for key in sorted(days)][-MAX_DAYS:]


def _tests_file(project: Path) -> Path:
    return project / STATE_DIR / "tests.json"


def load_test_history(project: Path) -> dict[str, dict]:
    try:
        data = json.loads(_tests_file(project).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    if not isinstance(data, dict):
        return {}
    return {
        k: {"passed": int(v.get("passed", 0)), "failed": int(v.get("failed", 0))}
        for k, v in data.items()
        if isinstance(k, str) and isinstance(v, dict)
    }


def record_test_run(project: Path, command: str, today: date) -> bool:
    """Runs the project's tests and remembers the result for today in .code2quest/tests.json."""
    try:
        passed = subprocess.run(shlex.split(command), cwd=project).returncode == 0
    except FileNotFoundError:
        passed = False
    history = load_test_history(project)
    entry = history.setdefault(today.isoformat(), {"passed": 0, "failed": 0})
    entry["passed" if passed else "failed"] += 1
    state = project / STATE_DIR
    if not state.exists():
        state.mkdir()
        (state / ".gitignore").write_text("*\n", encoding="utf-8")
    _tests_file(project).write_text(json.dumps(history, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return passed


def build_save(
    paths: list[Path],
    today: date,
    all_authors: bool = False,
    anonymize: bool = False,
) -> dict:
    commits: list[Commit] = []
    tests: dict[str, dict] = defaultdict(lambda: {"passed": 0, "failed": 0})
    projects = []
    for path in paths[:MAX_PROJECTS]:
        projects.append(project_summary(path, anonymize))
        if is_git_repo(path):
            author = None if all_authors else author_email(path)
            commits.extend(read_commits(path, author=author))
        for key, result in load_test_history(path).items():
            tests[key]["passed"] += result["passed"]
            tests[key]["failed"] += result["failed"]

    player = player_name(paths[0])
    return {
        "format": SAVE_FORMAT,
        "version": SAVE_VERSION,
        "generated": today.isoformat(),
        "source": "cli",
        "player": {"name": "Tinker" if anonymize else player[:24]},
        "projects": projects,
        "activity": daily_activity(commits, dict(tests)),
    }
