"""One challenge per day, the same for everyone on that date."""

from __future__ import annotations

import random
from dataclasses import dataclass
from datetime import date


@dataclass(frozen=True)
class Challenge:
    name: str
    goal: str
    xp: int


DAILY_CHALLENGES = (
    Challenge("Refactor King", "Refactor 3 functions", 200),
    Challenge("Test Champion", "Write 5 tests", 300),
    Challenge("Bug Hunter", "Fix a bug and add a test that would have caught it", 250),
    Challenge("Tidy Scribe", "Write or improve the docstrings of 3 functions", 150),
    Challenge("Untangler", "Split your most complex function into smaller ones", 350),
    Challenge("Debt Collector", "Resolve 2 TODO or FIXME comments", 200),
    Challenge("Small Steps", "Make 3 small, focused commits", 150),
)


def daily_challenge(day: date | None = None) -> Challenge:
    """Seeded with the date on a private generator, so it never touches the global random state."""
    day = day or date.today()
    return random.Random(day.isoformat()).choice(DAILY_CHALLENGES)
