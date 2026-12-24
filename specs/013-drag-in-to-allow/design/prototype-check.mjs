// 原型核对脚本：用无头浏览器真实的鼠标与键盘事件操作 prototype.html。
import { createRequire } from 'module';
// 用法：node prototype-check.mjs <含 playwright-core 的目录> <prototype.html 的绝对路径> <截图输出目录> [无头浏览器可执行文件]
const [,, pwDir, htmlPath, outDir] = process.argv;
const require = createRequire(import.meta.url);
const { chromium } = require(pwDir + '/node_modules/playwright-core');
const browser = await chromium.launch({ headless: true, executablePath: process.argv[5] || undefined });
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
const errors = [];
page.on('pageerror', e => errors.push(String(e)));
page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
await page.goto('file://' + htmlPath);
const results = [];
const check = (name, ok, detail) => { results.push({ name, ok: !!ok, detail }); console.log((ok ? 'PASS ' : 'FAIL ') + name + (detail ? '  ' + JSON.stringify(detail) : '')); };
const st = () => page.evaluate(() => window.__proto());
const cellPoint = async (x, y, fx = 0.5, fy = 0.5) => page.evaluate(([x, y, fx, fy]) => {
  const s = window.__proto(), r = document.getElementById('canvas').getBoundingClientRect();
  return { x: r.left + s.view.tx + s.view.s * (x * s.pitch[0] + s.size[0] * fx), y: r.top + s.view.ty + s.view.s * (y * s.pitch[1] + s.size[1] * fy) };
}, [x, y, fx, fy]);
const mid = async sel => { const b = await page.locator(sel).boundingBox(); return { x: b.x + b.width / 2 - 20, y: b.y + b.height / 2 }; };
const tile = (s, id) => s.tiles.find(t => t.id === id);
async function dragStart(sel, to) { const a = await mid(sel); await page.mouse.move(a.x, a.y); await page.mouse.down(); await page.mouse.move(a.x + 12, a.y - 12, { steps: 3 }); await page.mouse.move(to.x, to.y, { steps: 14 }); }
const shot = n => page.screenshot({ path: `${outDir}/${n}.png` });
const reset = () => page.click('#pReset');
const card = id => `#cards .card[data-id="${id}"]`;

// A 初始画面
let s = await st();
const hostText = await page.locator('#hostWin').innerText();
check('A1 下方有两张待接入卡片，排列里没有它们', s.pending.join() === 'display,imac' && !tile(s, 'display') && !tile(s, 'imac'), s.pending);
check('A2 主控窗口里没有“允许”“忽略”按钮，也没有“等待你允许”', !/允许|忽略/.test(hostText) && (await page.locator('#hostWin button').allInnerTexts()).every(t => !/允许|忽略/.test(t)));
check('A3 “待接入的电脑”标题下面没有说明文字，直接是卡片', hostText.includes('待接入的电脑') && !hostText.includes('只接入你认得的电脑') && !hostText.includes('就可以接入') && (await page.locator('#secJoin p').count()) === 0 && (await page.evaluate(() => document.querySelector('#secJoin h3').nextElementSibling.id)) === 'cards');
check('A4 对方电脑提示在主控端上拖进排列', (await page.locator('#peerTip').innerText()) === '请在“sample-design-studio”上把这台电脑拖进排列里');
const look = await page.evaluate(() => {
  const c = document.querySelector('#cards .card[data-id="display"]'), t = document.querySelector('#world .tile[data-id="office"]');
  const cs = getComputedStyle(c), ts = getComputedStyle(t), wp = c.querySelector('.wp'), s = window.__proto();
  return {
    card: [c.offsetWidth, c.offsetHeight], tile: [t.offsetWidth, t.offsetHeight], size: s.size,
    radius: [cs.borderRadius, ts.borderRadius], wallpaper: wp ? getComputedStyle(wp).backgroundImage.slice(0, 24) : '',
    status: c.querySelector('.st') ? c.querySelector('.st').textContent : '', name: c.querySelector('.name').textContent,
    sub: c.querySelector('.sub').textContent, bg: cs.backgroundColor,
  };
});
check('A5 卡片与面板上的方块同样大小、同样圆角', look.card.join() === look.tile.join() && look.card.join() === look.size.join() && look.radius[0] === look.radius[1], look);
check('A6 卡片用壁纸做底，上面是名字、系统与地址，角上写“待接入”；不是白色长条', look.wallpaper.startsWith('url("data:image/svg') && look.status === '待接入' && look.name === 'sample-studio-display-pc' && look.sub === 'Windows · 192.0.2.63' && !/255, 255, 255/.test(look.bg), look);
check('A7 界面上没有“等待对方确认”', !(await page.locator('body').innerText()).includes('等待对方确认') && (await page.locator('#secWait').count()) === 0);

// L 引导动画
const ghostBox = () => page.evaluate(() => { const g = document.getElementById('guide'); if (!g.classList.contains('on')) return null; const r = g.getBoundingClientRect(); return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2), o: +getComputedStyle(g).opacity }; });
const idle = JSON.stringify({ t: s.tiles, p: s.pending });
await page.waitForFunction(() => window.__proto().guide.playing, null, { timeout: 3000 });
s = await st();
check('L1 有卡片且没人在拖时自动播放引导动画，面板上的虚线框标出自动位置（主控端左边）', s.guide.playing && s.guide.hint === '-1,0' && !s.dragging, s.guide);
await page.waitForTimeout(500);
const g1 = await ghostBox();
await page.waitForTimeout(900);
const g2 = await ghostBox();
const dst = await cellPoint(-1, 0);
check('L2 卡片的半透明影像带着指针，从卡片向面板上的虚线框移动', g1 && g2 && g2.y < g1.y - 40 && g1.o > 0.5 && g1.o < 1 && (await page.locator('#guide svg').count()) === 1 && Math.hypot(g2.x - dst.x, g2.y - dst.y) < Math.hypot(g1.x - dst.x, g1.y - dst.y), { g1, g2, dst });
await shot('proto-07-guide');
await page.waitForTimeout(400);
const g3 = await ghostBox();
check('L3 影像停在虚线框的位置', g3 && Math.hypot(g3.x - dst.x, g3.y - dst.y) < 6, { g3, dst });
s = await st();
check('L4 动画不接入任何电脑，也不改变排列', JSON.stringify({ t: s.tiles, p: s.pending }) === idle);
await page.waitForFunction(() => !window.__proto().guide.playing, null, { timeout: 9000 });
const played = await page.evaluate(() => performance.now());
s = await st();
check('L5 播 3 轮（约 7 秒）后自己停下，影像与虚线框都撤掉', !s.guide.playing && s.guide.hint === null && (await ghostBox()) === null && played > 7000 && played < 9500, { ms: Math.round(played) });
await page.waitForTimeout(300);
await shot('proto-01-initial');
const hov = await mid(card('imac'));
await page.mouse.move(hov.x, hov.y);
await page.waitForTimeout(1300);
s = await st();
check('L6 指针停在卡片上没有拖：再播一遍', s.guide.playing && s.guide.hint === '-1,0', s.guide);
await page.mouse.down();
s = await st();
check('L7 一按下卡片，动画立刻消失', !s.guide.playing && s.guide.hint === null && (await ghostBox()) === null, s.guide);
await page.mouse.up();
await page.mouse.move(5, 5);

// B 拖到主控端左边
await dragStart(card('display'), await cellPoint(-1, 0));
s = await st();
check('B1 拖到排列上时出现虚线框，落点是主控端左边', s.dragging && s.slot && s.slot.cell === '-1,0' && s.slot.kind === 'free', s.slot);
check('B2 松手之前没有接入', s.pending.includes('display') && !tile(s, 'display'));
await page.waitForTimeout(250);
const fly = await page.evaluate(() => { const f = document.querySelector('.flying'), r = f.getBoundingClientRect(), s = window.__proto(); return { w: Math.round(r.width), h: Math.round(r.height), want: [Math.round(s.size[0] * s.view.s), Math.round(s.size[1] * s.view.s)], wp: !!f.querySelector('.wp') }; });
check('B6 拖动中的影像也是带壁纸的方块，在面板上与面板方块一样大', fly.wp && Math.abs(fly.w - fly.want[0]) <= 2 && Math.abs(fly.h - fly.want[1]) <= 2, fly);
await shot('proto-02-dragging');
await page.mouse.up();
s = await st();
check('B3 松手即接入，落在虚线框的位置，状态为连接中', tile(s, 'display') && tile(s, 'display').x === -1 && tile(s, 'display').y === 0 && tile(s, 'display').status === 'connecting' && !s.pending.includes('display'), tile(s, 'display'));
await page.waitForTimeout(1400);
s = await st();
check('B4 随后显示已连接；对方电脑显示已连接到主控端', tile(s, 'display').status === 'connected' && (await page.locator('#peerState').innerText()) === '已连接到主控端');
check('B5 另一张卡片不受影响', s.pending.join() === 'imac');
const hov2 = await mid(card('imac'));
await page.mouse.move(hov2.x, hov2.y);
await page.waitForTimeout(1300);
s = await st();
check('L8 成功拖入过一台之后，不再自动播放引导动画', s.guide.taught && !s.guide.playing && (await ghostBox()) === null, s.guide);
await page.mouse.move(5, 5);
await shot('proto-03-admitted');

// C 面板外松手
let before = JSON.stringify((await st()).tiles);
await dragStart(card('imac'), await mid('#count'));
s = await st();
check('C1 拖到面板外时没有虚线框', s.dragging && s.slot === null);
await page.mouse.up();
await page.waitForTimeout(300);
s = await st();
check('C2 面板外松手：卡片还在，排列没有变化', s.pending.join() === 'imac' && JSON.stringify(s.tiles) === before && !s.dragging);
check('C3 提示没有接入', (await page.locator('#toast').innerText()).includes('没有接入'));

// D 拖动中按 Esc
await dragStart(card('imac'), await cellPoint(0, 1));
s = await st();
const hadSlot = !!s.slot;
await page.keyboard.press('Escape');
s = await st();
check('D1 已出现虚线框时按 Esc：拖动取消，没有接入', hadSlot && !s.dragging && s.slot === null && s.pending.join() === 'imac' && JSON.stringify(s.tiles) === before);
await page.mouse.up();
s = await st();
check('D2 取消后再松手也不会接入', s.pending.join() === 'imac' && JSON.stringify(s.tiles) === before);
await page.waitForTimeout(2900);
check('D3 取消后没有残留的拖动影像', (await page.locator('.flying').count()) === 0);

// E 插到主控端与另一台之间
await dragStart(card('imac'), await cellPoint(0, 0, 1.04, 0.5));
s = await st();
check('E1 拖到两台共用的边附近：虚线框标出插入位置', s.slot && s.slot.kind === 'insert' && s.slot.cell === '1,0', s.slot);
await page.waitForTimeout(250);
await shot('proto-04-insert');
await page.mouse.up();
s = await st();
check('E2 松手后排进两台之间，原来那台让出一格且仍连着', tile(s, 'imac').x === 1 && tile(s, 'imac').y === 0 && tile(s, 'office').x === 2 && tile(s, 'office').status === 'connected' && tile(s, 'host').x === 0, s.tiles);
await page.waitForTimeout(1300);
await shot('proto-05-inserted');

// F 松在已有电脑的方块正中
await reset();
await dragStart(card('display'), await cellPoint(1, 0));
s = await st();
check('F1 松在已有方块正中：落点是最近的空位，不是那台的格子', s.slot && s.slot.kind === 'free' && s.slot.cell !== '1,0', s.slot);
const target = s.slot.cell;
await page.mouse.up();
s = await st();
check('F2 那台电脑位置不变、连接不断；新电脑落在虚线框的格子', tile(s, 'office').x === 1 && tile(s, 'office').y === 0 && tile(s, 'office').status === 'connected' && `${tile(s, 'display').x},${tile(s, 'display').y}` === target, s.tiles);

// G 关闭卡片与“发现”
await page.click(card('imac') + ' .x');
s = await st();
check('G1 点关闭：卡片消失，没有接入', !s.pending.includes('imac') && s.dismissed.includes('imac') && !tile(s, 'imac'));
await page.click('#discover');
await page.waitForTimeout(1900);
s = await st();
check('G2 点“发现”后卡片回来，结果文字是拖入的说法', s.pending.includes('imac') && (await page.locator('#found').innerText()) === '找到 1 台新电脑，拖到排列里即可接入');

// H 不用拖：右键菜单与键盘
await reset();
await page.click(card('display'), { button: 'right' });
const items = await page.locator('#menu.on button').allInnerTexts();
check('H1 卡片右键菜单有“接入”“不接入”', items.join() === '接入,不接入', items);
await shot('proto-06-menu');
await page.click('#menu button:has-text("接入") >> nth=0');
s = await st();
check('H2 菜单“接入”：落在主控端旁边的自动位置（左边）', tile(s, 'display') && tile(s, 'display').x === -1 && tile(s, 'display').y === 0, tile(s, 'display'));
await page.focus(card('imac'));
await page.keyboard.press('Enter');
const focused = await page.evaluate(() => document.activeElement && document.activeElement.textContent);
await page.keyboard.press('Enter');
s = await st();
check('H3 只用键盘：选中卡片按回车打开菜单，再按回车接入', focused === '接入' && tile(s, 'imac') && tile(s, 'imac').x === 0 && tile(s, 'imac').y === 1, { focused, t: tile(s, 'imac') });

// J 拖错了：在排列里移除
await page.click('#world .tile[data-id="display"]', { button: 'right' });
await page.click('#menu button:has-text("移除")');
s = await st();
check('J1 在排列里移除：方块消失，不再出现在下方，直到点“发现”', !tile(s, 'display') && !s.pending.includes('display') && s.dismissed.includes('display'));

// K 已在排列里的方块仍可拖动换位置
await reset();
const o = await cellPoint(1, 0), l = await cellPoint(-1, 0);
await page.mouse.move(o.x, o.y); await page.mouse.down(); await page.mouse.move(o.x - 20, o.y, { steps: 3 }); await page.mouse.move(l.x, l.y, { steps: 12 }); await page.mouse.up();
s = await st();
check('K1 已在排列里的电脑照常可以拖到另一边', tile(s, 'office').x === -1 && tile(s, 'office').y === 0, tile(s, 'office'));

// M 系统要求减少动态效果
await page.emulateMedia({ reducedMotion: 'reduce' });
await page.reload();
await page.waitForTimeout(1500);
s = await st();
check('M1 系统关闭动画时不播放移动的影像', s.guide.reduced && !s.guide.playing && (await ghostBox()) === null, s.guide);
const hov3 = await mid(card('display'));
await page.mouse.move(hov3.x, hov3.y);
await page.waitForTimeout(300);
s = await st();
check('M2 这时指针停在卡片上，只显示虚线框作为静态提示', s.guide.hint === '-1,0' && !s.guide.playing && (await ghostBox()) === null, s.guide);
await page.mouse.move(5, 5);
await page.emulateMedia({ reducedMotion: 'no-preference' });

check('Z 页面没有脚本错误', errors.length === 0, errors);
await browser.close();
const failed = results.filter(r => !r.ok);
console.log(`\n${results.length - failed.length}/${results.length} 通过`);
process.exit(failed.length ? 1 : 0);
