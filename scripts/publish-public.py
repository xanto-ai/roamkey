#!/usr/bin/env python3
"""把本地分支整理成可公开的提交，并（可选）推送到公开仓库。

    scripts/publish-public.py            # 只生成并检查，打印公开版的提交号
    scripts/publish-public.py --push     # 检查通过后推送到 PUBLIC_URL 的 main

- 上游（Mousehop / lan-mouse）的提交原样保留，提交号、作者、日期都不变。
- 本项目自己的提交逐个重建：去掉 EXCLUDE 里的内部过程文档，作者改成公开账号，
  提交说明只留英文标题与 Co-Authored-By；去掉之后没有内容的提交不再出现。
- 不建分支、不动工作区与暂存区。同样的输入得到同样的提交号，所以再次发布是
  接着上次往后加；改了 EXCLUDE 等规则会改变已公开的提交号，不要随意改。
- 命中 FORBIDDEN 就停止，不推送。个人专用的检查词放在 git 配置
  `publish.forbidden`（正则，可多条），不写进本文件。
"""

import os
import re
import subprocess
import sys
import tempfile

BASE = "6b9a2733d6b8ca17f61f9d891a660ac295d95e28"  # Mousehop v0.17.1
# 带用户名是为了绕开本机把 https://github.com/ 改写到第三方代理的 git 设置：
# 推送要直连 GitHub，凭据不能经过代理。
PUBLIC_URL = "https://xanto-ai@github.com/xanto-ai/roamkey.git"
AUTHOR = ("xanto-ai", "260198906+xanto-ai@users.noreply.github.com")
# 官网源码（含部署脚本与发布记录）从未公开过；它加入之前的公开提交不受影响。
EXCLUDE = [".specify", "specs", "docs/handoff", ".xanto", "website", "scripts/publish-public.py"]
# 公开版的提交标题一律用英文。早期提交的英文标题列在这里；以后的提交在说明末尾写一行
# `Public-Subject: <英文标题>`，不用再改这张表。改动已公开的标题会改变提交号。
SUBJECTS = {
    "b2d1da7": "fix(capture/macos): stop forwarding mouse events injected by UU Remote",
    "3ee6f5b": "refactor(capture/macos): detect remote-control input by event source, not by app",
    "5cbd1c1": "feat(macos): drag and paste files between Macs",
    "7474ce3": "chore: rename the project to RoamKey",
    "9e161d2": "feat: turn on clipboard and file sharing by default, add launch at login",
    "840d646": "feat: minimal start screen and automatic discovery of computers by the host",
    "375e4ea": "fix(discovery): harden session checks and host tracking after review",
    "5ec4077": "feat(proto): add the building blocks for arranging computers on a grid",
    "7df1457": "feat: add routing and exit rules, and a virtual desktop for tests",
    "643c4de": "feat: ask to allow or ignore a new computer, and fix connection drops",
    "fd51869": "feat(capture,emulation): switch targets and leave through a member's screen edge",
    "d1c847b": "feat(group): replace the four sides with a grid arrangement",
    "5d2b858": "fix(service): exit reliably when a stop signal arrives while busy",
    "fc67166": "feat: add the arrangement canvas, wallpaper colours and Windows edge reporting",
    "1e4d847": "feat: arrange computers by dragging, cross them in a row and switch hosts",
    "57908d9": "feat(files): add safe file names, failure reasons and the drag helper protocol",
    "13e8157": "feat(windows): capture and drop dragged files, show notifications",
    "0986517": "feat(windows): drag and paste files to and from Windows, fix a daemon freeze",
    "da8024d": "feat(i18n): add the translation crate for 18 languages and its checks",
    "61529dd": "feat(i18n): add the language setting and macOS permission texts",
    "7a39d47": "feat(i18n): translate the interface and notifications into 18 languages",
    "85b7b46": "feat(macos): explain the Local Network permission in 18 languages",
    "664bd90": "chore(release): 0.18.0, with packaging scripts for macOS and Windows",
    "380dbfe": "build(windows): retry signing when the timestamp server fails",
    "5202453": "build(windows): build the installer under its final name to avoid an NSIS warning",
    "75157ae": "fix(macos): add the Apple Events entitlement so the clipboard privacy list works",
    "797e770": "fix: keep keystrokes and clipboard text out of the log, fix a crash on long Chinese text",
    "2330070": 'fix: stop reporting "disconnected" when the pointer crosses a computer in the middle',
    "16cd866": "chore(release): 0.18.1",
    "8d03d9f": "build(macos): pin the build output folder in the packaging script",
    "5c0b0dd": "feat(gtk): show each computer's real wallpaper, frosted on hover",
    "7eac881": "feat(wallpaper): follow light and dark mode",
    "e733936": "feat: new logo, a keycap split between two computers",
    "0570657": "chore: prepare the open-source release",
    "8596862": "docs: new README with animated tour, move the manual to docs/GUIDE.md",
    "7690eab": "docs(tour): compare frames when encoding to remove compression ghosts",
    "1689d47": "ci: allow starting the tests by hand",
    "8874d40": "fix(linux): silence warnings for code used only on macOS and Windows",
    "f20038b": "fix(linux): silence a warning for a notification used only by file dragging",
    "9d0a0aa": "ci(windows): build GTK with the latest stable Rust",
    "0032de8": "ci: drop Intel Mac, where GTK takes hours to build from source",
    "5b025b2": "fix: use LF line endings everywhere, fixing two tests on Windows",
    "3824478": "ci(windows): skip a test with a known issue, add a time limit and cache GTK early",
    "e6d6eee": "chore(release): 0.19.0",
    "4ce847a": "test: fix a test that fails on a freshly started Windows machine",
    "497f98c": "fix(emulation): stop key repeat and release the key unless the host confirms it is still held",
    "514a9e6": "feat: deliver key presses reliably over a poor connection, and say when some did not arrive",
    "ceba0a7": "feat(capture/macos): log when the pointer stays inside because a mouse button is held",
    "b81a60b": "feat(gtk): add a new computer by dragging its card into the arrangement",
}
FORBIDDEN = [
    r"\b192\.168\.5\.\d+",
    r"BEGIN [A-Z ]*PRIVATE KEY-----\\n(?!legacy)",
    r"\bgh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}",
    r"\bAKIA[0-9A-Z]{16}\b|\bxox[abp]-[A-Za-z0-9-]{10,}|\bsk-[A-Za-z0-9_-]{20,}",
]


def git(*args, env=None, data=None):
    result = subprocess.run(
        ["git", *args],
        input=data,
        env={**os.environ, **(env or {})},
        capture_output=True,
        check=False,
    )
    if result.returncode:
        sys.exit(f"git {args[0]} 失败：{result.stderr.decode(errors='replace')}")
    return result.stdout.decode("utf-8", errors="replace")


def tree_of(commit, index):
    env = {"GIT_INDEX_FILE": index}
    git("read-tree", commit, env=env)
    git("rm", "-r", "-q", "-f", "--cached", "--ignore-unmatch", "--", *EXCLUDE, env=env)
    return git("write-tree", env=env).strip()


def public_message(commit):
    text = git("show", "-s", "--format=%B", commit)
    trailers = [x for x in text.splitlines() if x.startswith("Co-Authored-By:")]
    own = [x.split(":", 1)[1].strip() for x in text.splitlines() if x.startswith("Public-Subject:")]
    subject = SUBJECTS.get(commit[:7]) or (own[-1] if own else text.splitlines()[0])
    if not subject.isascii():
        sys.exit(f"提交 {commit[:7]} 缺少英文标题，请在提交说明里加一行 Public-Subject:（{subject}）")
    lines = [subject]
    if trailers:
        lines += ["", *trailers]
    return "\n".join(lines) + "\n"


def rebuild(head):
    if git("rev-list", "--merges", f"{BASE}..{head}").strip():
        sys.exit("分支里有合并提交，本脚本只处理直线历史")
    parent, parent_tree = BASE, git("rev-parse", f"{BASE}^{{tree}}").strip()
    with tempfile.TemporaryDirectory() as tmp:
        for commit in git("rev-list", "--reverse", f"{BASE}..{head}").split():
            tree = tree_of(commit, os.path.join(tmp, "index"))
            if tree == parent_tree:
                continue
            date = git("show", "-s", "--format=%aI", commit).strip()
            env = {
                "GIT_AUTHOR_NAME": AUTHOR[0],
                "GIT_AUTHOR_EMAIL": AUTHOR[1],
                "GIT_AUTHOR_DATE": date,
                "GIT_COMMITTER_NAME": AUTHOR[0],
                "GIT_COMMITTER_EMAIL": AUTHOR[1],
                "GIT_COMMITTER_DATE": date,
            }
            message = public_message(commit).encode()
            parent = git("commit-tree", tree, "-p", parent, env=env, data=message).strip()
            parent_tree = tree
    return parent


def check(public):
    extra = subprocess.run(
        ["git", "config", "--get-all", "publish.forbidden"], capture_output=True, text=True
    ).stdout.split("\n")
    patterns = [re.compile(p) for p in [*FORBIDDEN, *filter(None, extra)]]
    if len(patterns) == len(FORBIDDEN):
        print("注意：没有设置 publish.forbidden，只检查了通用规则")
    log = git("log", "-p", "--text", "--format=commit %H%n%an <%ae>%n%cn <%ce>%n%B", f"{BASE}..{public}")
    names = git("ls-tree", "-r", "--name-only", "-z", public).replace("\0", "\n")
    hits = [
        line[:160]
        for line in (log + names).splitlines()
        # 上下文行与删除行里的上游内容不是本次新增的
        if not line.startswith((" ", "-")) and any(p.search(line) for p in patterns)
    ]
    for path in EXCLUDE:
        hits += [f"没有去掉：{n}" for n in names.splitlines() if n == path or n.startswith(path + "/")]
    if hits:
        print("\n".join(hits[:40]))
        sys.exit(f"有 {len(hits)} 处不能公开的内容，已停止")


def main():
    public = rebuild(git("rev-parse", "HEAD").strip())
    check(public)
    count = git("rev-list", "--count", f"{BASE}..{public}").strip()
    print(f"检查通过：{public}（上游 {BASE[:7]} 之后 {count} 个提交）")
    if "--push" in sys.argv[1:]:
        subprocess.run(["git", "push", PUBLIC_URL, f"{public}:refs/heads/main"], check=True)


if __name__ == "__main__":
    main()
