# Korean: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = RoamKey 준비하기
perm-accessibility-title = 손쉬운 사용
perm-accessibility-hint = 다른 PC에서 제어하는 동안 RoamKey가 이 Mac에서 포인터를 움직이고 입력할 수 있게 합니다.
perm-open-settings = 설정 열기
perm-input-monitoring-title = 입력 모니터링
perm-input-monitoring-hint = RoamKey가 이 Mac의 키보드와 마우스를 읽어 다른 PC로 넘길 수 있게 합니다.
perm-restart-explain = ‘손쉬운 사용’이 켜져 있어 RoamKey가 작동하는 데 필요한 것은 모두 갖췄습니다. RoamKey를 재시작하면 사용할 수 있으며, ‘입력 모니터링’은 나중에 켜도 됩니다.
perm-restart = RoamKey 재시작
perm-headline-missing = RoamKey에 권한 { $n }개가 더 필요합니다
perm-summary-waiting = macOS에서는 이 권한들을 직접 켜야 합니다. 아직 허용되지 않은 항목마다 ‘설정 열기’를 클릭하고 RoamKey를 켜세요.
perm-footer-waiting = 이 창은 자동으로 업데이트됩니다. 모두 허용되면 RoamKey가 자동으로 재시작합니다.
perm-headline-all-allowed = 모두 허용되었습니다
perm-summary-checking = 다시 확인하는 중…
perm-headline-all-set = 준비 완료
perm-summary-relaunching = 모든 권한이 허용되었습니다. 적용을 위해 RoamKey를 재시작하는 중…
perm-headline-restarting = RoamKey 재시작 중
perm-summary-relaunching-ax = ‘손쉬운 사용’이 켜져 있습니다. 적용을 위해 RoamKey를 재시작하는 중…
perm-summary-reopen-all = 모든 권한이 허용되었습니다. 적용하려면 RoamKey를 종료한 다음 다시 여세요.
perm-footer-cannot-restart = 이 RoamKey는 스스로 재시작할 수 없습니다.
perm-headline-almost-done = 거의 완료
perm-summary-reopen-ax = ‘손쉬운 사용’이 켜져 있습니다. 적용하려면 RoamKey를 종료한 다음 다시 여세요.
perm-allowed = 허용됨
perm-not-allowed = 허용되지 않음

## Lock recovery window (macOS only)
lock-hide = 숨기기
lock-hide-tooltip = 이 안내를 숨깁니다. Mac의 잠금 상태는 바뀌지 않습니다
lock-locked-title = Mac이 잠겨 있습니다
lock-locked-instructions = RoamKey가 전달을 일시 중지하고 키보드를 Mac에 돌려주었습니다. Mac에 직접 연결된 키보드를 사용하세요. Shift 키를 한 번 눌러 문자를 입력하지 않고 화면을 깨운 뒤 기다리세요. 이 창에 계속 잠김으로 표시되면 Mac 암호를 입력하고 Return 키를 누르세요.
lock-locked-assurance = 여기에는 아무것도 입력되지 않습니다. RoamKey는 암호를 읽거나 저장하거나 전송하지 않습니다.
lock-locked-status = 잠금 해제 확인을 기다리는 중…
lock-unavailable-title = Mac 상태를 확인할 수 없습니다
lock-unavailable-instructions = RoamKey가 더 이상 Mac의 잠금 상태를 확인할 수 없습니다. 이 메시지가 표시되는 동안에는 암호를 입력하지 마세요. 모니터를 Mac으로 전환하고 Touch ID나 Apple Watch를 사용하거나, 하드웨어 입력 전환기를 사용하세요.
lock-unavailable-assurance = RoamKey는 Mac 암호를 요구하거나 전송하지 않습니다.
lock-unavailable-status = Mac이 다시 연결되기를 기다리는 중…
lock-unlocked-title = Mac이 잠금 해제되었습니다
lock-unlocked-instructions = 설정한 화면 가장자리 너머로 포인터를 움직이면 새 전달이 시작됩니다.
lock-unlocked-assurance = 이전 키보드와 마우스 읽기는 자동으로 재개되지 않았습니다.
lock-unlocked-status = 잠금 해제 확인됨
lock-peer-source = { $addr }에서 받은 인증된 상태

## Windows for adding and confirming a computer
authorize-title = 승인되지 않은 PC
authorize-explain = 승인되지 않은 PC가 연결하려고 합니다. 해당 PC를 승인하시겠습니까?
fingerprint-sha256 = SHA-256 지문
fingerprint-title = 인증서 지문 추가
fingerprint-explain = 인증서 지문은 PC를 식별하는 고유한 식별자입니다.
fingerprint-where = 연결하려는 PC의 `일반` 섹션에서 찾을 수 있습니다.
fingerprint-description = 설명
fingerprint-confirm = 확인

## Clipboard privacy window
privacy-suppressed-hint = 이 PC에서 가장 앞에 있는 앱이 아래 항목과 일치하면 해당 앱의 클립보드 내용은 다른 PC로 전송되지 않습니다.
privacy-empty = 공유하지 않는 앱이 아직 없습니다. 아래에서 추가하세요.
privacy-add-title = 앱 추가
privacy-add-button = 공유하지 않는 앱에 추가
privacy-app-picker-title = 앱
privacy-pick-hint = 실행 중인 앱을 선택하세요.
privacy-remove-tooltip = 공유하지 않는 앱에서 제거
