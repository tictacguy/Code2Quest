from datetime import date

import pytest

from code2quest.git_integration import (
    Commit,
    GitError,
    author_email,
    commit_xp,
    compute_stats,
    is_git_repo,
    read_commits,
)


def d(text):
    return date.fromisoformat(text)


def test_commit_xp_is_capped():
    assert commit_xp(Commit(d("2026-01-01"), 0)) == 0
    assert commit_xp(Commit(d("2026-01-01"), 3)) == 30
    assert commit_xp(Commit(d("2026-01-01"), 500)) == 100


def test_stats_without_commits():
    stats = compute_stats([], today=d("2026-01-10"))
    assert (stats.xp, stats.current_streak, stats.longest_streak, stats.last_commit) == (0, 0, 0, None)


def test_several_commits_on_one_day_do_not_break_the_streak():
    commits = [Commit(d("2026-01-02"), 1), Commit(d("2026-01-02"), 1), Commit(d("2026-01-01"), 1)]
    stats = compute_stats(commits, today=d("2026-01-02"))
    assert stats.active_days == 2
    assert stats.current_streak == 2
    # 3 commits x 10 XP, plus the bonus for the second day of the streak
    assert stats.xp == 30 + 50


def test_current_streak_survives_until_the_next_day_only():
    commits = [Commit(d("2026-01-01"), 1), Commit(d("2026-01-02"), 1)]
    assert compute_stats(commits, today=d("2026-01-03")).current_streak == 2
    assert compute_stats(commits, today=d("2026-01-04")).current_streak == 0


def test_longest_streak_and_bonus_cap():
    days = [d(f"2026-01-{n:02d}") for n in range(1, 16)] + [d("2026-02-01")]
    stats = compute_stats([Commit(day, 0) for day in days], today=d("2026-02-01"))
    assert stats.longest_streak == 15
    assert stats.current_streak == 1
    # bonus 50 * (run - 1) per day, capped at 10 days: 50 * (0+1+...+10 + 10*4)
    assert stats.xp == 50 * (55 + 40)


def test_not_a_repo(tmp_path):
    assert not is_git_repo(tmp_path)
    with pytest.raises(GitError):
        read_commits(tmp_path)


def test_empty_repo(repo):
    assert is_git_repo(repo.path)
    assert read_commits(repo.path) == []


def test_read_commits_counts_files_and_filters_author(repo):
    repo.commit("2026-03-01", {"a.py": "1", "b.py": "2"})
    repo.commit("2026-03-02", {"a.py": "3"})
    repo.commit("2026-03-03", {"c.py": "4"}, author="Someone Else <other@example.com>")

    everyone = read_commits(repo.path)
    assert [(c.day.isoformat(), c.files) for c in everyone] == [
        ("2026-03-03", 1),
        ("2026-03-02", 1),
        ("2026-03-01", 2),
    ]
    email = author_email(repo.path)
    assert email == "1+hero@users.noreply.github.com"
    mine = read_commits(repo.path, author=email)
    assert [c.day.isoformat() for c in mine] == ["2026-03-02", "2026-03-01"]


def test_empty_commit_gives_no_files(repo):
    repo.commit("2026-03-01", {})
    assert read_commits(repo.path) == [Commit(d("2026-03-01"), 0)]
