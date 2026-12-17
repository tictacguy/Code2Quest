import json
import sys
from datetime import date

from click.testing import CliRunner

from code2quest.cli import cli
from code2quest.export import build_save, fantasy_name, load_test_history, record_test_run

SECRET = "hunter2_do_not_leak"
TODAY = date(2026, 3, 3)


def make_project(repo):
    repo.commit(
        "2026-03-01",
        {
            "pkg/core.py": f'TOKEN = "{SECRET}"\n\ndef load(x):\n    if x:\n        return 1\n    return 2\n',
            "pkg/util.py": "def helper():\n    pass\n",
            "main.py": "def main():\n    pass\n",
            "README.md": "# hi\n",
        },
    )
    repo.commit("2026-03-02", {"pkg/util.py": "def helper():\n    return 3\n"})


def test_save_shape_and_privacy(repo):
    make_project(repo)
    save = build_save([repo.path], TODAY)
    text = json.dumps(save)

    assert save["format"] == "code2quest-save"
    assert save["version"] == 1
    assert save["source"] == "cli"
    assert save["generated"] == "2026-03-03"
    project = save["projects"][0]
    assert project["name"] == repo.path.name
    assert project["languages"] == {"Python": 3, "Markdown": 1}
    folders = {f["path"]: f for f in project["folders"]}
    assert set(folders) == {"pkg", repo.path.name}
    assert folders["pkg"]["files"] == 2
    load = next(fn for fn in folders["pkg"]["functions"] if fn["name"] == "load")
    assert load == {"name": "load", "file": "pkg/core.py", "complexity": 2}
    assert [(d["day"], d["commits"], d["files"]) for d in save["activity"]] == [
        ("2026-03-01", 1, 4),
        ("2026-03-02", 1, 1),
    ]
    # Counts and names only: no code, no commit messages, no emails.
    for leak in (SECRET, "work on", "noreply", "Hero <"):
        assert leak not in text


def test_anonymize_hides_names(repo):
    make_project(repo)
    save = build_save([repo.path], TODAY, anonymize=True)
    text = json.dumps(save)
    for name in ("load", "helper", "pkg", "core.py", repo.path.name):
        assert f'"{name}"' not in text and f"{name}/" not in text
    assert save["player"]["name"] == "Tinker"
    assert fantasy_name("load", 3) == fantasy_name("load", 3)  # stable between exports


def test_other_authors_are_left_out_by_default(repo):
    make_project(repo)
    repo.commit("2026-03-02", {"x.py": "y = 1\n"}, author="Someone Else <other@example.com>")
    assert sum(d["commits"] for d in build_save([repo.path], TODAY)["activity"]) == 2
    assert sum(d["commits"] for d in build_save([repo.path], TODAY, all_authors=True)["activity"]) == 3


def test_several_projects_share_one_activity_log(repo, tmp_path_factory):
    from conftest import Repo

    make_project(repo)
    other = Repo(tmp_path_factory.mktemp("other"))
    other.commit("2026-03-02", {"a.py": "def a():\n    pass\n"})
    save = build_save([repo.path, other.path], TODAY)
    assert len(save["projects"]) == 2
    assert {d["day"]: d["commits"] for d in save["activity"]} == {"2026-03-01": 1, "2026-03-02": 2}


def test_works_outside_git(tmp_path):
    (tmp_path / "a.py").write_text("def a():\n    pass\n")
    save = build_save([tmp_path], TODAY)
    assert save["activity"] == []
    assert save["projects"][0]["folders"][0]["functions"][0]["name"] == "a"


def test_test_runs_are_remembered_per_day(tmp_path):
    ok = f'"{sys.executable}" -c "raise SystemExit(0)"'
    bad = f'"{sys.executable}" -c "raise SystemExit(1)"'
    assert record_test_run(tmp_path, ok, TODAY)
    assert not record_test_run(tmp_path, bad, TODAY)
    assert not record_test_run(tmp_path, "no-such-command-here", date(2026, 3, 4))
    assert load_test_history(tmp_path) == {
        "2026-03-03": {"passed": 1, "failed": 1},
        "2026-03-04": {"passed": 0, "failed": 1},
    }
    assert (tmp_path / ".code2quest" / ".gitignore").read_text() == "*\n"
    days = {d["day"]: d for d in build_save([tmp_path], TODAY)["activity"]}
    assert days["2026-03-03"]["tests_passed"] == 1
    assert days["2026-03-03"]["commits"] == 0


def test_broken_test_history_is_ignored(tmp_path):
    (tmp_path / ".code2quest").mkdir()
    (tmp_path / ".code2quest" / "tests.json").write_text("[1, 2]")
    assert load_test_history(tmp_path) == {}


def test_cli_export(repo):
    make_project(repo)
    out = repo.path / "code2quest-save.json"
    result = CliRunner().invoke(cli, ["export", str(repo.path), "-o", str(out)])
    assert result.exit_code == 0, result.output
    output = " ".join(result.output.split())  # rich wraps long lines
    assert "1 project(s), 3 functions, 2 commits on 2 days" in output
    assert "Add it to .gitignore" in output
    assert json.loads(out.read_text())["format"] == "code2quest-save"

    (repo.path / ".gitignore").write_text("code2quest-save.json\n")
    result = CliRunner().invoke(cli, ["export", str(repo.path), "-o", str(out)])
    assert "Add it to .gitignore" not in " ".join(result.output.split())
