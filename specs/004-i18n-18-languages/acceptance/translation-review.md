# 译文回译抽查（T040、T041）

三名没有参与翻译的 AI 复核员于 2026-12-22 只读复核，18 种语言里除英文外的 17 种各 307 条全部看过（超过计划要求的抽查量）；没有母语者审读，没有在真实通知与菜单栏里看过。

## 结论

- 共 210 条意见：必改 38 条，建议 172 条；全部采纳，已写回 `.ftl`，17 份对照表与 `InfoPlist.strings` 同步更新，`cargo test -p roamkey-i18n` 通过。
- 其中 4 条的建议写法省略了规定术语，被 K08 拦下，由主 Agent 改写：法语 `device-status-waiting-approval`、`toast-device-entered`，意大利语 `takeover-button`、`toast-device-entered`。
- 英文 `fingerprint-explain` 的 “your device” 会让人以为要填本机的指纹（窗口里填的是对方的），改为 “uniquely identifies a computer”。
- 复数分支（含阿拉伯语 6 个、俄语与波兰语 one/few/many/other）没有发现错误。
- 留意：阿拉伯语 `notify-renamed-item` 行首加了 U+200F 固定方向，真实通知里的样子未测。

| 语言 | 必改 | 建议 |
| --- | --- | --- |
| zh-Hans | 0 | 10 |
| zh-Hant | 0 | 6 |
| es | 3 | 13 |
| ar | 0 | 2 |
| id | 2 | 13 |
| pt-BR | 3 | 8 |
| fr | 3 | 17 |
| ja | 2 | 12 |
| ru | 1 | 4 |
| de | 3 | 8 |
| it | 5 | 18 |
| nl | 2 | 5 |
| pl | 1 | 3 |
| tr | 10 | 22 |
| vi | 1 | 14 |
| ko | 2 | 10 |
| hi | 0 | 7 |

## 逐条问题（处理一律为“已改”，改后文字见 `translations/<语言>.tsv`）

| 语言 | 键 | 程度 | 问题 |
| --- | --- | --- | --- |
| zh-Hans | `settings-relaunch-required-title` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| zh-Hans | `settings-relaunch-required-hint` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| zh-Hans | `notify-failed-not-sent` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| zh-Hans | `notify-failed-not-sent-no-name` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| zh-Hans | `notify-failed-moved-away` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hans | `notify-failed-input-changed` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hans | `notify-failed-not-accepted` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hans | `notify-discarded-moved-away` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hans | `notify-discarded-input-changed` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hans | `notify-discarded-not-accepted` | 建议 | 通知里叫“程序”，设置界面和 `peer-receive-files-hint` 里叫“应用”，同一事物两种叫法 |
| zh-Hant | `host-stop` | 建议 | “結束主控端”像是把主控端程序关掉（本表“結束”就是 Quit）；实际是这台电脑不再当主控端 |
| zh-Hant | `settings-relaunch-required-title` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| zh-Hant | `settings-relaunch-required-hint` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| zh-Hant | `device-unreachable` | 建议 | “这台”在全表里固定指本机，这里却指卡片上的那台；直接省掉更清楚 |
| zh-Hant | `notify-failed-not-sent` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| zh-Hant | `notify-failed-not-sent-no-name` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| ja | `authorize-explain` | 必改 | 安全文字指反：“このPC”在全表里固定指本机，这里要授权的是正在尝试连接的那台 |
| ja | `fingerprint-explain` | 必改 | “お使いのPC”就是“你正在用的这台”，而这个窗口填的是对方电脑的指纹，会让人去填本机的 |
| ja | `device-unreachable` | 建议 | “このPC”在全表里固定指本机，这里却指卡片上的那台 |
| ja | `host-connected-count` | 建议 | “接続中”在状态栏里是“正在连接”（`device-status-connecting`＝接続中…），这里要说的是已连接 |
| ja | `settings-relaunch-required-title` | 建议 | 与权限窗口的“再起動”是同一动作却用两个词，且没说重开什么；统一成“再起動”并带上 RoamKey |
| ja | `settings-relaunch-required-hint` | 建议 | 同上 |
| ja | `settings-relaunch` | 建议 | 同上；与 `perm-restart` 按钮逐字一致 |
| ja | `toast-device-entered` | 建议 | 漏了“另一台”，不知道是哪台 PC 的指针 |
| ja | `settings-auto-release-hint` | 建议 | 同一段里同一个东西先叫“カーソル”后叫“ポインタ”；`shortcut-hint` 用“カーソル” |
| ja | `settings-outgoing-title` | 建议 | 没说操作谁，单看标题不明白 |
| ja | `settings-incoming-title` | 建议 | 与上一条成对，说明是谁操作谁 |
| ja | `perm-allowed` | 建议 | 状态与按钮“許可”同形，像是可以点；与“未許可”配对用“許可済み” |
| ja | `notify-failed-not-sent` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| ja | `notify-failed-not-sent-no-name` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| ko | `authorize-explain` | 必改 | 安全文字指反：“이 PC”在全表里固定指本机，这里要授权的是正在尝试连接的那台 |
| ko | `fingerprint-explain` | 必改 | “사용 중인 PC”就是“正在使用的这台”，而这个窗口填的是对方电脑的指纹 |
| ko | `device-unreachable` | 建议 | “이 PC”在全表里固定指本机，这里却指卡片上的那台 |
| ko | `takeover-busy` | 建议 | “넘기다”缺宾语，没说移交的是什么 |
| ko | `follow-host-prompt` | 建议 | 同上 |
| ko | `takeover-host-offline` | 建议 | “연결 해제한 다음”漏了助词；直接引用按钮名更顺 |
| ko | `toast-device-entered` | 建议 | 漏了“另一台”，不知道是哪台 PC 的指针 |
| ko | `choose-host-prompt` | 建议 | “附近”别处都用“주변” |
| ko | `settings-outgoing-title` | 建议 | 没说控制谁 |
| ko | `settings-incoming-title` | 建议 | 与 `settings-emulation-disabled-hint` 的说法一致，说明是谁控制谁 |
| ko | `notify-failed-not-sent` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| ko | `notify-failed-not-sent-no-name` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| vi | `peer-delete-title` | 必改 | 指反：“máy tính này”在全表里指本机，这里要删的是对方；同一行其他项都用“máy tính đó” |
| vi | `fingerprint-explain` | 建议 | “máy tính của bạn”（你的电脑）会让人去填本机的指纹；要填的是对方的 |
| vi | `settings-relaunch-required-hint` | 建议 | “khởi động lại”不带对象通常指重启电脑，也与按钮“Khởi chạy lại”不一致 |
| vi | `device-unreachable` | 建议 | “máy này”在全表里固定指本机，这里却指卡片上的那台 |
| vi | `device-status-waiting-confirm` | 建议 | 没说等谁接受，与“等待你允许”容易混 |
| vi | `host-connected-count` | 建议 | 缺名词，数字单独作主语不自然 |
| vi | `stranger-host-prompt` | 建议 | 漏了 instead（改为）；说明这是换过去 |
| vi | `settings-auto-release-hint` | 建议 | “cho chúng ta biết”（告诉我们）是直译，不知指谁 |
| vi | `settings-release-threshold-hint` | 建议 | 直译，读不出是往哪条边缘推 |
| vi | `peer-require-modifier-hint` | 建议 | “让这条边缘留在本地机器”是直译，看不懂 |
| vi | `peer-address-locked` | 建议 | 提示里用“ghim”（固定），这里用“khóa”（锁），像是地址被锁住 |
| vi | `lock-unlocked-assurance` | 建议 | “读取操作没有继续”含糊；与上一行的“phiên chuyển tiếp”对应 |
| vi | `macos-usage-input-monitoring` | 建议 | 权限名没加引号，与别处不一致（改时要同步 InfoPlist.strings） |
| vi | `notify-failed-not-sent` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| vi | `notify-failed-not-sent-no-name` | 建议 | 看不出“发送文件”的开关在哪台电脑上关了，读起来像对方关的；实际是本机的设置 |
| hi | `fingerprint-explain` | 建议 | “आपके कंप्यूटर”（你的电脑）会让人去填本机的指纹；要填的是对方的 |
| hi | `menu-quit` | 建议 | 紧挨着“विंडो बंद करें”，单独一个“बंद करें”像关闭窗口，实际会退出整个程序 |
| hi | `settings-relaunch-required-title` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| hi | `settings-relaunch-required-hint` | 建议 | 只说“重启”，没说重启什么；它与系统权限一起出现，容易被当成重启电脑 |
| hi | `settings-launch-at-login-hint` | 建议 | 标题用“लॉगिन”，这里用“साइन इन”，同一动作两种叫法 |
| hi | `notify-failed-not-sent` | 建议 | “उस पर फ़ाइलें भेजना बंद है”可读成“那台电脑上关了发送”；实际是本机关了向它发送 |
| hi | `notify-failed-not-sent-no-name` | 建议 | “उस पर फ़ाइलें भेजना बंद है”可读成“那台电脑上关了发送”；实际是本机关了向它发送 |
| id | `peer-delete-title` | 必改 | 指反：“komputer ini”在全表里指本机，这里要删的是对方；同一行其他项都用“komputer itu” |
| id | `settings-auto-release-title` | 必改 | 意思错：“keluar”读成“退出/出去”，看不出是控制别的电脑时的自动释放 |
| id | `fingerprint-explain` | 建议 | “komputer Anda”（你的电脑）会让人去填本机的指纹；要填的是对方的 |
| id | `menu-quit` | 建议 | 紧挨着“Tutup jendela”，单独一个“Tutup”就是“关闭”，会被当成关窗口，实际会退出整个程序 |
| id | `settings-relaunch-required-hint` | 建议 | “mulai ulang”不带对象容易读成重启电脑，也与按钮“Luncurkan ulang”不一致 |
| id | `device-unreachable` | 建议 | 读起来到不了的是中间那台，不是卡片上的这台 |
| id | `device-status-waiting-confirm` | 建议 | 没说等谁确认 |
| id | `toast-device-entered` | 建议 | “电脑进来了”意思不明，进来的是指针 |
| id | `settings-release-threshold-hint` | 建议 | 直译，读不出是往哪条边缘推 |
| id | `peer-require-modifier-hint` | 建议 | “让边缘保持本地”是直译，看不懂 |
| id | `lock-unlocked-assurance` | 建议 | “读取输入没有继续”含糊；与上一行的“sesi penerusan”对应 |
| id | `macos-usage-input-monitoring` | 建议 | 权限名没加引号，与别处不一致（改时要同步 InfoPlist.strings） |
| id | `notify-failed-moved-away` | 建议 | “posisi penjatuhan”不自然（penjatuhan 多指“判处”） |
| id | `notify-discarded-moved-away` | 建议 | “posisi penjatuhan”不自然（penjatuhan 多指“判处”） |
| id | `notify-failed-elevated` | 建议 | 同上 |
| es | `host-approval-explain` | 必改 | 安全文字。“recibirá tu teclado y tu ratón”字面是“会收到你的键盘和鼠标”，没说清对方收到的是你的输入内容，风险说轻了；“lo”前面只有复数标题，没有所指 |
| es | `lock-locked-instructions` | 必改 | 漏了“用这个键盘输入密码”。中文明写，译者说明第 4 节第 8 条列为不能省；法、意、阿都有（英文只是上文暗含，若只以英文为准可降为建议）。另“activarlo”可误读为激活键盘 |
| es | `fingerprint-where` | 必改 | 方向反了：“al que quieres conectarte”是“你要连过去的那台”。这个窗口由“Conexiones entrantes”旁的“Autorizar”打开，加的是要连进来控制本机的电脑 |
| es | `stranger-host-prompt` | 建议 | “en su lugar”像“替它 / 不让它控制，而是加入”，会让人以为加入后就不被控制 |
| es | `device-status-waiting-confirm` | 建议 | 没说等谁确认，和“等你允许”（Esperando tu permiso）对不上 |
| es | `arrange-hint` | 建议 | “escritorio”在电脑界面里首先被理解为系统“桌面” |
| es | `tile-position-right-below` | 建议 | “abajo del”在西班牙不通用，也与 tile-position-below 的“debajo del”不一致 |
| es | `tile-position-left-below` | 建议 | “abajo del”在西班牙不通用，也与 tile-position-below 的“debajo del”不一致 |
| es | `tile-position-right-above` | 建议 | “arriba del”在西班牙不通用，也与 tile-position-above 的“encima del”不一致 |
| es | `tile-position-left-above` | 建议 | “arriba del”在西班牙不通用，也与 tile-position-above 的“encima del”不一致 |
| es | `takeover-host-offline` | 建议 | “desconecta”缺宾语，不知道断开什么；按钮名是“Desconectar” |
| es | `settings-auto-release-hint` | 建议 | “equipos que se liberan solos”是“自己解脱的电脑”，原意是会自己释放指针的电脑 |
| es | `settings-discovery-hint` | 建议 | “cortafuegos”基本只在西班牙用；不分地区宜用 firewall |
| es | `macos-usage-input-monitoring` | 建议 | “把键盘和鼠标发给其他电脑”没说清发的是操作内容。改时 InfoPlist.strings 要同步 |
| es | `notify-paste-ready` | 建议 | “Vuelve a pegar para pegarlos”同词重复，也没说要按快捷键 |
| es | `notify-renamed-head` | 建议 | 单复数两支说法不同，统一 |
| pt-BR | `host-approval-explain` | 必改 | 安全文字。“recebe o teclado e o mouse que você usa”字面是“收到你用的键盘和鼠标”，没说清对方收到的是输入内容；“ele”前面只有复数标题 |
| pt-BR | `lock-locked-instructions` | 必改 | 漏了“用这个键盘输入密码”（理由同西语）。另“ativá-lo”可误读为激活键盘 |
| pt-BR | `fingerprint-where` | 必改 | 方向反了：“ao qual quer se conectar”是“你要连过去的那台”；这里加的是要连进来控制本机的电脑 |
| pt-BR | `stranger-host-prompt` | 建议 | “em vez disso”接在“想控制这台电脑”后面，像是“不让它控制，而是连接它” |
| pt-BR | `device-status-waiting-confirm` | 建议 | 没说等谁确认，和“等你允许”（Aguardando sua permissão）对不上 |
| pt-BR | `settings-auto-release-hint` | 建议 | “computadores que se liberam sozinhos”是“自己解脱的电脑”，原意是会自己释放光标的电脑 |
| pt-BR | `lock-unlocked-instructions` | 建议 | “pela borda”可理解为沿着边缘移动，应是越过边缘 |
| pt-BR | `notify-paste-ready` | 建议 | “Cole novamente para colá-los”同词重复，也没说要按快捷键 |
| pt-BR | `macos-usage-input-monitoring` | 建议 | “capturar o teclado e o mouse”没说清是操作内容；句首缺冠词（别处都是“O RoamKey”）。改时 InfoPlist.strings 要同步 |
| pt-BR | `macos-usage-apple-events` | 建议 | 句首缺冠词，与别处“O RoamKey”不一致。改时 InfoPlist.strings 要同步 |
| pt-BR | `perm-headline-missing` | 建议 | 句首缺冠词，与别处“O RoamKey”不一致 |
| fr | `perm-summary-waiting` | 必改 | “macOS vous laisse seul activer”不通，读作“macOS 丢下你一个人去开启”；“élément pas encore autorisé”是口语省略 |
| fr | `toast-device-entered` | 必改 | “Ordinateur entrant”是“接入的电脑”，会与“Connexions entrantes”混淆；实际是另一台电脑的指针移到了本机 |
| fr | `notify-failed-not-sent` | 必改 | 指反：“cet ordinateur”在其他所有通知里都指“这台电脑”，这里读成“这台电脑没有连接” |
| fr | `host-approval-explain` | 建议 | “il”前面只有复数标题“Nouveaux ordinateurs trouvés”，没有单数先行词，靠列表才猜得出；安全说明应直接写明。“que des”宜为“que les” |
| fr | `device-status-waiting-approval` | 建议 | 没说等谁允许；改成“votre”正好与“En attente de son accord”（等对方）成对 |
| fr | `settings-threshold-off` | 建议 | “Jamais”能懂，但同一位置的数值显示“Désactivé”，两词不一；“Désactivé”9 个字符，在上限 10 以内 |
| fr | `arrange-hint` | 建议 | “sur votre bureau”会被理解为系统“桌面” |
| fr | `takeover-host-offline` | 建议 | “devenez l’ordinateur principal”像叫用户本人变成电脑 |
| fr | `settings-auto-release-title` | 建议 | “Libération automatique sortante”是直译，不知所云 |
| fr | `peer-require-modifier-hint` | 建议 | “Garder ce bord local”是直译，看不懂 |
| fr | `peer-crossing-modifier-hint` | 建议 | “La touche gauche ou la touche droite”会被当成左右方向键 |
| fr | `peer-address-locked` | 建议 | “verrouillée”像地址被锁；peer-address-hint 用的是“fixez” |
| fr | `tile-position-right-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-right-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-left-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-left-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-right` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-left` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| fr | `tile-position-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sous l’ordinateur…”）；“en bas / en haut de l’ordinateur”是“电脑的底部 / 顶部”。西、葡、阿都写了名词 |
| it | `host-approval-explain` | 必改 | 安全文字。漏了“你的”，又没有主语：读者看不出是谁的输入、谁收到 |
| it | `lock-unavailable-instructions` | 必改 | 安全文字。“Sposta il monitor sul Mac”是“把显示器搬到 Mac 上”；应为把显示器的输入切换到 Mac |
| it | `toast-device-entered` | 必改 | “Computer entrato”是“电脑进来了”，不知所云；实际是另一台电脑的指针移到了本机 |
| it | `notify-failed-return-lost` | 必改 | “trascinati di nuovo su questo computer”读作“再次拖到这台电脑”，丢了“拖回”的意思，又与后面的“再拖一次”混在一起 |
| it | `peer-address-locked` | 必改 | “bloccato”会读成“地址被屏蔽”；原意是固定使用这个地址，peer-address-hint 用的是“fissa” |
| it | `home-make-host` | 建议 | “Diventa il computer principale”是叫用户本人变成电脑；应说把这台设为主控端 |
| it | `host-stop` | 建议 | “Non essere più”是直译的命令句，软件里不会这么说 |
| it | `takeover-button` | 建议 | 同 home-make-host；“invece”也别扭 |
| it | `takeover-host-offline` | 建议 | 随上面两条按钮一起改 |
| it | `stranger-host-prompt` | 建议 | “invece”接在“想控制这台电脑”后面，像是“不让它控制，而是加入它”；“a esso”生硬 |
| it | `arrange-hint` | 建议 | “Scrivania”正是意大利语 macOS 里系统“桌面”的名字，会误解 |
| it | `settings-relaunch` | 建议 | 标题和说明都用“Riavvio / riavvia”，按钮却是“Riapri”，对不上 |
| it | `settings-auto-release-title` | 建议 | “Rilascio automatico in uscita”是直译，不知所云 |
| it | `peer-require-modifier-hint` | 建议 | “Mantieni questo bordo locale”是直译，看不懂 |
| it | `peer-crossing-modifier-hint` | 建议 | “Il tasto sinistro o quello destro”首先被理解为鼠标左右键 |
| it | `tile-position-right-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-right-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-left-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-left-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-right` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-left` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-below` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| it | `tile-position-above` | 建议 | 光有数字没有名词，屏幕朗读时听不懂是“几格”（“2 sotto il computer…”）；西、葡、阿都写了名词 |
| ar | `stranger-host-prompt` | 建议 | “بدلًا من ذلك”接在“想控制这台电脑”后面，像是“不让它控制，而是加入它” |
| ar | `notify-renamed-item` | 建议 | 整行只有变量和箭头。变量外有隔离符，系统判断段落方向时会跳过，可能按从左往右排，箭头就变成“新名 → 旧名”的样子。行首加不可见的 U+200F 可固定方向（建议译文里已含该字符）；要在通知里实际看一次 |
| de | `peer-delete-title` | 必改 | 指反：删的是对方那台，却写成“移除这台电脑”，和全文表示本机的 „dieser Computer“ 相同 |
| de | `settings-discovery-hint` | 必改 | 意思错：原文是“有多个网络连接的电脑”，译成了“有多个连接的网络” |
| de | `fingerprint-explain` | 必改 | 这个窗口填的是对方电脑的指纹（在“别的电脑控制这台”一组里打开，或在授权陌生电脑后自动带出对方指纹），写成“你的电脑”会让人去填本机指纹 |
| de | `takeover-button` | 建议 | “改为成为主控端”没说谁来当；译者的担心成立。用 „Selbst“ 点明是本机，还更短 |
| de | `stranger-host-prompt` | 建议 | 紧接“想控制这台电脑”，„Stattdessen verbinden“ 容易读成“不让它控制，改为连接”，也没说连接谁 |
| de | `device-status-waiting-approval` | 建议 | 漏了“你”，与 device-status-waiting-confirm（等对方确认）分不清该谁操作。25 字符，上限 27 |
| de | `settings-relaunch-required-hint` | 建议 | 直接说“辅助功能已授予”，缺“权限”二字，与 settings-grant-hint 不一致 |
| de | `notify-paste-ready` | 建议 | “zum Einfügen”一句里重复两遍 |
| de | `notify-discarded-moved-away` | 建议 | 只有 [1] 分支：末句缺宾语，“请再拖”没说拖什么、拖到哪；其他分支不变 |
| de | `notify-discarded-input-changed` | 建议 | 同上，只改 [1] 分支 |
| de | `settings-local-unsupported` | 建议 | 电脑名没加引号，与其他句子不一致 |
| nl | `peer-delete-title` | 必改 | 指反：删的是对方那台，却写成“移除这台电脑” |
| nl | `fingerprint-explain` | 必改 | 这个窗口填的是对方电脑的指纹（在“别的电脑控制这台”一组里打开，或在授权陌生电脑后自动带出对方指纹），写成“你的电脑”会让人去填本机指纹 |
| nl | `stranger-host-prompt` | 建议 | “In plaats daarvan”会读成“不让它控制，改为连接”，也没说连接谁 |
| nl | `takeover-button` | 建议 | 与德语同一问题：没说由哪台来当；“Zelf”更清楚也更短 |
| nl | `menu-quit` | 建议 | 能懂，macOS 的荷兰语菜单也用 “Stop”。但同一菜单的 “Venster sluiten” 和 tray-quit 都是不定式，单独一个 “Stop” 还像“停止共享”；统一为不定式 |
| nl | `peer-require-modifier-hint` | 建议 | “wordt ingedrukt”是“按一下”，原意是“按住”；“op deze schermrand”像停在边缘上 |
| nl | `settings-local-unsupported` | 建议 | 电脑名没加引号，与其他句子不一致 |
| ru | `fingerprint-explain` | 必改 | 这个窗口填的是对方电脑的指纹（在“别的电脑控制这台”一组里打开，或在授权陌生电脑后自动带出对方指纹），写成“你的电脑”会让人去填本机指纹 |
| ru | `arrange-hint` | 建议 | “чтобы они располагались как у вас на столе”生硬，比较从句前也缺逗号 |
| ru | `settings-auto-release-hint` | 建议 | 一段里先说 указатель，后说 курсор，像两样东西；统一为 указатель |
| ru | `peer-send-clipboard-back-title` | 建议 | 准确，但“обратно на тот компьютер”啰嗦；去掉 обратно 更自然也更短 |
| ru | `peer-send-clipboard-back-hint` | 建议 | “его входящему соединению”里的 его 不知指文字还是电脑 |
| pl | `fingerprint-explain` | 必改 | 这个窗口填的是对方电脑的指纹（在“别的电脑控制这台”一组里打开，或在授权陌生电脑后自动带出对方指纹），写成“你的电脑”会让人去填本机指纹 |
| pl | `fingerprint-where` | 建议 | “komputer, który chcesz połączyć”缺少“与谁连接”，不自然 |
| pl | `settings-auto-release-hint` | 建议 | 一段里先说 wskaźnik，后说 kursor，像两样东西；统一为 wskaźnik |
| pl | `perm-restart-explain` | 建议 | “aby zacząć korzystać”缺宾语，句子不完整 |
| tr | `lock-unavailable-instructions` | 必改 | 安全文字：“donanım giriş anahtarı”会被读成“硬件登录密钥”（安全密钥），原意是硬件键鼠切换器 |
| tr | `lock-unlocked-assurance` | 必改 | 安全文字：回译是“之前的读取没有自行继续”，看不出说的是转发键鼠 |
| tr | `fingerprint-explain` | 必改 | 这个窗口填的是对方电脑的指纹（在“别的电脑控制这台”一组里打开，或在授权陌生电脑后自动带出对方指纹），写成“你的电脑”会让人去填本机指纹 |
| tr | `peer-delete-title` | 必改 | 指反：删的是对方那台，却写成“删除这台电脑” |
| tr | `takeover-button` | 必改 | 没有宾语：“改为设成主控端”，不知道把哪台设成主控端 |
| tr | `settings-suppressed-apps` | 必改 | 意思错：“被阻止的应用”，会让人以为应用不能运行；实际只是不共享它的剪贴板 |
| tr | `privacy-empty` | 必改 | 同上，“engellenen”是“被阻止的” |
| tr | `privacy-add-button` | 必改 | 同上，“阻止名单” |
| tr | `privacy-pick-hint` | 必改 | 同上，读作“选择一个正在运行的应用来阻止” |
| tr | `privacy-remove-tooltip` | 必改 | 同上，“从阻止名单移除” |
| tr | `stranger-host-prompt` | 建议 | “Bunun yerine”（代替这个）不知代替什么 |
| tr | `takeover-busy` | 建议 | “ana bilgisayar kontrolü”连读成“主控端的控制”；交出的是角色，不是控制 |
| tr | `follow-host-prompt` | 建议 | 同上 |
| tr | `takeover-host-offline` | 建议 | “bunu”（把它）前面刚说的是主控端，可能误会；写明“这台电脑” |
| tr | `settings-auto-release-title` | 建议 | “传出的自动释放”是逐字直译，看不懂 |
| tr | `settings-auto-release-hint` | 建议 | “imlecin kendi kenarına”读成“光标自己的边缘”；第一句没有谓语 |
| tr | `settings-release-threshold-hint` | 建议 | “在进入边缘之外推向屏幕边缘”，两个边缘叠在一起难懂 |
| tr | `peer-require-modifier-hint` | 建议 | “bu kenarı yerel tut”是逐字直译，看不出是说指针不过去 |
| tr | `peer-crossing-modifier-title` | 建议 | 三个名词硬叠在一起，不自然 |
| tr | `peer-address-locked` | 建议 | “已锁定”，与 peer-address-hint 用的 “sabitleyin”（固定）对不上 |
| tr | `perm-input-monitoring-hint` | 建议 | “这台 Mac 的键盘和您的鼠标”所属不一致，后半句主语不明 |
| tr | `settings-mac-unlocked` | 建议 | 读成“请您穿过屏幕边缘”；与 lock-unlocked-instructions 统一为移动指针 |
| tr | `lock-locked-instructions` | 建议 | “如果窗口仍说锁定的”不通顺，改为引用窗口标题 “Mac kilitli”，其余不变 |
| tr | `lock-unavailable-title` | 建议 | “Mac 状态不可用”像功能不能用 |
| tr | `home-hint` | 建议 | “拥有键盘和鼠标的电脑”，不如“接着键盘鼠标”清楚 |
| tr | `settings-source-title` | 建议 | 只有“来源”，看不出是源代码 |
| tr | `shortcut-click-to-set` | 建议 | 这是对用户的提示，不是按钮动作，应与全文一样用 siz |
| tr | `shortcut-press` | 建议 | 同上 |
| tr | `settings-local-unsupported` | 建议 | 电脑名没加引号，读起来像人名 |
| tr | `macos-usage-input-monitoring` | 建议 | 权限名没加引号，与 perm-restart-explain 不一致；改时 InfoPlist.strings 要同步 |
| tr | `notify-failed-contains-link` | 建议 | “kopyala ve yapıştır kullanın”不合语法习惯 |
| tr | `notify-failed-return-lost` | 建议 | 同上 |
