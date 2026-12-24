# Korean: system notifications sent by the background service.

## While files arrive
notify-receiving =
    { $count ->
        [0] ‘{ $name }’에서 파일을 받는 중…
        [1] ‘{ $name }’에서 ‘{ $what }’을(를) 받는 중…
       *[other] ‘{ $name }’에서 파일 { $count }개를 받는 중…
    }
notify-receiving-no-name =
    { $count ->
        [0] 다른 PC에서 파일을 받는 중…
        [1] 다른 PC에서 ‘{ $what }’을(를) 받는 중…
       *[other] 다른 PC에서 파일 { $count }개를 받는 중…
    }
notify-receiving-sized =
    { $count ->
        [0] ‘{ $name }’에서 파일을 받는 중 ({ $size })…
        [1] ‘{ $name }’에서 ‘{ $what }’을(를) 받는 중 ({ $size })…
       *[other] ‘{ $name }’에서 파일 { $count }개를 받는 중 ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] 다른 PC에서 파일을 받는 중 ({ $size })…
        [1] 다른 PC에서 ‘{ $what }’을(를) 받는 중 ({ $size })…
       *[other] 다른 PC에서 파일 { $count }개를 받는 중 ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] 파일이 준비되었습니다. 붙여넣기를 한 번 더 누르세요
        [1] ‘{ $what }’이(가) 준비되었습니다. 붙여넣기를 한 번 더 누르세요
       *[other] 파일 { $count }개가 준비되었습니다. 붙여넣기를 한 번 더 누르세요
    }

## Files that did not arrive
notify-failed-connection-lost =
    { $count ->
        [0] 파일을 받지 못했습니다: ‘{ $name }’과(와)의 연결이 끊어졌습니다
        [1] ‘{ $what }’을(를) 받지 못했습니다: ‘{ $name }’과(와)의 연결이 끊어졌습니다
       *[other] 파일 { $count }개를 받지 못했습니다: ‘{ $name }’과(와)의 연결이 끊어졌습니다
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] 파일을 받지 못했습니다: 다른 PC와의 연결이 끊어졌습니다
        [1] ‘{ $what }’을(를) 받지 못했습니다: 다른 PC와의 연결이 끊어졌습니다
       *[other] 파일 { $count }개를 받지 못했습니다: 다른 PC와의 연결이 끊어졌습니다
    }
notify-failed-no-space =
    { $count ->
        [0] 파일을 받지 못했습니다: 이 PC의 저장 공간이 부족합니다
        [1] ‘{ $what }’을(를) 받지 못했습니다: 이 PC의 저장 공간이 부족합니다
       *[other] 파일 { $count }개를 받지 못했습니다: 이 PC의 저장 공간이 부족합니다
    }
notify-failed-not-writable = 이 폴더에는 놓을 수 없습니다: 쓰기 권한이 없습니다
notify-failed-path-too-long =
    { $count ->
        [0] 파일을 받지 못했습니다: 저장할 경로가 너무 깁니다
        [1] ‘{ $what }’을(를) 받지 못했습니다: 저장할 경로가 너무 깁니다
       *[other] 파일 { $count }개를 받지 못했습니다: 저장할 경로가 너무 깁니다
    }
notify-failed-contains-link =
    { $count ->
        [0] 파일을 전송하지 못했습니다: 심볼릭 링크가 포함되어 있어 드래그로는 옮길 수 없습니다. 복사와 붙여넣기를 사용하세요
        [1] ‘{ $what }’을(를) 전송하지 못했습니다: 심볼릭 링크가 포함되어 있어 드래그로는 옮길 수 없습니다. 복사와 붙여넣기를 사용하세요
       *[other] 파일 { $count }개를 전송하지 못했습니다: 심볼릭 링크가 포함되어 있어 드래그로는 옮길 수 없습니다. 복사와 붙여넣기를 사용하세요
    }
notify-failed-return-lost =
    { $count ->
        [0] 이 PC로 다시 드래그한 파일을 받지 못했습니다. 다시 드래그하거나 복사와 붙여넣기를 사용하세요
        [1] 이 PC로 다시 드래그한 ‘{ $what }’을(를) 받지 못했습니다. 다시 드래그하거나 복사와 붙여넣기를 사용하세요
       *[other] 이 PC로 다시 드래그한 파일 { $count }개를 받지 못했습니다. 다시 드래그하거나 복사와 붙여넣기를 사용하세요
    }
notify-failed-not-sent =
    { $count ->
        [0] ‘{ $name }’(으)로 파일을 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
        [1] ‘{ $name }’(으)로 ‘{ $what }’을(를) 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
       *[other] ‘{ $name }’(으)로 파일 { $count }개를 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] 다른 PC로 파일을 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
        [1] 다른 PC로 ‘{ $what }’을(를) 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
       *[other] 다른 PC로 파일 { $count }개를 보내지 못했습니다: 해당 PC가 연결되어 있지 않거나 해당 PC로 파일 보내기가 꺼져 있습니다
    }
notify-send-failed =
    { $count ->
        [0] 파일을 보내지 못했습니다: 읽을 수 없는 파일이 있거나 보내는 도중 파일이 변경되었습니다
        [1] ‘{ $what }’을(를) 보내지 못했습니다: 읽을 수 없거나 보내는 도중 변경되었습니다
       *[other] 파일 { $count }개를 보내지 못했습니다: 읽을 수 없는 파일이 있거나 보내는 도중 파일이 변경되었습니다
    }
notify-failed-other =
    { $count ->
        [0] 파일을 받지 못했습니다: 자세한 내용은 RoamKey 로그를 확인하세요
        [1] ‘{ $what }’을(를) 받지 못했습니다: 자세한 내용은 RoamKey 로그를 확인하세요
       *[other] 파일 { $count }개를 받지 못했습니다: 자세한 내용은 RoamKey 로그를 확인하세요
    }

## Files dropped on an app that did not take them; they are kept
notify-failed-cannot-drop = 여기에는 파일을 놓을 수 없습니다. 파일은 받은 파일 폴더에 저장되었습니다
notify-failed-moved-away = 커서가 놓은 위치에서 벗어나 앱에는 아무것도 전달하지 않았습니다. 파일은 받은 파일 폴더에 저장되었습니다
notify-failed-input-changed = 전송 중에 클릭, 키 입력 또는 창 전환이 있어 앱에는 아무것도 전달하지 않았습니다. 파일은 받은 파일 폴더에 저장되었습니다
notify-failed-not-accepted = 앱이 파일 수신을 확인하지 않았습니다. 파일은 받은 파일 폴더에 저장되었습니다. 앱을 확인한 뒤 필요하면 다시 드래그하세요
notify-failed-elevated = 이 창은 관리자 권한으로 실행 중이라 파일을 받을 수 없습니다. 파일은 받은 파일 폴더에 저장되었습니다

## Files dropped on an app that did not take them; they are gone (macOS)
notify-discarded-moved-away =
    { $count ->
        [0] 앱에 파일을 전달하지 못했습니다: 앱이 받지 않았고 커서도 놓은 위치에서 벗어났습니다. 다시 드래그하세요
        [1] 앱에 ‘{ $what }’을(를) 전달하지 못했습니다: 앱이 받지 않았고 커서도 놓은 위치에서 벗어났습니다. 다시 드래그하세요
       *[other] 앱에 파일 { $count }개를 전달하지 못했습니다: 앱이 받지 않았고 커서도 놓은 위치에서 벗어났습니다. 다시 드래그하세요
    }
notify-discarded-input-changed =
    { $count ->
        [0] 앱에 파일을 전달하지 못했습니다: 전송 중에 클릭, 키 입력 또는 창 전환이 있었습니다. 다시 드래그하세요
        [1] 앱에 ‘{ $what }’을(를) 전달하지 못했습니다: 전송 중에 클릭, 키 입력 또는 창 전환이 있었습니다. 다시 드래그하세요
       *[other] 앱에 파일 { $count }개를 전달하지 못했습니다: 전송 중에 클릭, 키 입력 또는 창 전환이 있었습니다. 다시 드래그하세요
    }
notify-discarded-not-accepted =
    { $count ->
        [0] 앱에 파일을 전달하지 못했습니다: 앱이 수신을 확인하지 않았습니다. 다시 시도하기 전에 앱을 확인하세요
        [1] 앱에 ‘{ $what }’을(를) 전달하지 못했습니다: 앱이 수신을 확인하지 않았습니다. 다시 시도하기 전에 앱을 확인하세요
       *[other] 앱에 파일 { $count }개를 전달하지 못했습니다: 앱이 수신을 확인하지 않았습니다. 다시 시도하기 전에 앱을 확인하세요
    }

## Links that were left out
notify-links-skipped = 링크 { $count }개를 전송하지 않았습니다(심볼릭 링크는 Windows로 보낼 수 없습니다)
notify-links-skipped-rest = 링크 { $count }개를 전송하지 않았습니다(심볼릭 링크는 Windows로 보낼 수 없습니다). 나머지 파일은 받았습니다
notify-links-not-sent = 링크 { $count }개를 보내지 않았습니다(심볼릭 링크와 정션은 다른 PC로 보낼 수 없습니다)
notify-links-not-sent-rest = 링크 { $count }개를 보내지 않았습니다(심볼릭 링크와 정션은 다른 PC로 보낼 수 없습니다). 나머지 파일은 보냈습니다

## Files that were renamed
notify-renamed-head = 이 PC에서 사용할 수 없는 이름 { $count }개를 변경했습니다:
notify-renamed-item = { $from } → { $to }
notify-renamed-more = 외 { $count }개. 전체 목록은 RoamKey 로그 참조
notify-renamed-more-short = 외 { $count }개

## Other
notify-peer-unsupported = ‘{ $name }’은(는) 아직 파일 전송을 지원하지 않습니다. 키보드, 마우스, 텍스트 클립보드는 계속 사용할 수 있습니다.
notify-peer-unsupported-no-name = 상대 PC는 아직 파일 전송을 지원하지 않습니다. 키보드, 마우스, 텍스트 클립보드는 계속 사용할 수 있습니다.
notify-unnamed-files = 파일

## Keys not delivered
notify-keys-undelivered = ‘{ $name }’에 전달되지 않은 키 입력이 { $count }번 있습니다. 그쪽 내용을 확인하세요.
notify-keys-undelivered-no-name = 상대 PC에 전달되지 않은 키 입력이 { $count }번 있습니다. 그쪽 내용을 확인하세요.
