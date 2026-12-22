# Korean: main window, arrangement canvas, choosing and joining a host.

## Home screen
home-make-host = 이 PC를 메인 PC로 설정
home-hint = 메인 PC는 키보드와 마우스가 있는 PC입니다
home-status-waiting = 메인 PC를 기다리는 중…
home-no-network = 네트워크에 연결되지 않았습니다
home-discovering = 주변 PC를 찾는 중…
home-found-count = PC { $n }대를 찾았습니다
home-found-awaiting = 허용을 기다리는 새 PC { $n }대를 찾았습니다
home-found-some-awaiting = 새 PC { $n }대를 찾았고, 그중 { $m }대가 허용을 기다립니다
home-none-new = 주변에 새 PC가 없습니다
home-troubleshoot-title = 다른 PC를 찾지 못했습니다
home-troubleshoot-1 = 이 PC와 같은 네트워크에 있는지 확인하세요
home-troubleshoot-2 = 다른 PC에서 RoamKey가 열려 있는지 확인하세요
home-troubleshoot-3 = IP 주소로 직접 추가할 수도 있습니다
home-discover-button = 찾기

## Host screen
host-approval-title = 새 PC를 찾았습니다
host-approval-explain = 허용하면 해당 PC가 이 PC의 키보드와 마우스 입력을 받고, 클립보드와 파일도 공유합니다. 아는 PC만 허용하세요.
host-approval-allow = 허용
host-approval-ignore = 무시
host-connected-count = { $n }대 연결됨
host-stop = 메인 PC 그만두기
host-badge = 메인 PC
host-owner-line = { $name } · { $addr }
host-details = 세부 사항…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen
controlled-status = 메인 PC에 연결됨
controlled-hint = 키보드, 마우스, 클립보드, 파일을 공유합니다
controlled-host-offline = 메인 PC가 오프라인입니다
controlled-disconnect = 연결 해제

## Choosing and joining a host
choose-host-prompt = 주변에 메인 PC가 여러 대 있습니다. 하나를 선택하세요
choose-join = 연결
stranger-host-prompt = ‘{ $name }’이(가) 이 PC를 제어하려고 합니다. 대신 그쪽에 연결하시겠습니까?
stranger-host-decline = 연결 안 함
reconnect-host = ‘{ $name }’에 다시 연결

## Settings
settings-open = 설정
settings-ask-before-join = 메인 PC에 연결하기 전에 확인
settings-ask-before-join-hint = 켜면 메인 PC가 이 PC를 제어하기 전에 먼저 물어봅니다

## Main window and computer status
app-title = RoamKey
device-status-connected = 연결됨
device-status-connecting = 연결 중…
device-status-offline = 오프라인
device-status-disconnected = 연결 해제됨
device-status-waiting-confirm = 상대 허용 대기 중
controlled-connecting = 메인 PC의 연결을 기다리는 중
controlled-approve-hint = ‘{ $name }’에 확인 창이 표시되면 그곳에서 ‘허용’을 클릭하세요
device-status-waiting-approval = 허용 대기 중
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas
arrange-hint = 책상 위의 실제 배치에 맞게 PC를 드래그하세요
arrange-step-left = 왼쪽으로 이동
arrange-step-right = 오른쪽으로 이동
arrange-step-up = 위로 이동
arrange-step-down = 아래로 이동
arrange-identify = 식별
arrange-remove = 제거
arrange-no-room = 그쪽에는 공간이 없습니다
arrange-fit = 크기에 맞게 확대/축소
arrange-remove-title = ‘{ $name }’을(를) 제거하시겠습니까?
arrange-remove-explain = 해당 PC는 처음 화면으로 돌아갑니다. ‘찾기’를 클릭하면 다시 나타나며, ‘허용’을 클릭해 다시 추가할 수 있습니다.
arrange-remove-cancel = 취소
device-unreachable = 중간에 있는 PC가 오프라인이라 지금은 커서가 닿을 수 없습니다

## Canvas tiles, for screen readers
tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, 메인 PC
tile-position-right-below = 메인 PC 기준 오른쪽 { $n }칸, 아래 { $m }칸
tile-position-right-above = 메인 PC 기준 오른쪽 { $n }칸, 위 { $m }칸
tile-position-left-below = 메인 PC 기준 왼쪽 { $n }칸, 아래 { $m }칸
tile-position-left-above = 메인 PC 기준 왼쪽 { $n }칸, 위 { $m }칸
tile-position-right =
    { $n ->
        [1] 메인 PC 바로 오른쪽
       *[other] 메인 PC 오른쪽 { $n }칸
    }
tile-position-left =
    { $n ->
        [1] 메인 PC 바로 왼쪽
       *[other] 메인 PC 왼쪽 { $n }칸
    }
tile-position-below =
    { $n ->
        [1] 메인 PC 바로 아래
       *[other] 메인 PC 아래 { $n }칸
    }
tile-position-above =
    { $n ->
        [1] 메인 PC 바로 위
       *[other] 메인 PC 위 { $n }칸
    }

## Taking over as host
takeover-button = 대신 이 PC를 메인 PC로 설정
takeover-in-progress = 넘겨받는 중…
takeover-failed-no-answer = 넘겨받지 못했습니다: 메인 PC가 응답하지 않았습니다
takeover-failed-denied = 넘겨받지 못했습니다: 메인 PC가 거부했습니다
takeover-host-offline = 메인 PC가 오프라인입니다. 먼저 ‘연결 해제’를 클릭한 다음 이 PC를 메인 PC로 설정하세요
takeover-host-too-old = 메인 PC의 RoamKey 버전이 낮아 넘겨줄 수 없습니다
takeover-busy = 메인 PC 역할을 다른 PC로 넘기는 중입니다
follow-host-prompt = 메인 PC 역할이 ‘{ $name }’(으)로 넘어갔습니다. 연결하시겠습니까?
