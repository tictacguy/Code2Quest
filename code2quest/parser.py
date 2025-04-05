import ast

class CodeAnalyzer(ast.NodeVisitor):
    def __init__(self, project_path):
        self.project_path = project_path
        self.quests = []
        
    def visit_FunctionDef(self, node):
        quest = {
            "name": self._generate_quest_name(node.name),
            "complexity": self._calculate_complexity(node),
            "status": "pending"
        }
        self.quests.append(quest)
        
    def _generate_quest_name(self, func_name):
        return func_name.replace('_', ' ').title() + " Quest"