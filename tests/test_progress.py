import json
from datetime import date

from code2quest.daily_challenges import DAILY_CHALLENGES, daily_challenge
from code2quest.progress import DEFAULT_PLAYER, init_project, level_for_xp, player_name


def test_levels():
    assert level_for_xp(0).level == 1
    assert level_for_xp(999).level == 1
    assert level_for_xp(1000).level == 2
    big = level_for_xp(5500)
    assert (big.level, big.xp_into_level, big.xp_for_next) == (6, 500, 1000)
    assert level_for_xp(-10).level == 1


def test_init_creates_a_self_ignoring_folder(tmp_path):
    state = init_project(tmp_path, "Ada")
    assert (state / ".gitignore").read_text() == "*\n"
    assert json.loads((state / "config.json").read_text()) == {"player": "Ada"}
    assert player_name(tmp_path) == "Ada"


def test_player_name_falls_back(tmp_path):
    assert player_name(tmp_path) == DEFAULT_PLAYER
    (tmp_path / ".code2quest").mkdir()
    (tmp_path / ".code2quest" / "config.json").write_text("not json")
    assert player_name(tmp_path) == DEFAULT_PLAYER
    (tmp_path / ".code2quest" / "config.json").write_text("[1, 2]")
    assert player_name(tmp_path) == DEFAULT_PLAYER


def test_daily_challenge_is_stable_per_day_and_leaves_global_random_alone():
    import random

    random.seed(42)
    expected_next = random.random()
    random.seed(42)
    first = daily_challenge(date(2026, 12, 17))
    assert random.random() == expected_next
    assert daily_challenge(date(2026, 12, 17)) == first
    assert first in DAILY_CHALLENGES
    picks = {daily_challenge(date(2026, 1, n)) for n in range(1, 32)}
    assert len(picks) > 1
