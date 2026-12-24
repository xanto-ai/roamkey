---
title: RoamKeyとLan Mouseの比較
description: RoamKeyはLan Mouseのフォークであるmousehopを改変したものです。2つのプログラムの共通点と違い、どんな机にどちらが向いているかを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKeyとLan Mouseは、根を同じくしています。RoamKeyはMousehopを改変したもので、Mousehop自身がlan-mouseのフォークです[^roamkey]。RoamKeyは、どちらのプロジェクトとも提携しておらず、承認も受けておらず、それらに接続することもできません。主な違いは、その上に何が加わったかです。RoamKeyはPCを自分で見つけ、任意の台数をキャンバスに並べ、クリップボードのテキストとファイルを同期します。Lan Mouseは、複数のLinuxディストリビューションにパッケージがあり、クリップボードにはまだ対応していません[^lmreadme]。Lan Mouseは、元のプロジェクトを使いたい人、とくにLinuxで使う人向けです。RoamKeyは、コピー＆ペーストも必要な、MacとWindows PCが混在する机向けです。

## 2つの共通点

どちらも、バージョン3のGPLのフリーソフトウェアです[^lmlicense]。どちらも、キーボードとマウスの入力をDTLSで暗号化しており、Lan MouseのREADMEにも、RoamKeyのガイドと同じ注記があります。現時点では、タイミングのサイドチャネル攻撃への対策は入っていません[^lmreadme]。どちらも同じLinuxのデスクトップを挙げており、どちらでも、X11のLinuxのPCは、受ける側にしかなれません[^lmreadme]。どちらにも、コマンドラインインターフェースとバックグラウンドモードがあります[^lmreadme]。

## 比較表

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。 | 無料のオープンソース。ライセンスファイルはGNU GPLバージョン3で[^lmlicense]、`Cargo.toml`には`GPL-3.0-or-later`と書かれています[^lmcargo]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドします。GNOME 45以降、KDE Plasma 6.1以降、wlrootsベースのほとんどのコンポジター。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | GNOME >= 45、KDE Plasma >= 6.1、Sway (>= 1.8)、Hyprland、Wayfireを含む、wlrootsベースのほとんどのコンポジター、Windows、macOS。X11は入力のエミュレーションだけなので、受ける側にしかなれません。READMEには、macOSのアプリがAppleによる公証を受けていないと書かれています。また、別の作者によるAndroidとiOS向けの概念実証アプリにも触れており、リモコンとして使えます[^lmreadme]。WindowsとmacOSの最低バージョン：未確認。 |
| アカウントや特別なハードウェア | アカウントは不要。メインPCは、キーボードとマウスをつないでいるPCです。 | アカウントが必要かどうか：未確認。接続は、相手のPCの証明書のフィンガープリントを、画面の**Authorize**で承認して設定します[^lmreadme]。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき4 KiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | クリップボードにはまだ対応していません。READMEのロードマップでは、「Clipboard support」が未完了の項目です[^lmreadme]。ファイル転送：未確認。READMEには記載がありません。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | すべてのネットワーク通信が、WebRTC.rsのDTLS実装で暗号化されています[^lmreadme]。 |
| セットアップ | キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれで**許可**をクリックします。タイルはどの側へも、何台でもドラッグできます。IPアドレスでPCを追加するのは、代替手段です。 | 画面で**Add**をクリックし、相手のPCのホスト名を入力します。受ける側のPCがフィンガープリントを承認します。設定ファイル`$XDG_CONFIG_HOME/lan-mouse/config.toml`には、左、右、上、下の位置があります。コマンドラインインターフェースと、バックグラウンドモード`lan-mouse daemon`があります。UDPポート4242（または選んだポート）を、ファイアウォールで開く必要があります[^lmreadme]。自動検出：未確認。 |
| メンテナンス | バージョン0.19.0は2026-12-22にリリースされた、最初の公開リリースです。 | 2026-12-24 15:23 UTCの時点で、GitHubの最新のリリースはv0.11.0で、2026-06-12に公開されました[^lmlatest]。その前のv0.10.0は2024-11-07です[^lmreleases]。リポジトリにはタグv0.12.0もあり[^lmtags]、2026-12-24 12:48 UTCのコミット（メッセージは「chore: Release」）に付いています[^lmcommits]。crates.ioでは、0.12.0が最新の安定版として表示されていました[^lmcrates]。その時点で、GitHubのリリースの一覧には、v0.12.0は含まれていませんでした[^lmreleases]。リポジトリはアーカイブされておらず、最後のプッシュは2026-12-24です[^lmrepo]。 |

## Lan Mouseのほうが向いている場合

- **Linux用のパッケージがほしい。** Lan Mouseは、Archの公式リポジトリ、nixpkgs、Fedora用のTerraリポジトリにあり、Windowsではwingetでインストールできます[^lmreadme]。RoamKeyには、Linux用のパッケージがまだなく、ソースからビルドします。
- **Linuxが主なOSである。** Lan Mouseは、多くのLinuxのデスクトップ、とくにSwayやHyprlandのようなwlrootsベースのコンポジターに対応しており、READMEにはsystemdサービスが説明されています[^lmreadme]。RoamKeyも同じデスクトップを挙げていますが、新しい部分には制限があります。Linuxではファイルのコピーにまだ対応しておらず、複数のPCの配置もLinuxでは検証していません。
- **元のプロジェクトを使いたい。** Lan Mouseは、このコードの出発点で、リポジトリには、確認した日のコミットに、新しいタグv0.12.0があります[^lmtags][^lmcommits]。RoamKeyは、その仕事のおかげで存在しています。
- **共有のクリップボードが不要。** ポインタの移動と入力だけがほしいなら、Lan Mouseは、すべての通信を暗号化したうえで、それを実現します[^lmreadme]。

## RoamKeyのほうが向いている場合

- **PCの間でコピー＆ペーストがしたい。** RoamKeyは、1回のコピーにつき4 KiBまでのクリップボードのテキストを同期し、macOSとWindowsの間でファイルとフォルダをコピーします。Lan Mouseでは、クリップボードへの対応は、まだロードマップの未完了の項目です[^lmreadme]。
- **ホスト名を入力したくない。** RoamKeyでは、メインPCがローカルネットワーク上のほかのPCを自分で見つけ、新しいPCには、**許可**をクリックするまで何も送られません。
- **PCを自由に配置したい。** RoamKeyには、タイルをどの側へでもドラッグできるキャンバスがあり、ポインタは複数のPCを続けてまたげます。Lan Mouseの設定ファイルにある位置は、左、右、上、下の4つです[^lmreadme]。
- **Macを使っている。** macOS用のRoamKeyのアプリは、Developer IDで署名され、Appleによる公証を受けています。Lan MouseのREADMEには、そのmacOSのアプリは公証を受けていないと書かれています[^lmreadme]。
- **自分の言語で画面を使いたい。** RoamKeyは18の言語に対応し、再起動なしで切り替えられます。

## 乗り換えるには

RoamKeyはlan-mouseに接続できないため、すべてのPCを同時に切り替えます[^roamkey]。

1. すべてのPCにRoamKeyをインストールします。インストーラーは[ダウンロードページ](/download/)にあり、Linuxについては[ソースからのビルド](/docs/building-from-source/)で説明しています。
2. キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックし、ほかのPCそれぞれで**許可**をクリックします。[はじめに](/docs/getting-started/)を参照してください。

RoamKeyは独自のポートを使い、既定は4252です。入力にはUDP、ファイルには同じ番号のTCPを使います。ファイアウォールの規則を手動で作った場合は、確認してください。Linuxについては[LinuxでのRoamKey](/guides/roamkey-on-linux/)で詳しく説明しており、ほかのプログラムは[概要](/compare/software-kvm-overview/)にあります。

[^roamkey]: RoamKey 0.19.0のREADME、「Credits and license」のセクション、<https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>。
[^lmreadme]: Lan Mouseのリポジトリ、README、<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouseのリポジトリ、ライセンスファイル、<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmcargo]: Lan Mouseのリポジトリ、`Cargo.toml`、<https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>。
[^lmlatest]: GitHubのインターフェース、Lan Mouseの最新のリリース、<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^lmreleases]: GitHubのインターフェース、Lan Mouseのリリース、<https://api.github.com/repos/feschber/lan-mouse/releases>。
[^lmtags]: GitHubのインターフェース、Lan Mouseのタグ、<https://api.github.com/repos/feschber/lan-mouse/tags>。
[^lmcommits]: GitHubのインターフェース、Lan Mouseのコミット、<https://api.github.com/repos/feschber/lan-mouse/commits>。
[^lmcrates]: crates.ioのインターフェース、クレートlan-mouse、<https://crates.io/api/v1/crates/lan-mouse>。
[^lmrepo]: GitHubのインターフェース、Lan Mouseのリポジトリ、<https://api.github.com/repos/feschber/lan-mouse>。
