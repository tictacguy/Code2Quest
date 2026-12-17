from __future__ import annotations

import json
import subprocess
from datetime import date
from pathlib import Path

import click
from rich.console import Console
from rich.markup import escape
from rich.table import Table

from .daily_challenges import daily_challenge
from .export import build_save, record_test_run
from .git_integration import GitError, GitStats, author_email, compute_stats, is_git_repo, read_commits
from .parser import scan_project
from .progress import DEFAULT_PLAYER, STATE_DIR, init_project, level_for_xp, player_name

console = Console()

PROJECT = click.argument(
    "project_path",
    default=".",
    type=click.Path(exists=True, file_okay=False, path_type=Path),
)
ALL_AUTHORS = click.option(
    "--all-authors", is_flag=True, help="Count every commit, not only the ones made with your git email."
)


def _days(n: int) -> str:
    return f"{n} day" if n == 1 else f"{n} days"


def _git_stats(project_path: Path, all_authors: bool) -> GitStats | None:
    if not is_git_repo(project_path):
        return None
    author = None if all_authors else author_email(project_path)
    try:
        return compute_stats(read_commits(project_path, author=author), today=date.today())
    except GitError as exc:
        raise click.ClickException(str(exc)) from exc


@click.group()
@click.version_option(package_name="code2quest")
def cli():
    """Code2Quest turns your coding work into a game."""


@cli.command()
@PROJECT
@click.option("--player", default=DEFAULT_PLAYER, show_default=True, help="Your hero's name.")
def init(project_path: Path, player: str):
    """Set up Code2Quest in a project."""
    name = player.strip() or DEFAULT_PLAYER
    state = init_project(project_path, name)
    console.print(f"[bold]{escape(name)}[/] is ready. Settings saved in {escape(str(state))} (ignored by git).")
    if not is_git_repo(project_path):
        console.print("[yellow]This folder is not a git repository, so commits will not give XP.[/]")


@cli.command()
@PROJECT
@click.option("--top", default=20, show_default=True, help="How many quests to list, hardest first.")
def scan(project_path: Path, top: int):
    """Find the quests hidden in a project's Python code."""
    result = scan_project(project_path)
    if not result.quests:
        console.print(f"No functions found in {result.files_scanned} Python files.")
    else:
        table = Table(title=f"{len(result.quests)} quests in {result.files_scanned} files")
        table.add_column("Quest")
        table.add_column("Where")
        table.add_column("Tier")
        table.add_column("XP", justify="right")
        hardest = sorted(result.quests, key=lambda q: (-q.complexity, q.file, q.line))
        for quest in hardest[:top]:
            table.add_row(quest.name, escape(f"{quest.file}:{quest.line}"), quest.tier, str(quest.xp))
        console.print(table)
    for skipped in result.skipped:
        console.print(f"[yellow]Skipped {escape(skipped)}: it could not be parsed.[/]")


@cli.command("git-stats")
@PROJECT
@ALL_AUTHORS
def git_stats(project_path: Path, all_authors: bool):
    """Show the XP and streak earned from git commits."""
    stats = _git_stats(project_path, all_authors)
    if stats is None:
        raise click.ClickException(f"{project_path} is not inside a git repository.")
    console.print(f"Commits: {stats.commits} on {_days(stats.active_days)}")
    console.print(f"XP from git: [bold]{stats.xp}[/]")
    console.print(f"Streak: {_days(stats.current_streak)} (best {stats.longest_streak})")


@cli.command()
@PROJECT
@ALL_AUTHORS
def status(project_path: Path, all_authors: bool):
    """Show your hero, level and the hardest quests left."""
    stats = _git_stats(project_path, all_authors)
    xp = stats.xp if stats else 0
    level = level_for_xp(xp)
    console.print(f"[bold]{escape(player_name(project_path))}[/], level {level.level}")
    filled = 20 * level.xp_into_level // level.xp_for_next
    console.print(f"[green]{'#' * filled}[/]{'.' * (20 - filled)} {level.xp_into_level}/{level.xp_for_next} XP")
    if stats:
        console.print(f"Streak: {_days(stats.current_streak)} (best {stats.longest_streak})")
    else:
        console.print("[yellow]Not a git repository: no XP from commits.[/]")
    if not Path(project_path, STATE_DIR).is_dir():
        console.print("Tip: run 'code2quest init' to pick a name for your hero.")

    quests = sorted(scan_project(project_path).quests, key=lambda q: (-q.complexity, q.file, q.line))
    console.print(f"Quests: {len(quests)}")
    for quest in quests[:3]:
        console.print(f"  {quest.name} ({quest.tier}, {escape(quest.file)}:{quest.line})")


@cli.command()
@click.argument("paths", nargs=-1, type=click.Path(exists=True, file_okay=False, path_type=Path))
@click.option(
    "-o",
    "--output",
    default="code2quest-save.json",
    show_default=True,
    type=click.Path(dir_okay=False, path_type=Path),
    help="Where to write the save file.",
)
@click.option("--tests", "test_command", help='Run your tests first and record the result, for example --tests "pytest -q".')
@ALL_AUTHORS
@click.option("--anonymize", is_flag=True, help="Swap project, folder and function names for made-up ones.")
def export(paths: tuple[Path, ...], output: Path, test_command: str | None, all_authors: bool, anonymize: bool):
    """Write a save file to load in the web game. Give several paths to bring several projects."""
    projects = list(paths) or [Path(".")]
    today = date.today()
    if test_command:
        for project in projects:
            passed = record_test_run(project, test_command, today)
            console.print(f"Tests in {escape(str(project))}: {'[green]passed[/]' if passed else '[red]failed[/]'}")
    try:
        save = build_save(projects, today, all_authors=all_authors, anonymize=anonymize)
    except GitError as exc:
        raise click.ClickException(str(exc)) from exc
    output.write_text(json.dumps(save, indent=1) + "\n", encoding="utf-8")

    functions = sum(len(f["functions"]) for p in save["projects"] for f in p["folders"])
    commits = sum(d["commits"] for d in save["activity"])
    console.print(
        f"Saved {escape(str(output))}: {len(save['projects'])} project(s), {functions} functions, "
        f"{commits} commits on {_days(len(save['activity']))}."
    )
    console.print("Load it in the game with 'Load my save file'. It never leaves your browser.")
    if _tracked_by_git(output):
        console.print("[yellow]This file holds your function names. Add it to .gitignore if the repo is public.[/]")


def _tracked_by_git(path: Path) -> bool:
    """True when the file sits in a git repo and is not ignored, so it could end up in a commit."""
    folder = path.resolve().parent
    if not is_git_repo(folder):
        return False
    result = subprocess.run(["git", "-C", str(folder), "check-ignore", "-q", path.name], capture_output=True)
    return result.returncode != 0


@cli.command()
def daily():
    """Show today's challenge."""
    challenge = daily_challenge()
    console.print(f"Daily challenge: [bold]{challenge.name}[/]")
    console.print(f"Goal: {challenge.goal}")
    console.print(f"Reward: {challenge.xp} XP")


if __name__ == "__main__":
    cli()
