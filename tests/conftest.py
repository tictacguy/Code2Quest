import subprocess
from pathlib import Path

import pytest


@pytest.fixture(autouse=True)
def isolated_git(monkeypatch, tmp_path_factory):
    """Keep the developer's own git config out of the tests."""
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", str(tmp_path_factory.mktemp("home") / "gitconfig"))
    monkeypatch.setenv("GIT_CONFIG_NOSYSTEM", "1")


class Repo:
    def __init__(self, path: Path):
        self.path = path
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Hero")
        self.git("config", "user.email", "1+hero@users.noreply.github.com")

    def git(self, *args, env=None):
        subprocess.run(["git", "-C", str(self.path), *args], check=True, capture_output=True, env=env)

    def commit(self, day: str, files: dict, author: str | None = None):
        import os

        for name, content in files.items():
            target = self.path / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content)
        self.git("add", "-A")
        env = {**os.environ, "GIT_AUTHOR_DATE": f"{day}T12:00:00+00:00", "GIT_COMMITTER_DATE": f"{day}T12:00:00+00:00"}
        args = ["commit", "-q", "--allow-empty", "-m", f"work on {day}"]
        if author:
            args.append(f"--author={author}")
        self.git(*args, env=env)


@pytest.fixture
def repo(tmp_path):
    return Repo(tmp_path)
