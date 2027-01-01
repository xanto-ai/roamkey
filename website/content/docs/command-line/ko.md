---
title: 명령줄이나 백그라운드 서비스로 RoamKey 실행하기
description: 창, 명령줄 인터페이스, 데몬 모드를 위한 roamkey 명령과 방화벽 포트, systemd 서비스, 로그 위치를 설명합니다.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 명령줄을 다룬 이 페이지의 제목과 어두운 배경 위의 RoamKey 로고
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

`roamkey`를 실행하면 창이 열립니다. `roamkey cli`로 명령줄 인터페이스의 명령을 쓸 수 있고, `roamkey daemon`은 창 없이 백그라운드에서 RoamKey를 계속 실행합니다. 예를 들어 systemd 서비스로 쓸 수 있습니다. RoamKey는 항상 로그를 파일에 기록하므로 터미널 없이 시작했을 때도 기록이 남습니다.

## 창 열기

기본적으로 `roamkey`를 실행하면 GTK 프런트엔드가 열립니다. 그다음 절차는 [RoamKey 설정 방법](/docs/getting-started/)에 있습니다. 모든 PC에서 RoamKey를 열고, 키보드와 마우스가 있는 PC에서 **이 PC를 메인 PC로 설정**을 누르고, **추가를 기다리는 PC** 영역에서 아는 PC를 하나씩 배치로 드래그하세요.

탐색으로 PC를 찾지 못하면 **설정**에서 IP 주소로 추가하세요. [PC 추가하기](/docs/adding-a-computer/#add-a-computer-by-ip-address)를 참고하세요. 승인된 지문은 설정 파일에 보관할 수 있습니다. [설정 파일](/docs/configuration/)을 참고하세요.

메인 창 없이 시작하려면 `roamkey --hidden`을 실행하세요. [로그인 시 열기](/docs/installation/#launch-at-login)를 참고하세요.

## 명령줄 인터페이스

명령줄 인터페이스를 쓰려면 인수로 `cli`를 전달하세요. 사용할 수 있는 명령을 나열하려면 다음을 실행합니다.

```sh
roamkey cli help
```

![터미널에 입력한 명령 세 개: roamkey cli help, roamkey firewall, roamkey daemon](/media/terminal-commands.webp)

특정 명령의 사용법을 보려면 다음을 실행합니다.

```sh
roamkey cli <cmd> help
```

새 PC를 추가하거나 제외하는 것에 해당하는 명령줄은 없습니다. 이 작업은 메인 PC 창에서 합니다.

알려진 제한 사항이 있습니다. Windows에서 `roamkey cli`로 보낸 명령이 유실될 수 있습니다.

## 데몬 모드

RoamKey를 데몬 모드로 실행하면 백그라운드에서 계속 실행됩니다. 예를 들어 systemd 서비스에서 쓸 수 있습니다. `daemon` 하위 명령을 사용하세요.

```sh
roamkey daemon
```

## Windows에서

`roamkey.exe`는 GUI 애플리케이션이라서, 할 일을 지정했을 때만 터미널에 출력합니다. 예를 들면 `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`입니다. 프롬프트에 `roamkey.exe`만 입력하면 아무 출력 없이 분리되어 실행되므로, 그 터미널을 닫아도 앱은 함께 종료되지 않습니다. GUI로 실행해도 터미널에 로그를 남기려면 `ROAMKEY_LOG_LEVEL`을 설정하세요(예: `debug`).

다른 Windows GUI 프로그램과 마찬가지로 프롬프트가 즉시 돌아오며 명령이 끝나기를 기다리지 않습니다.

`roamkey daemon`만 실행 중이면 Windows 알림은 표시되지 않습니다. 알림은 RoamKey 앱의 트레이 풍선이기 때문입니다.

## 방화벽과 포트

PC가 여전히 나타나지 않으면 방화벽에서 UDP 포트 `4252`(또는 직접 선택한 포트)가 열려 있는지 확인하세요. PC 사이에서 파일과 긴 텍스트를 복사하려면 같은 포트 번호의 TCP도 열려 있어야 합니다. 자동 탐색에는 로컬 네트워크에서 멀티캐스트(mDNS)가 통과해야 한다는 조건도 있습니다.

Windows에서는 RoamKey가 방화벽 규칙을 스스로 추가합니다. [RoamKey 설치](/docs/installation/#windows)를 참고하세요. Linux에서는 `sudo roamkey firewall`을 실행하세요. ufw나 firewalld에서는 규칙을 직접 추가하고, nftables나 iptables에서는 명령만 출력하므로 직접 실행해야 합니다. 이 명령은 UDP만 엽니다. 긴 텍스트를 쓰려면 같은 포트 번호의 TCP도 직접 허용하세요.

## Systemd 서비스

그래픽 세션과 함께 RoamKey를 자동으로 시작하려면 소스에 있는 [systemd 서비스 파일](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service)을 사용하세요. 이 파일을 `~/.config/systemd/user/`에 복사하고 서비스를 활성화합니다.

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

파일의 `ExecStart=/usr/bin/roamkey daemon`이 실제 `roamkey` 바이너리를 가리키는지 확인하세요. 예를 들어 직접 설치해서 바이너리가 `/usr/bin`에 없다면 값을 바꾸세요.

Linux 트레이에서 **RoamKey 종료**를 선택하면 실행 중인 사용자 서비스를 비활성화하지 않고 멈춥니다. 그래서 활성화된 서비스는 다음 그래픽 세션에서 다시 자동으로 시작됩니다.

## 로그

RoamKey는 항상 stderr뿐 아니라 파일에도 로그를 기록합니다. Dock, Finder, 로그인 항목, 시작 메뉴에서 앱을 시작해 stderr가 버려지는 경우에도 확인할 기록이 남습니다.

| 시스템 | 디렉터리 |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/`(기본값 `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

백그라운드 서비스는 `roamkey.log`를, 창은 `roamkey-gui.log`를 기록합니다. 각 파일은 20 MiB에서 순환하며 이전 세대 3개를 보관하므로(`roamkey.log.1`이 가장 최근입니다) 로그는 모두 합쳐 약 160 MiB를 넘지 않습니다. 충돌은 같은 디렉터리의 `panic.log`에 기록되며, Windows에서는 `%LOCALAPPDATA%\RoamKey\logs\panic.log`입니다.

환경 변수 두 개로 이를 바꿀 수 있습니다.

- `ROAMKEY_LOG_LEVEL`은 `env_logger` 구문으로 필터를 설정합니다. 기본값은 `info`이며, 가장자리 넘기기와 넘겨주기를 처리하는 코드(`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`)에는 `debug`가 더해집니다.
- `ROAMKEY_LOG_FILE=0`은 파일 기록을 끄고 stderr에만 로그를 남깁니다.
