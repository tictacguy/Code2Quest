"""Read git history with the git command line and turn it into XP and streaks."""

from __future__ import annotations

import subprocess
from dataclasses import dataclass
from datetime import date, timedelta
from pathlib import Path

XP_PER_FILE = 10
MAX_XP_PER_COMMIT = 100
STREAK_BONUS = 50
MAX_STREAK_BONUS_DAYS = 10

_RECORD = "\x1e"


class GitError(Exception):
    pass


@dataclass(frozen=True)
class Commit:
    day: date
    files: int


@dataclass(frozen=True)
class GitStats:
    commits: int
    active_days: int
    xp: int
    current_streak: int
    longest_streak: int
    last_commit: date | None


def _git(path: str | Path, *args: str) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(
            ["git", "-C", str(path), *args],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
    except FileNotFoundError as exc:
        raise GitError("git is not installed or not on PATH") from exc


def is_git_repo(path: str | Path) -> bool:
    try:
        result = _git(path, "rev-parse", "--is-inside-work-tree")
    except GitError:
        return False
    return result.returncode == 0 and result.stdout.strip() == "true"


def author_email(path: str | Path) -> str | None:
    """The email git uses for new commits here, used only to filter the log locally."""
    result = _git(path, "config", "user.email")
    email = result.stdout.strip()
    return email or None


def read_commits(path: str | Path, author: str | None = None) -> list[Commit]:
    """Non-merge commits of the current branch, newest first, dated by author date."""
    args = ["log", "--no-merges", f"--format={_RECORD}%ad", "--date=short", "--name-only"]
    if author:
        # Fixed string, not a regex: noreply emails contain "+".
        args += ["--fixed-strings", f"--author={author}"]
    result = _git(path, *args)
    if result.returncode != 0:
        if "does not have any commits" in result.stderr:
            return []
        raise GitError(result.stderr.strip() or "git log failed")
    commits = []
    for record in result.stdout.split(_RECORD)[1:]:
        lines = [line for line in record.splitlines() if line.strip()]
        commits.append(Commit(day=date.fromisoformat(lines[0]), files=len(lines) - 1))
    return commits


def commit_xp(commit: Commit) -> int:
    return min(commit.files * XP_PER_FILE, MAX_XP_PER_COMMIT)


def compute_stats(commits: list[Commit], today: date | None = None) -> GitStats:
    """XP comes from files touched per commit, plus a bonus for each day that extends a streak."""
    today = today or date.today()
    days = sorted({c.day for c in commits})
    xp = sum(commit_xp(c) for c in commits)

    longest = run = 0
    previous = None
    for day in days:
        run = run + 1 if previous is not None and day - previous == timedelta(days=1) else 1
        xp += STREAK_BONUS * min(run - 1, MAX_STREAK_BONUS_DAYS)
        longest = max(longest, run)
        previous = day

    last = days[-1] if days else None
    current = run if last is not None and today - last <= timedelta(days=1) else 0
    return GitStats(
        commits=len(commits),
        active_days=len(days),
        xp=xp,
        current_streak=current,
        longest_streak=longest,
        last_commit=last,
    )
