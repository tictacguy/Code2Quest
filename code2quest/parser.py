"""Turn the functions of a Python project into quests."""

from __future__ import annotations

import ast
import os
from dataclasses import dataclass, field
from pathlib import Path

# Folders that never contain the user's own code. Virtualenvs are spotted by their pyvenv.cfg.
SKIP_DIRS = {
    "__pycache__",
    "build",
    "dist",
    "node_modules",
    "site-packages",
}

# Nodes that add a decision point, in the usual cyclomatic complexity sense.
_BRANCH_NODES = (
    ast.If,
    ast.For,
    ast.AsyncFor,
    ast.While,
    ast.IfExp,
    ast.ExceptHandler,
    ast.With,
    ast.AsyncWith,
    ast.Assert,
    ast.comprehension,
    ast.match_case,
)


@dataclass(frozen=True)
class Quest:
    name: str
    function: str
    file: str
    line: int
    complexity: int

    @property
    def tier(self) -> str:
        if self.complexity <= 5:
            return "easy"
        if self.complexity <= 10:
            return "medium"
        if self.complexity <= 20:
            return "hard"
        return "boss"

    @property
    def xp(self) -> int:
        return 25 * self.complexity


@dataclass
class ScanResult:
    quests: list[Quest] = field(default_factory=list)
    files_scanned: int = 0
    skipped: list[str] = field(default_factory=list)


def quest_name(function: str) -> str:
    """`load_data` becomes "Load Data Quest", `Parser.run` becomes "Parser Run Quest"."""
    words = function.replace(".", " ").replace("_", " ").split()
    return " ".join(w[:1].upper() + w[1:] for w in words) + " Quest"


def complexity(node: ast.AST) -> int:
    """Cyclomatic complexity of a function, without descending into nested functions or classes."""
    score = 1
    stack = list(ast.iter_child_nodes(node))
    while stack:
        child = stack.pop()
        if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Lambda)):
            continue
        if isinstance(child, _BRANCH_NODES):
            score += 1
        elif isinstance(child, ast.BoolOp):
            score += len(child.values) - 1
        stack.extend(ast.iter_child_nodes(child))
    return score


class _FunctionCollector(ast.NodeVisitor):
    def __init__(self, file: str):
        self.file = file
        self.scope: list[str] = []
        self.quests: list[Quest] = []

    def _visit_scope(self, node: ast.AST, name: str) -> None:
        self.scope.append(name)
        self.generic_visit(node)
        self.scope.pop()

    def visit_ClassDef(self, node: ast.ClassDef) -> None:
        self._visit_scope(node, node.name)

    def _visit_function(self, node: ast.FunctionDef | ast.AsyncFunctionDef) -> None:
        qualified = ".".join([*self.scope, node.name])
        self.quests.append(
            Quest(
                name=quest_name(qualified),
                function=qualified,
                file=self.file,
                line=node.lineno,
                complexity=complexity(node),
            )
        )
        self._visit_scope(node, node.name)

    visit_FunctionDef = _visit_function
    visit_AsyncFunctionDef = _visit_function


def iter_files(root: Path):
    """Every file of the project, skipping hidden folders, virtualenvs and build output."""
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(
            d
            for d in dirnames
            if not d.startswith(".")
            and d not in SKIP_DIRS
            and not d.endswith(".egg-info")
            and not Path(dirpath, d, "pyvenv.cfg").exists()
        )
        for filename in sorted(filenames):
            yield Path(dirpath, filename)


def iter_python_files(root: Path):
    return (path for path in iter_files(root) if path.suffix == ".py")


def scan_project(project_path: str | Path) -> ScanResult:
    """Collect a quest for every function and method in the project's Python files."""
    root = Path(project_path)
    result = ScanResult()
    for path in iter_python_files(root):
        relative = path.relative_to(root).as_posix()
        try:
            tree = ast.parse(path.read_bytes(), filename=relative)
        except (SyntaxError, ValueError, OSError):
            result.skipped.append(relative)
            continue
        collector = _FunctionCollector(relative)
        collector.visit(tree)
        result.quests.extend(collector.quests)
        result.files_scanned += 1
    return result
