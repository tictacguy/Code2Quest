import random
from datetime import date
from typing import Dict

DAILY_QUESTS = [
    {"name": "Refactor King", "xp": 200, "goal": "Refactor 3 functions"},
    {"name": "Test Champion", "xp": 300, "goal": "Write 5 tests"},
]

class DailyChallenge:
    def __init__(self):
        self.current_date = date.today().isoformat()
        self.current_quest = None
        
    def generate_daily(self) -> Dict:
        """Genera una sfida giornaliera unica"""
        random.seed(self.current_date)
        self.current_quest = random.choice(DAILY_QUESTS)
        return self.current_quest