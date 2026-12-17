"""Levels and the local player profile."""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

XP_PER_LEVEL = 1000
DEFAULT_PLAYER = "Anonymous Hero"
STATE_DIR = ".code2quest"


@dataclass(frozen=True)
class Level:
    level: int
    xp_into_level: int
    xp_for_next: int


def level_for_xp(xp: int) -> Level:
    """Every 1000 XP is one level, so 2500 XP means level 3 with 500 XP towards level 4."""
    xp = max(xp, 0)
    return Level(level=xp // XP_PER_LEVEL + 1, xp_into_level=xp % XP_PER_LEVEL, xp_for_next=XP_PER_LEVEL)


def init_project(project_path: str | Path, player: str) -> Path:
    """Create the local .code2quest folder. It ignores itself, so nothing in it reaches git."""
    state = Path(project_path, STATE_DIR)
    state.mkdir(exist_ok=True)
    (state / ".gitignore").write_text("*\n", encoding="utf-8")
    (state / "config.json").write_text(json.dumps({"player": player}, indent=2) + "\n", encoding="utf-8")
    return state


def player_name(project_path: str | Path) -> str:
    config = Path(project_path, STATE_DIR, "config.json")
    try:
        name = json.loads(config.read_text(encoding="utf-8")).get("player")
    except (OSError, ValueError, AttributeError):
        return DEFAULT_PLAYER
    return name if isinstance(name, str) and name.strip() else DEFAULT_PLAYER
