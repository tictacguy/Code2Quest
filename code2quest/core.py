from .progress import Player
from .quest_log import QuestLog
from .git_integration import GitHero

class GameEngine:
    def __init__(self, project_path: str, player_name: str = "Anonymous Hero"):
        self.project_path = project_path
        self.player = Player(player_name)
        self.quest_log = QuestLog()
        self.git_hero = GitHero(project_path) if self._has_git() else None
        
    def scan_project(self):
        """Analizza il progetto e crea le quest"""
        from .parser import CodeAnalyzer
        analyzer = CodeAnalyzer(self.project_path)
        analyzer.run_scan()
        self.quest_log = analyzer.quests
        
    def show_dashboard(self):
        """Mostra lo stato del gioco"""
        from rich import print
        from .progress import generate_dashboard
        print(generate_dashboard(self.player, self.quest_log))

    def git_rewards(self):
        if self.git_hero:
            rewards = self.git_hero.analyze_commits()
            self.player.add_xp(rewards['xp'])
            return f"⚡ Git Power: +{rewards['xp']}XP (Streak: {rewards['streak']} days)"
        return "Git repository not found"