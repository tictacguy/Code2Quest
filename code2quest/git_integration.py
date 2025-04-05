import git
from datetime import datetime
from typing import Dict

class GitHero:
    def __init__(self, repo_path: str):
        self.repo = git.Repo(repo_path)
        
    def analyze_commits(self) -> Dict:
        """Assegna XP basati sui commit"""
        stats = {
            'xp': 0,
            'streak': 0,
            'last_commit_date': None
        }
        
        for commit in self.repo.iter_commits():
            stats['xp'] += len(commit.stats.files) * 10
            
            # Bonus streak giornaliero
            commit_date = commit.committed_datetime.date()
            if stats['last_commit_date'] and (stats['last_commit_date'] - commit_date).days == 1:
                stats['streak'] += 1
                stats['xp'] += stats['streak'] * 50
            else:
                stats['streak'] = 0
                
            stats['last_commit_date'] = commit_date
        
        return stats