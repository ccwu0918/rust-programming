#!/usr/bin/env python3
"""由各章 README、範例與練習題產生 Colab 筆記本（notebooks/*.ipynb）。

教材以各章資料夾為準，修改 README 或程式後重新執行即可同步：

    python3 tools/gen_notebooks.py
"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "ccwu0918/rust-programming"
BLOB = f"https://github.com/{REPO}/blob/main"

# 需要特殊執行方式的範例（預設是 cargo run -q -p 章 --example 名稱）
RUN_OVERRIDES = {
    ("ch02-input-output", "ohmcalc"): 'echo "12 470" | cargo run -q -p ch02-input-output --example ohmcalc',
    ("ch11-project-rlc", "analyzer"): "cargo run -q -p ch11-project-rlc --example analyzer -- -r 10 -l 0.01 -c 1e-6 --csv sweep.csv",
}

SETUP = f'''# 安裝 Rust 並下載教材（每次開啟筆記本先執行這一格；第一次約需 1 分鐘）
import os, subprocess
cargo_bin = os.path.expanduser("~/.cargo/bin")
if not os.path.exists(os.path.join(cargo_bin, "cargo")):
    subprocess.run("curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal",
                   shell=True, check=True)
os.environ["PATH"] = cargo_bin + ":" + os.environ["PATH"]
if not os.path.exists("/content/rust-programming"):
    subprocess.run("git clone --depth 1 https://github.com/{REPO}.git /content/rust-programming",
                   shell=True, check=True)
os.chdir("/content/rust-programming")
print(subprocess.run(["cargo", "--version"], capture_output=True, text=True).stdout)'''


def md(text):
    return {"cell_type": "markdown", "metadata": {}, "source": text.strip("\n").splitlines(keepends=True)}


def code(text):
    return {"cell_type": "code", "metadata": {}, "execution_count": None, "outputs": [],
            "source": text.strip("\n").splitlines(keepends=True)}


def absolutize(text, chapter):
    """把 README 裡的相對連結改成 GitHub 網址，Colab 裡才點得開。"""
    def repl(m):
        target = m.group(2)
        if re.match(r"^(https?:|#|mailto:)", target):
            return m.group(0)
        return f"{m.group(1)}({BLOB}/{chapter}/{target})"
    return re.sub(r"(\[[^\]]*\])\(([^)\s]+)\)", repl, text)


def build(chapter_dir):
    chapter = chapter_dir.name
    nb_name = f"{chapter}.ipynb"
    readme = (chapter_dir / "README.md").read_text(encoding="utf-8")
    cells = [
        md(f'<a href="https://colab.research.google.com/github/{REPO}/blob/main/notebooks/{nb_name}" '
           'target="_parent"><img src="https://colab.research.google.com/assets/colab-badge.svg" '
           'alt="Open In Colab"/></a>'),
        md("# 班級:   學號:   姓名:  "),
        md("> 請先選「檔案 → 在雲端硬碟中儲存複本」，在自己的複本上作答。"),
        code(SETUP),
    ]

    exercise_md = ""
    for sec in re.split(r"(?m)^(?=## )", absolutize(readme, chapter)):
        if not sec.strip():
            continue
        if sec.startswith("## 📝 練習"):
            exercise_md = sec
            continue
        cells.append(md(sec))

    examples = sorted((chapter_dir / "examples").glob("*.rs"))
    if examples:
        cells.append(md("## ▶️ 動手執行範例\n\n每個範例分成兩格：第一格是程式碼（可以直接修改，"
                        "執行後會寫回檔案），第二格編譯並執行。第一次編譯會比較久。"))
    for ex in examples:
        name = ex.stem
        cells.append(md(f"### {name}"))
        cells.append(code(f"%%writefile {chapter}/examples/{ex.name}\n{ex.read_text(encoding='utf-8')}"))
        cmd = RUN_OVERRIDES.get((chapter, name), f"cargo run -q -p {chapter} --example {name}")
        cells.append(code("!" + cmd))

    src = chapter_dir / "src"
    if (src / "exercises.rs").exists():
        cells.append(md(exercise_md or "## 📝 練習"))
        for f, note in [("types.rs", "（題目定義，請勿修改，執行即可）"), ("exercises.rs", "（在這裡作答）")]:
            p = src / f
            if p.exists():
                cells.append(md(f"**src/{f}** {note}"))
                cells.append(code(f"%%writefile {chapter}/src/{f}\n{p.read_text(encoding='utf-8')}"))
        cells.append(md("執行測試，全部顯示 `ok` 就代表完成："))
        cells.append(code(f"!cargo test -q -p {chapter} 2>&1 | tail -40"))

    nb = {
        "cells": cells,
        "metadata": {
            "colab": {"provenance": []},
            "kernelspec": {"display_name": "Python 3", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 0,
    }
    out = ROOT / "notebooks" / nb_name
    out.parent.mkdir(exist_ok=True)
    out.write_text(json.dumps(nb, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return out


if __name__ == "__main__":
    for d in sorted(ROOT.glob("ch[0-9][0-9]-*")):
        print("產生", build(d).relative_to(ROOT))
