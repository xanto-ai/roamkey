#!/usr/bin/env python3
"""把本地分支整理成可公开的提交，并（可选）推送到公开仓库。

    scripts/publish-public.py            # 只生成并检查，打印公开版的提交号
    scripts/publish-public.py --push     # 检查通过后推送到 PUBLIC_URL 的 main

- 上游（Mousehop / lan-mouse）的提交原样保留，提交号、作者、日期都不变。
- 本项目自己的提交逐个重建：去掉 EXCLUDE 里的内部过程文档，作者改成公开账号，
  提交说明只留标题与 Co-Authored-By；去掉之后没有内容的提交不再出现。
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
EXCLUDE = [".specify", "specs", "docs/handoff", ".xanto", "scripts/publish-public.py"]
# 去掉过程文档后，标题里不再对应的半句也一并去掉。
SUBJECTS = {
    "8d03d9f": "Mac 打包脚本固定编译输出目录",
    "375e4ea": "002 再次复查后的补充修复",
    "664bd90": "0.18.0：正式安装包的打包脚本",
    "da8024d": "004 第 1 轮：18 种语言的翻译引擎包与检查",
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
    lines = [SUBJECTS.get(commit[:7], text.splitlines()[0])]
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
