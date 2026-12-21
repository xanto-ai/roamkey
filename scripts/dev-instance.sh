#!/usr/bin/env bash
# 在本机启动、停止若干份互相隔离的 RoamKey 后台实例，用于本机验证。
# 每个实例有自己的 HOME、配置、日志、pid 文件，键鼠后端固定为 dummy，
# 不会碰到正在使用的旧版应用（占用 4252 端口）。
#
# 用法见 usage()。需要先：export ROAMKEY_DEV_BASE="$(mktemp -d /tmp/rk.XXXXXX)"
# 目录要短：界面与后台的通信套接字在 HOME 之下，路径总长有系统上限（约 104 字符）。
set -u

OLD_APP_PORT=4252

usage() {
    cat >&2 <<'USAGE'
用法：
  dev-instance.sh start  <名称> <端口>
  dev-instance.sh stop   <名称>
  dev-instance.sh status [名称]
  dev-instance.sh path   <名称> <home|config|socket|log|pid>
  dev-instance.sh ipc    <名称> '<一行 JSON 请求>' [等待秒数]
  dev-instance.sh events <名称> [等待秒数]
环境变量：
  ROAMKEY_DEV_BASE  必填，所有实例所在目录
  ROAMKEY_BIN       可选，默认 target/debug/roamkey
  ROAMKEY_DEV_DEFAULT_CONFIG
                    可选，设为 1 时不传 --config、也不预先创建配置目录，
                    让程序按默认位置（实例 HOME 下的 .config/roamkey/）自己找配置。
                    用于验证首次启动时导入上一版配置。
USAGE
}

die() { echo "dev-instance: $*" >&2; exit 1; }

repo_root() { cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd; }

require_base() {
    [ -n "${ROAMKEY_DEV_BASE:-}" ] || die '未设置 ROAMKEY_DEV_BASE。请先执行：export ROAMKEY_DEV_BASE="$(mktemp -d /tmp/rk.XXXXXX)"'
    [ -d "$ROAMKEY_DEV_BASE" ] || die "ROAMKEY_DEV_BASE 不是目录：$ROAMKEY_DEV_BASE"
    BASE=$(cd "$ROAMKEY_DEV_BASE" && pwd)
}

check_name() {
    case "${1:-}" in
        ''|*[!A-Za-z0-9_-]*) die "实例名只能含字母、数字、下划线、连字符：'${1:-}'" ;;
    esac
}

# 设置 INST HOME_DIR CONFIG LOG PID_FILE PORT_FILE SOCKET
set_paths() {
    require_base
    check_name "$1"
    INST="$BASE/$1"
    HOME_DIR="$INST/home"
    CONFIG="$HOME_DIR/.config/roamkey/config.toml"
    LOG="$INST/daemon.log"
    PID_FILE="$INST/daemon.pid"
    PORT_FILE="$INST/port"
    if [ "$(uname -s)" = Darwin ]; then
        SOCKET="$HOME_DIR/Library/Caches/roamkey-socket.sock"
    else
        SOCKET="$HOME_DIR/run/roamkey-socket.sock"
    fi
}

# pid 对应的进程命令行
cmdline_of() { ps -p "$1" -o command= 2>/dev/null; }

# pid 文件里的进程是否确实是这份实例（命令行含它的 home/ 路径，或 --port 端口）
pid_is_instance() {
    local pid=$1 cmd port
    cmd=$(cmdline_of "$pid") || return 1
    [ -n "$cmd" ] || return 1
    case "$cmd" in *"$HOME_DIR/"*) return 0 ;; esac
    if [ -f "$PORT_FILE" ]; then
        port=$(cat "$PORT_FILE")
        case "$cmd" in *"--port $port "*|*"--port $port") return 0 ;; esac
    fi
    return 1
}

read_pid() { [ -f "$PID_FILE" ] && tr -dc '0-9' <"$PID_FILE"; }

alive() { [ -n "${1:-}" ] && kill -0 "$1" 2>/dev/null; }

port_in_use() {
    python3 - "$1" <<'PY'
import socket, sys
p = int(sys.argv[1])
for kind in (socket.SOCK_STREAM, socket.SOCK_DGRAM):
    s = socket.socket(socket.AF_INET, kind)
    try:
        s.bind(("0.0.0.0", p))
    except OSError:
        sys.exit(0)
    finally:
        s.close()
sys.exit(1)
PY
}

cmd_start() {
    [ $# -eq 2 ] || { usage; die "start 需要 <名称> <端口>"; }
    set_paths "$1"
    local port=$2
    case "$port" in ''|*[!0-9]*) die "端口必须是数字：$port" ;; esac
    [ "$port" -ge 1024 ] && [ "$port" -le 65535 ] || die "端口超出范围 1024-65535：$port"
    [ "$port" -ne "$OLD_APP_PORT" ] || die "拒绝使用 $OLD_APP_PORT 端口（旧版应用占用）"

    local bin=${ROAMKEY_BIN:-"$(repo_root)/target/debug/roamkey"}
    [ -x "$bin" ] || die "找不到可执行文件：$bin。请先自行构建（cargo build -p roamkey），或用 ROAMKEY_BIN 指定"
    command -v python3 >/dev/null || die "需要 python3 检查端口"

    local old
    old=$(read_pid || true)
    if alive "$old" && pid_is_instance "$old"; then
        die "实例 $1 已在运行（pid $old）"
    fi
    port_in_use "$port" && die "端口 $port 已被占用"

    mkdir -p "$HOME_DIR/Library/Caches" "$HOME_DIR/run" "$INST/tmp" \
        || die "无法创建实例目录"
    local config_args=()
    if [ "${ROAMKEY_DEV_DEFAULT_CONFIG:-}" = 1 ]; then
        mkdir -p "$HOME_DIR/.config" || die "无法创建实例目录"
    else
        mkdir -p "$HOME_DIR/.config/roamkey" || die "无法创建实例目录"
        config_args=(--config "$CONFIG")
    fi
    chmod 700 "$HOME_DIR/run"
    if [ "${#SOCKET}" -gt 103 ]; then
        die "套接字路径过长（${#SOCKET} 字符，系统上限约 104）：$SOCKET。请用更短的目录，例如 export ROAMKEY_DEV_BASE=\"\$(mktemp -d /tmp/rk.XXXXXX)\""
    fi
    rm -f "$SOCKET" "$PID_FILE"
    echo "$port" >"$PORT_FILE"
    : >"$LOG"

    # env -i 清掉其余环境变量（含 XDG_*），只保留必要项；HOME 指向实例
    env -i PATH="$PATH" HOME="$HOME_DIR" USER="${USER:-dev}" LANG="${LANG:-en_US.UTF-8}" \
        TMPDIR="$INST/tmp/" RUST_LOG="${RUST_LOG:-roamkey=debug}" \
        XDG_RUNTIME_DIR="$HOME_DIR/run" \
        nohup "$bin" --port "$port" ${config_args[@]+"${config_args[@]}"} \
        --capture-backend dummy --emulation-backend dummy daemon \
        >>"$LOG" 2>&1 </dev/null &
    local pid=$!
    echo "$pid" >"$PID_FILE"

    local i
    for i in $(seq 1 100); do   # 最多约 10 秒
        if ! alive "$pid"; then
            echo "dev-instance: 进程已退出，日志末尾：" >&2
            tail -n 30 "$LOG" >&2
            rm -f "$PID_FILE"
            exit 1
        fi
        if [ -S "$SOCKET" ]; then
            echo "实例 $1 已启动：pid $pid 端口 $port"
            echo "  home   $HOME_DIR"
            echo "  socket $SOCKET"
            return 0
        fi
        sleep 0.1
    done
    echo "dev-instance: 等待套接字超时，日志末尾：" >&2
    tail -n 30 "$LOG" >&2
    exit 1
}

cmd_stop() {
    [ $# -eq 1 ] || { usage; die "stop 需要 <名称>"; }
    set_paths "$1"
    [ -f "$PID_FILE" ] || die "实例 $1 没有 pid 记录，未动任何进程"
    local pid
    pid=$(read_pid)
    [ -n "$pid" ] || die "pid 文件内容无效：$PID_FILE"
    if ! alive "$pid"; then
        echo "实例 $1 的进程 $pid 已不存在，清理记录"
        rm -f "$PID_FILE" "$SOCKET"
        return 0
    fi
    pid_is_instance "$pid" || die "pid $pid 的命令行与实例 $1 对不上，未动：$(cmdline_of "$pid")"
    kill -TERM "$pid" 2>/dev/null
    local i
    for i in $(seq 1 100); do   # 最多约 10 秒
        alive "$pid" || break
        sleep 0.1
    done
    if alive "$pid"; then
        echo "dev-instance: 终止超时，强制结束 $pid" >&2
        kill -KILL "$pid" 2>/dev/null
        for i in $(seq 1 30); do alive "$pid" || break; sleep 0.1; done
        alive "$pid" && die "pid $pid 仍未退出"
    fi
    rm -f "$PID_FILE" "$SOCKET"
    echo "实例 $1 已停止（pid $pid）"
}

status_one() {
    set_paths "$1"
    local pid state=已停止 port=-
    pid=$(read_pid || true)
    [ -f "$PORT_FILE" ] && port=$(cat "$PORT_FILE")
    if alive "$pid"; then
        if pid_is_instance "$pid"; then state="运行中"; else state="pid $pid 与实例对不上"; fi
    fi
    echo "$1: $state pid=${pid:--} port=$port"
    echo "  home   $HOME_DIR"
    echo "  config $CONFIG"
    echo "  socket $SOCKET"
    echo "  log    $LOG"
    echo "  pid    $PID_FILE"
}

cmd_status() {
    require_base
    if [ $# -ge 1 ]; then
        set_paths "$1"
        [ -d "$INST" ] || die "没有实例 $1"
        status_one "$1"
        return 0
    fi
    local d found=0
    for d in "$BASE"/*/; do
        [ -d "${d}home" ] || continue
        found=1
        status_one "$(basename "$d")"
    done
    [ "$found" -eq 1 ] || echo "（$BASE 下没有实例）"
}

cmd_path() {
    [ $# -eq 2 ] || { usage; die "path 需要 <名称> <home|config|socket|log|pid>"; }
    set_paths "$1"
    case "$2" in
        home) echo "$HOME_DIR" ;;
        config) echo "$CONFIG" ;;
        socket) echo "$SOCKET" ;;
        log) echo "$LOG" ;;
        pid) echo "$PID_FILE" ;;
        *) die "未知路径类型：$2" ;;
    esac
}

# talk <名称> <请求或空> <等待秒数>
talk() {
    local name=$1 req=$2 wait=$3
    set_paths "$name"
    case "$wait" in ''|*[!0-9.]*) die "等待秒数无效：$wait" ;; esac
    [ -S "$SOCKET" ] || die "套接字不存在：$SOCKET（实例是否已启动？）"
    local pid
    pid=$(read_pid || true)
    alive "$pid" || die "实例 $name 未在运行"
    if command -v python3 >/dev/null; then
        python3 - "$SOCKET" "$req" "$wait" <<'PY'
import select, socket, sys, time
path, req, wait = sys.argv[1], sys.argv[2], float(sys.argv[3])
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
try:
    s.connect(path)
except OSError as e:
    sys.stderr.write("dev-instance: 连接失败：%s\n" % e)
    sys.exit(1)
if req:
    s.sendall(req.encode("utf-8") + b"\n")
buf = b""
end = time.time() + wait
while True:
    left = end - time.time()
    if left <= 0:
        break
    r, _, _ = select.select([s], [], [], left)
    if not r:
        break
    d = s.recv(65536)
    if not d:
        break
    buf += d
    while b"\n" in buf:
        line, buf = buf.split(b"\n", 1)
        sys.stdout.write(line.decode("utf-8", "replace") + "\n")
        sys.stdout.flush()
if buf:
    sys.stdout.write(buf.decode("utf-8", "replace") + "\n")
PY
    elif command -v nc >/dev/null; then
        { [ -n "$req" ] && printf '%s\n' "$req"; sleep "$wait"; } | nc -U "$SOCKET"
    else
        die "需要 python3 或 nc"
    fi
}

cmd_ipc() {
    { [ $# -ge 2 ] && [ $# -le 3 ]; } || { usage; die "ipc 需要 <名称> '<JSON>' [等待秒数]"; }
    [ -n "$2" ] || die "请求为空"
    talk "$1" "$2" "${3:-2}"
}

cmd_events() {
    { [ $# -ge 1 ] && [ $# -le 2 ]; } || { usage; die "events 需要 <名称> [等待秒数]"; }
    talk "$1" "" "${2:-2}"
}

main() {
    local sub=${1:-}
    [ $# -gt 0 ] && shift
    case "$sub" in
        start) cmd_start "$@" ;;
        stop) cmd_stop "$@" ;;
        status) cmd_status "$@" ;;
        path) cmd_path "$@" ;;
        ipc) cmd_ipc "$@" ;;
        events) cmd_events "$@" ;;
        -h|--help|help|'') usage; [ -n "$sub" ] ;;
        *) usage; die "未知子命令：$sub" ;;
    esac
}

main "$@"
