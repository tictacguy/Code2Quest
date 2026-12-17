import ast

from code2quest.parser import complexity, quest_name, scan_project


def fn_complexity(source: str) -> int:
    return complexity(ast.parse(source).body[0])


def test_quest_name():
    assert quest_name("load_data") == "Load Data Quest"
    assert quest_name("Parser.run_all") == "Parser Run All Quest"
    assert quest_name("_private") == "Private Quest"


def test_complexity_of_straight_code_is_one():
    assert fn_complexity("def f():\n    return 1\n") == 1


def test_complexity_counts_branches_and_bool_ops():
    source = """
def f(x, items):
    if x and x > 1 or x < -1:
        pass
    elif x == 0:
        pass
    for i in items:
        while i:
            i -= 1
    try:
        pass
    except ValueError:
        pass
    return [y for y in items if y]
"""
    # if, bool ops (and + or), elif, for, while, except, comprehension
    assert fn_complexity(source) == 1 + 1 + 2 + 1 + 1 + 1 + 1 + 1


def test_complexity_ignores_nested_functions():
    source = """
def outer():
    def inner(x):
        if x:
            return 1
    return inner
"""
    assert fn_complexity(source) == 1


def test_scan_finds_functions_methods_and_async(tmp_path):
    (tmp_path / "pkg").mkdir()
    (tmp_path / "pkg" / "mod.py").write_text(
        "def top():\n    pass\n\nclass Shop:\n    def buy(self):\n        pass\n\n    async def sell(self):\n        pass\n"
    )
    result = scan_project(tmp_path)
    assert result.files_scanned == 1
    assert [(q.function, q.file, q.line) for q in result.quests] == [
        ("top", "pkg/mod.py", 1),
        ("Shop.buy", "pkg/mod.py", 5),
        ("Shop.sell", "pkg/mod.py", 8),
    ]


def test_scan_skips_broken_files_and_tooling_folders(tmp_path):
    (tmp_path / "ok.py").write_text("def fine():\n    pass\n")
    (tmp_path / "broken.py").write_text("def nope(:\n")
    for folder in (".git", "node_modules", "__pycache__", "build", "x.egg-info"):
        (tmp_path / folder).mkdir()
        (tmp_path / folder / "hidden.py").write_text("def hidden():\n    pass\n")
    venv = tmp_path / "myenv"
    (venv / "lib").mkdir(parents=True)
    (venv / "pyvenv.cfg").write_text("home = /usr/bin\n")
    (venv / "lib" / "dep.py").write_text("def dep():\n    pass\n")

    result = scan_project(tmp_path)
    assert [q.function for q in result.quests] == ["fine"]
    assert result.skipped == ["broken.py"]


def test_tiers_and_xp(tmp_path):
    branches = "\n".join(f"    if x == {i}:\n        pass" for i in range(25))
    (tmp_path / "big.py").write_text(f"def big(x):\n{branches}\n")
    quest = scan_project(tmp_path).quests[0]
    assert quest.complexity == 26
    assert quest.tier == "boss"
    assert quest.xp == 650
