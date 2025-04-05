import click
from .core import GameEngine
from .daily_challenges import DailyChallenge

@click.group()
def cli():
    """Code2Quest CLI - Transform your code into an adventure!"""
    pass

@cli.command()
@click.argument('project_path')
def init(project_path):
    """Initialize a new quest project"""
    engine = GameEngine(project_path)
    click.echo(f"⚔️ Adventure started in {project_path}!")

@cli.command()
@click.argument('project_path')
def scan(project_path):
    """Scan project for quests"""
    engine = GameEngine(project_path)
    engine.scan_project()
    click.echo("🔍 Project scanned for quests!")

@cli.command()
def status():
    """Show current status"""
    click.echo("⚔️ Code2Quest Status")
    click.echo("---------------------")
    click.echo("Player: Anonymous Hero (Lvl 1)")
    click.echo("No active quests (run 'scan' first)")

@cli.command()
def git_stats():
    """Mostra ricompense da Git"""
    engine = GameEngine('.')
    click.echo(engine.git_rewards())

@cli.command()
def daily():
    """Mostra la sfida giornaliera"""
    challenge = DailyChallenge().generate_daily()
    click.echo(f"🏆 Daily Challenge: {challenge['name']}")
    click.echo(f"🎯 Goal: {challenge['goal']}")
    click.echo(f"⚡ Reward: {challenge['xp']}XP")

if __name__ == '__main__':
    cli()