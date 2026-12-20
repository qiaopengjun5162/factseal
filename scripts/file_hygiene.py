#!/usr/bin/env python3
"""通用文件卫生检查（19.8 / E10）——零外部依赖。
范围由环境变量 GATES_SCOPE 决定：staged（pre-commit，暂存文件）/ all-files（CI）。
检查：行尾空白、合并冲突标记、超大文件、大小写冲突、配置可解析（json/toml/yaml）、
源码类文件末尾换行（仅源码扩展，避免误伤 .txt/.csv/生成物）。"""

import json
import os
import subprocess
import sys

MAX_KB = 30000
# 仅这些“源码/配置”扩展检查末尾换行；生成物/数据文件（.json/.txt/.csv/.html/.css）不强制。
EOL_EXTS = (".rs", ".toml", ".sh", ".bash", ".yml", ".yaml", ".js", ".mjs", ".ts", ".md", ".just")
# 二进制扩名直接按二进制处理，避免对 PDF/图片/归档等做文本卫生检查（其前段可能无 \x00）。
BIN_EXTS = (
    ".pdf", ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".ico", ".webp", ".svgz",
    ".zip", ".gz", ".tgz", ".tar", ".bz2", ".xz", ".7z",
    ".wasm", ".woff", ".woff2", ".ttf", ".otf", ".eot",
    ".mov", ".mp4", ".webm", ".mp3", ".wav", ".ogg",
    ".exe", ".so", ".dylib", ".dll", ".bin", ".db", ".sqlite", ".sqlite3",
)


def git_files(args):
    out = subprocess.run(["git", *args], capture_output=True, text=True)
    return [f for f in out.stdout.splitlines() if f.strip()]


def select_files():
    scope = os.environ.get("GATES_SCOPE", "all-files")
    if scope == "staged":
        return git_files(["diff", "--cached", "--name-only", "--diff-filter=ACMR"])
    return git_files(["ls-files"])


def is_binary(path):
    if path.lower().endswith(BIN_EXTS):
        return True
    try:
        with open(path, "rb") as f:
            return b"\x00" in f.read(1024)
    except OSError:
        return True


def main():
    files = select_files()
    errors = []
    seen_lower = {}
    for p in files:
        if not os.path.exists(p):
            continue
        try:
            kb = os.path.getsize(p) // 1024
            if kb > MAX_KB:
                errors.append(f"{p}: 文件过大 {kb}KB > {MAX_KB}KB")
        except OSError:
            pass
        low = p.lower()
        if low in seen_lower and seen_lower[low] != p:
            errors.append(f"大小写冲突: {seen_lower[low]} vs {p}")
        seen_lower[low] = p
        if is_binary(p):
            continue
        try:
            data = open(p, "r", encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        for i, line in enumerate(data.splitlines(), 1):
            if line.startswith(("<<<<<<<", ">>>>>>>")) or line.rstrip() == "=======":
                errors.append(f"{p}:{i}: 合并冲突标记")
            if line != line.rstrip():
                errors.append(f"{p}:{i}: 行尾空白")
        if data and p.endswith(EOL_EXTS) and not data.endswith("\n"):
            errors.append(f"{p}: 缺少文件末尾换行")
        if p.endswith(".json"):
            try:
                json.loads(data)
            except Exception as e:  # noqa: BLE001
                errors.append(f"{p}: JSON 解析失败 {e}")
        elif p.endswith(".toml") and ".example." not in os.path.basename(p):
            try:
                import tomllib

                tomllib.loads(data)
            except Exception as e:  # noqa: BLE001
                errors.append(f"{p}: TOML 解析失败 {e}")
        elif p.endswith((".yml", ".yaml")):
            try:
                import yaml

                yaml.safe_load(data)
            except ModuleNotFoundError:
                pass
            except Exception as e:  # noqa: BLE001
                errors.append(f"{p}: YAML 解析失败 {e}")
    if errors:
        for e in errors[:50]:
            print(f"HYGIENE: {e}")
        print(f"[hygiene] {len(errors)} 处问题（scope={os.environ.get('GATES_SCOPE', 'all-files')}）")
        return 1
    print(f"[hygiene] OK（{len(files)} 文件，scope={os.environ.get('GATES_SCOPE', 'all-files')}）")
    return 0


if __name__ == "__main__":
    sys.exit(main())