# Korean: settings window, release shortcut and language setting.

language-save-failed = 언어 설정을 저장하지 못했습니다
language-title = 언어
language-follow-system = 시스템과 동일

## Settings window, warnings at the top
settings-capture-status-title = 입력 읽기 / 실행 상태
settings-capture-disabled-title = 입력 읽기가 꺼져 있습니다
settings-capture-disabled-hint = 이 PC에서 제어하는 연결과 이 PC를 제어하는 연결 모두에 필요합니다.
settings-emulation-disabled-title = 입력 실행이 꺼져 있습니다
settings-emulation-disabled-hint = 이 PC를 제어하는 연결에 필요합니다.
settings-reenable = 다시 켜기
settings-relaunch-required-title = 재실행이 필요합니다
settings-relaunch-required-hint = ‘손쉬운 사용’ 권한이 허용되었습니다. 재실행하면 입력 읽기와 실행이 켜집니다.
settings-relaunch = 재실행
settings-grant-hint = 켜려면 ‘손쉬운 사용’ 권한을 허용하세요.
settings-grant = 허용
settings-relaunch-manually = RoamKey를 종료한 다음 다시 여세요.

## Settings window, "General" group
settings-general-title = 일반
settings-hostname-port-title = 호스트 이름 및 포트
settings-hostname-unknown = 호스트 이름을 확인할 수 없습니다
settings-fingerprint-title = 인증서 지문
settings-launch-at-login = 로그인 시 열기
settings-launch-at-login-hint = 로그인할 때 RoamKey를 백그라운드에서 시작합니다
settings-port-failed = 포트를 변경하지 못했습니다: { $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = 제어 중 자동 해제
settings-auto-release-hint = 상대 PC가 커서가 가장자리에 닿았다고 알려 주지 못할 때(보통 상대 PC 화면이 잠겨 있을 때)를 위한 대체 해제 수단입니다. 스스로 해제하는 PC에는 영향이 없으며, 커서 해제 단축키는 어느 경우에나 작동합니다.
settings-release-threshold-title = 해제 임계값
settings-release-threshold-hint = 자동 해제가 작동하기까지, 들어온 가장자리를 넘어 계속 미는 픽셀 수입니다.
settings-threshold-disabled = 사용 안 함
settings-threshold-px = { $n } px
settings-threshold-off = 꺼짐

## Settings window, "Outgoing Connections" group
settings-outgoing-title = 다른 PC를 제어하는 연결
settings-add = 추가
settings-no-connections-title = 연결 없음
settings-no-connections-hint = + 버튼으로 새 PC를 추가하세요.

## Settings window, "Incoming Connections" group
settings-incoming-title = 이 PC를 제어하는 연결
settings-authorize = 승인
settings-no-devices-title = 등록된 PC 없음
settings-no-devices-hint = ‘승인’ 버튼으로 새 PC를 승인하세요.

## Settings window, "Network Discovery" group
settings-discovery-title = 네트워크 탐색
settings-discovery-hint = Bonjour 레코드를 알리고 참조하여, 네트워크 연결이 여러 개인 PC에서 상대 PC가 OS 권장 인터페이스를 고를 수 있게 합니다. mDNS 멀티캐스트가 방화벽으로 막힌 네트워크에서는 끄세요.
settings-mdns-title = mDNS 탐색
settings-mdns-hint = 서비스 순서 힌트에 사용하는 이름: _roamkey._udp.local.

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = 클립보드 개인정보 보호
settings-clipboard-privacy-hint = 이 목록의 앱은 클립보드를 다른 PC와 공유하지 않습니다. 암호 관리자처럼 클립보드가 동기화되길 원하지 않는 도구에 유용합니다.
settings-suppressed-apps = 공유하지 않는 앱
settings-apps-count = 앱 { $n }개
settings-manage = 관리

## Settings window, "Release Shortcut" group
shortcut-title = 해제 단축키
shortcut-hint = 다른 PC가 입력을 가져간 동안 이 단축키를 누르고 있으면 커서가 이 PC로 해제되어 돌아옵니다. 버튼을 클릭하고 새 조합을 눌러 변경하세요.
shortcut-release-title = 마우스 해제
shortcut-release-hint = 기본값: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = 클릭한 뒤 키 조합을 눌러 해제 단축키를 설정합니다. Esc를 누르면 취소됩니다.
shortcut-click-to-set = 클릭하여 설정
shortcut-press = 단축키를 누르세요…

## Settings window, "About" group
settings-about-title = 정보
settings-version-title = 버전
settings-version-value = { $version } · 빌드 { $commit }
settings-copy-version-tooltip = 전체 버전 정보 복사
settings-built-title = 빌드 날짜
settings-source-title = 소스

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Mac의 잠금이 해제되었습니다. 설정한 화면 가장자리를 넘어 이동하면 전달을 다시 시작합니다.
settings-local-unsupported = ‘{ $name }’이(가) 파일을 복사했지만 이 PC는 아직 파일 전송을 지원하지 않습니다.
settings-local-unsupported-no-name = 다른 PC가 파일을 복사했지만 이 PC는 아직 파일 전송을 지원하지 않습니다.
