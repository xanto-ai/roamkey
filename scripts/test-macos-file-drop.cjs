// 在隔离的 Electron 输入框验证 macOS 原生投递。只接收临时文件，不访问网络。
const { app, BrowserWindow, screen } = require("electron");
const { spawn } = require("node:child_process");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { setTimeout: pause } = require("node:timers/promises");

const root = fs.mkdtempSync(path.join(os.tmpdir(), "mousehop-drop-"));
const stage = path.join(root, "Library/Caches/Mousehop/drops/.mousehop-input");
const exe = path.resolve(process.argv[2] || "target/debug/mousehop");
app.setPath("userData", root);
app.dock.hide();

async function checkDrop() {
    fs.mkdirSync(stage, {recursive:true});
    fs.writeFileSync(path.join(stage, "测试.txt"), "本地附件");
    const win = new BrowserWindow({
        width: 240, height: 90, frame: false, show: false, focusable: false,
        alwaysOnTop: true, skipTaskbar: true, opacity: 0.06,
        webPreferences: {backgroundThrottling: false, partition: "drop-test"},
    });
    const html = `<meta charset="utf-8"><body style="margin:0">
        <div style="width:240px;height:90px" contenteditable="true">附件测试</div>
        <script>
        const drops = [];
        for (const type of ["dragenter","dragover","drop"]) {
            document.querySelector("div").addEventListener(type, e => {
                e.preventDefault();
                e.dataTransfer.dropEffect = "copy";
                if (type === "drop") {
                    for (const f of e.dataTransfer.files) {
                        const x = e.clientX;
                        f.text().then(text => drops.push([x, f.name, text]));
                    }
                }
            });
        }
        </script>`;
    await win.loadURL("data:text/html;charset=utf-8," + encodeURIComponent(html));
    const p = screen.getCursorScreenPoint();
    const a = screen.getDisplayNearestPoint(p).workArea;
    const left = Math.max(a.x, Math.min(p.x - 120, a.x + a.width - 240));
    const top = Math.max(a.y, Math.min(p.y - 45, a.y + a.height - 90));
    win.setPosition(left, top);
    win.showInactive();
    await pause(120);
    const x = p.x + (p.x - left < 120 ? 80 : -80);
    const y = top + 45;
    const id = win.getMediaSourceId().split(":")[1];
    assert(Number(id) > 0);
    async function send(window, ...args) {
        return new Promise((resolve, reject) => {
            const child = spawn(exe, ["--mousehop-native-drop", stage, String(x), String(y),
                String(process.pid), window, ...args], {env: {...process.env, HOME:root}, timeout: 7000});
            child.on("error", reject);
            child.on("exit", resolve);
        });
    }
    assert.equal(await send("0"), 4, "窗口已换时必须取消");
    assert.equal(await send(id, "4294967295"), 6, "发生新操作时必须取消");
    assert.deepEqual(await win.webContents.executeJavaScript("drops"), []);
    assert.equal(await send(id), 0, "仅移动光标应继续投递");
    await pause(250);
    const drops = await win.webContents.executeJavaScript("drops");
    assert.deepEqual(drops, [[x - left, "测试.txt", "本地附件"]]);
    console.log("原落点收到一份完整附件，窗口变化和新操作均已拦截");
}

app.whenReady().then(checkDrop).then(() => app.exit(0), e => {
    console.error(e);
    app.exit(1);
});
app.on("quit", () => fs.rmSync(root, {recursive:true, force:true}));
