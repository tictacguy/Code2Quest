from click.testing import CliRunner

from code2quest import cli as cli_module
from code2quest.cli import cli


def run(*args):
    result = CliRunner().invoke(cli, list(args))
    return result


def test_version():
    result = run("--version")
    assert result.exit_code == 0
    assert "version" in result.output


def test_daily():
    result = run("daily")
    assert result.exit_code == 0
    assert "Daily challenge:" in result.output


def test_init_and_status_outside_git(tmp_path):
    (tmp_path / "game.py").write_text("def slay_dragon(x):\n    if x:\n        return 1\n")
    result = run("init", str(tmp_path), "--player", "Ada")
    assert result.exit_code == 0, result.output
    assert "not a git repository" in result.output

    result = run("status", str(tmp_path))
    assert result.exit_code == 0, result.output
    assert "Ada" in result.output
    assert "level 1" in result.output
    assert "Slay Dragon Quest" in result.output


def test_scan(tmp_path):
    (tmp_path / "a.py").write_text("def easy():\n    pass\n\ndef hard(x):\n    if x:\n        pass\n")
    (tmp_path / "bad.py").write_text("def (:\n")
    result = run("scan", str(tmp_path), "--top", "1")
    assert result.exit_code == 0, result.output
    assert "Hard Quest" in result.output
    assert "Easy Quest" not in result.output
    assert "Skipped bad.py" in result.output


def test_scan_rejects_missing_path(tmp_path):
    result = run("scan", str(tmp_path / "nope"))
    assert result.exit_code != 0


def test_git_stats(repo):
    repo.commit("2026-03-01", {"a.py": "1", "b.py": "2"})
    result = run("git-stats", str(repo.path))
    assert result.exit_code == 0, result.output
    assert "Commits: 1 on 1 day" in result.output
    assert "XP from git: 20" in result.output


def test_git_stats_outside_git(tmp_path):
    result = run("git-stats", str(tmp_path))
    assert result.exit_code == 1
    assert "not inside a git repository" in result.output


def test_status_with_git(repo):
    repo.commit("2026-03-01", {"a.py": "def f():\n    pass\n"})
    result = run("status", str(repo.path))
    assert result.exit_code == 0, result.output
    assert "Anonymous Hero" in result.output
    assert "10/1000 XP" in result.output
    assert "code2quest init" in result.output


def test_markup_in_names_is_printed_literally(tmp_path):
    result = run("init", str(tmp_path), "--player", "[red]Ada")
    assert result.exit_code == 0, result.output
    assert "[red]Ada" in result.output
