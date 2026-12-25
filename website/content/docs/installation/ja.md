---
title: macOS・Windows・LinuxにRoamKeyをインストールしてアップグレードする
description: macOSとWindowsのインストーラーやLinuxでのインストール、権限とファイアウォールの設定、ログイン時の起動、以前のバージョンからのアップグレードを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: インストールとアップグレードについてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

macOSまたはWindows用のインストーラーを[ダウンロードページ](/download/)から入手して実行します。Linux用のパッケージはまだないため、RoamKeyはソースからビルドします。RoamKeyは自動では更新されません。アップグレードするには、RoamKeyを終了し、古いバージョンの上に新しいバージョンをインストールします。これをすべてのPCで行ってください。設定、接続、承認は保たれます。

## macOS

1. `.dmg`をダウンロードします。Apple siliconとmacOS 15以降が必要です。Intel Macでは、[ソースからビルド](/docs/building-from-source/)してください。
2. `.dmg`を開き、`RoamKey.app`を`Applications`にドラッグします。
3. アプリを起動します。リリース版はDeveloper IDで署名され、Appleによる公証を受けているため、macOSは、未確認の開発元のアプリに出す警告なしでアプリを開きます。
4. RoamKeyが必要とするシステムの権限を許可します。「アクセシビリティ」がまだ許可されていないときは、**RoamKeyのセットアップ**ウインドウが開きます。「アクセシビリティ」と「入力監視」が現在の状態とともに一覧表示され、それぞれに**設定を開く**ボタンがあり、システム設定の該当する画面へ移動します。ウインドウは自動で更新され、すべてが許可されると、RoamKeyは自動で再起動します。

![Macのセットアップウインドウ。RoamKeyが求める二つの権限「アクセシビリティ」と「入力監視」が、どちらもまだ許可されていません](/media/window-permissions.en.webp)

権限について。

- 「アクセシビリティ」がオンなのに、約10秒たっても「入力監視」が「未許可」と表示される場合は、ウインドウに**RoamKeyを再起動**ボタンが表示されます。RoamKeyの動作には「アクセシビリティ」だけで十分です。
- ウインドウを途中で閉じてもかまいません。次の起動時にもう一度確認し、「アクセシビリティ」がまだないあいだは、ウインドウをまた表示します。
- 別のPCでコピーしたファイルを初めてFinderにペーストするとき、RoamKeyによるFinderの制御を許可するかどうかも、macOSが尋ねます。[ファイルのコピーとドラッグ](/docs/copying-files/#copy-and-paste)を参照してください。
- `.app`バンドルから実行しない開発用ビルドでは、自動で再起動する代わりに、いったん終了してからもう一度開くよう案内されます。

インストールしたアプリはメニューバーのアプリとして動作し、Dockにアイコンを表示し続けません。RoamKeyのウインドウを開くときや終了するときは、メニューバーの項目を使います。

### スクリーンセーバーとロックされたMac

このMacがほかのPCを操作している間、RoamKeyは、macOSが無操作でスクリーンセーバーを始めたり、ディスプレイをオフにしたりしないようにします。カーソルがこのMacに戻ると、これは終わります。

操作していた相手のPCがスリープしたり切断されたりしたあとに、それでもMacがロックされた場合、RoamKeyは入力の読み取りを解放し、確認された復旧の状態を、その相手のPCに表示します。Macに物理的につないだキーボードを使ってください。Shiftは、害のない復帰用のキーです。そのあと状態を待ち、相手のPCが**ロック中**と表示している間だけ、Macのパスワードを入力してください。このダイアログにはパスワードの入力欄がなく、RoamKeyがパスワードを読み取ったり送信したりすることはありません。状態が**確認できません**に変わった場合は、代わりにモニターをMacに切り替えるか、Touch ID、Apple Watch、ハードウェアの入力切り替えスイッチを使ってください。

## Windows

1. `-setup.exe`をダウンロードして実行します。64ビット版Windows 10以降が必要で、現在のユーザー向けに`%LOCALAPPDATA%\Programs\RoamKey`へインストールされ、管理者権限は不要です。
2. インストーラーの最後のページ、またはスタートメニューからRoamKeyを起動します。

新しいインストーラーを実行すると、インストール済みのバージョンが置き換えられ、その前にRoamKeyが終了されます。アンインストールしても、設定は残ります。

**通知領域。** RoamKeyのウインドウを閉じても、RoamKeyは終了しません。通知領域（「システムトレイ」）に隠れ、入力の共有を続けます。

- トレイのアイコンを左クリックすると、RoamKeyのウインドウを表示または非表示にします。
- 右クリックすると、**RoamKeyを開く**と**RoamKeyを終了**が表示されます。入力の共有を止められるのは、このメニューから終了することだけです。
- Windows 11では、新しいトレイのアイコンは、既定でオーバーフローのポップアップ（`^`の山形）に入ります。表示したままにするには、RoamKeyのアイコンをポップアップからタスクバーへドラッグします。または、設定 → 個人用設定 → タスクバー → その他のシステムトレイアイコンで見つけます。

**Windowsファイアウォール。** RoamKeyの起動時に、このプログラムに対するファイアウォールの規則がまだない場合は、管理者の確認を一度だけ求め、`roamkey.exe`のTCPとUDPを許可する受信規則を追加します。断った場合、RoamKeyは再び尋ねません。あとから規則を追加するには、管理者として開いたプロンプトで`roamkey firewall`を実行します。`roamkey firewall --remove`は規則を削除し、`--dry-run`はコマンドを表示します。

**Windowsと一緒に起動。** RoamKeyは、サインインしたときに起動するよう自分で登録するため、手動で設定することはありません。[ログイン時に開く](#launch-at-login)を参照してください。

## Linux

RoamKeyは、ディストリビューションのリポジトリ（Arch、Fedora、nixpkgs）にまだパッケージ化されていません。ソースからビルドするか、[flakeのREADME](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md)で説明しているNix flakeを使ってください。手順は[ソースからRoamKeyをビルドする](/docs/building-from-source/)にあります。

ビルドしたあと、下の任意のコマンドで、プログラム、アプリのアイコン、デスクトップエントリ、firewalld用の規則をインストールできます。この規則の対象はUDPだけです。長いテキストのためには、同じ番号のポートをTCPでも自分で許可してください。

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## ログイン時に開く

RoamKeyは、サインインしたときにバックグラウンドで起動するため、操作されるだけのPCは、再起動したあとも、誰もアプリを開かずに使える状態になります。`--hidden`付きで起動するので、メインウインドウは出さず、メニューバーまたはトレイのアイコンだけが表示されます。macOSでは、システムの権限が足りないときは、**RoamKeyのセットアップ**ウインドウが引き続き表示されます。

既定ではオンです。オフにするには、設定ウインドウの一般セクションにある**ログイン時に開く**を使うか、`config.toml`で`launch_at_login = false`にします。バックグラウンドサービスは、起動のたびにログイン項目を、設定と現在のプログラムのパスと照らし合わせ、アプリが移動されていれば項目を修正します。

![設定ウインドウの「一般」グループ。言語、ホスト名とポート、証明書のフィンガープリント、「ログイン時に開く」が並んでいます](/media/window-general.en.webp)

| OS | ログイン項目の場所 |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`。`.app`バンドルを`/usr/bin/open -g -a <bundle> --args --hidden`で開きます |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`の下の値`RoamKey`。`"<path>\roamkey.exe" --hidden`を実行します |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop`（既定は`~/.config/autostart/`）。`roamkey --hidden`を実行します |

制限事項：

- Flatpak版は、サンドボックスが設定ディレクトリとプログラムのパスをデスクトップから隠すため、ログイン時の起動を自分では登録しません。必要な場合は、お使いのデスクトップ環境の自動起動の設定を使ってください。
- `config.toml`で手動で`launch_at_login`を`false`にした場合、ログイン項目が削除されるのは、次にRoamKeyを起動したときです。設定ウインドウのスイッチは、すぐに反映されます。
- Windowsで、プログラムのパスに非ASCII文字（たとえば中国語のユーザー名）が含まれる場合、RoamKeyは`reg`と`netsh`の出力を確実には読み取れません。その場合、起動のたびにログイン項目を書き直し、規則が存在していても、一度きりのファイアウォールの確認が再び表示されることがあります。それでも、すべての機能は引き続き動作します。
- ソースのチェックアウトから実行したビルド（`target`ディレクトリの下にあるプログラムのパス、またはmacOSでは`.app`バンドルの外のどこでも）は、登録されません。

`--hidden`は、どの起動でも使えます（`roamkey --hidden`）。環境変数`ROAMKEY_HIDDEN`も同じ効果があります。Windowsでは、トレイのアイコンを作れない場合でも、アプリを操作できるよう、メインウインドウが表示されます。バックグラウンドサービスは、このフラグを無視します。

## 新しいバージョンへのアップグレード

RoamKeyは自動では更新されません。終了して、古いバージョンの上に新しいバージョンをインストールし、ほかのPCでも同じことをします。すべてのPCで同じバージョンを使ってください。

### 手動で設定した接続があるバージョンから

すでにある接続と承認は引き続き動作し、設定し直す必要はありません。RoamKeyは、設定の内容から画面を選びます。

- ほかのPCを操作する接続があるPCは、承認済みの操作を受けるPCがあっても、**メインPC**として開きます。
- ほかのPCから操作される承認だけがあるPCは、**操作される側**として開きます。
- どちらもないPCは、ホーム画面で開きます。

承認済みのPCは、このPCがすでに属しているメインPCとして扱われます。確認なしで再接続し、ほかのメインPCは先にあなたへ確認する必要があります。そうしたメインPCが現れ、接続して、メインPCとして告知すると、RoamKeyはそれをこのPCのメインPCとして記録します。

メインPCは、手動で追加したものを含め、有効なすべての接続への接続を、能動的に維持するようになりました。以前は、ポインタが初めてその側へ動いたときに接続していました。そのため、どのタイルにも、接続中かオフラインかが正確に表示されます。メインPCでないPCの動作は、以前と同じです。

以前のバージョンへ戻すことはできます。以前のバージョンは、新しい設定のキーを無視して、ファイルを通常どおり読み込みますが、設定を保存した時点でそれらのキーを捨てます。そのあと再びアップグレードすると、役割は内容からもう一度判断され、接続に記録されたフィンガープリントも、改めて学習されます。キーについては[DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md)で説明しています。

### 並びのキャンバスがないバージョンから

設定し直す必要はありません。メインPCが初めて起動したとき、RoamKeyは、すでにある情報から並びを作ります。メインPCは中央に置かれ、各接続は、それまで指定されていた側（`position`）のマスに入ります。2つの接続が同じ側だった場合は、2つ目が自動的に配置されます。並びはすぐに保存されます。

すでにある接続は追加済みとして扱われるため、ドラッグして入れなくても接続します。追加しないことを選び、その後も追加していなかったPCは、その選択がRoamKeyの動作中にしか保持されていなかったため、もう一度だけ確認されます。

RoamKeyは、`position`を、メインPCの隣の側として書き込み続け、メインPCの隣にないPCについては変更しません。そのため、キャンバスのないバージョンでも、メインPCに接しているPCは、それまでの側で見つかります。そうしたバージョンに戻すと、次のようになります。

- メインPCに接していないPCは、そのバージョンでは配置できません。それぞれ、最後にメインPCに接していた側に現れ、ほかのPCと重なることもあり、同じ側にある2台のうち1台だけがオンになります。
- `[arrangement]`テーブルとほかの新しいキーは無視され、古いバージョンが設定を保存した時点で失われます。再びアップグレードすると、並びは上のように`position`から作り直されるため、離れた位置にあったPCは、もう一度動かす必要があります。
- 新しいPCを**許可**と**無視**で確認し、キャンバスはまだなかったバージョンに戻すと、追加しなかったPCは、再起動後にもう一度確認されます。メインPCの変更についてきたものの、まだ接続していなかったPCには、そのバージョンでは「許可待ち」と表示されます。

## Mousehopからのアップグレード

RoamKeyとMousehopは、異なるプロトコルの識別子を使っており、互いに接続できません。すべてのPCで、Mousehopをまとめて、RoamKeyに置き換えてください。

RoamKeyは、設定を`$XDG_CONFIG_HOME/roamkey/`（Windowsでは`%LOCALAPPDATA%\RoamKey\`）に保存します。以前のリリースであるMousehopは、`mousehop`ディレクトリを使っていました。RoamKeyは、起動時に、次の2つの条件が満たされるとMousehopの設定を取り込みます。

- RoamKey自身の設定がまだない：`roamkey.pem`がなく、`config.toml`がないか空である。
- Mousehopのディレクトリがある。

そのあとRoamKeyは、Mousehopの`config.toml`と証明書を、`roamkey.pem`という名前に変えてコピーします。Mousehopのディレクトリには手を加えません。コピーに失敗した場合は、中途半端なファイルが削除され、取り込みは次の起動時にもう一度試されます。`--config`を指定した場合や、RoamKeyにすでに証明書または空でない`config.toml`がある場合は、何も取り込まれません。

証明書が引き継がれるため、フィンガープリントは同じままで、接続と承認は、それまでの設定を保ちます。[共有の既定値](/docs/configuration/#sharing-defaults)を参照してください。
