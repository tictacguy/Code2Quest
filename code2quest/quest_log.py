from typing import List, Dict

class QuestLog:
    def __init__(self):
        self.quests: List[Dict] = []
    
    def add_quest(self, quest: Dict):
        self.quests.append(quest)
    
    def complete_quest(self, quest_name: str):
        for quest in self.quests:
            if quest["name"] == quest_name:
                quest["status"] = "completed"
                return True
        return False