from typing import List

class Player:
    def __init__(self, name: str):
        self.name = name
        self.xp: int = 0
        self.level: int = 1
        self.badges: List[str] = []
        
    def add_xp(self, amount: int) -> bool:
        """Ritorna True se il livello aumenta"""
        self.xp += amount
        return self._check_level_up()
        
    def _check_level_up(self) -> bool:
        required_xp = 1000 * self.level
        if self.xp >= required_xp:
            self.level += 1
            return True
        return False