# Brazilian Portuguese: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Recebendo os arquivos de “{ $name }”…
        [1] Recebendo “{ $what }” de “{ $name }”…
       *[other] Recebendo { $count } arquivos de “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Recebendo os arquivos de outro computador…
        [1] Recebendo “{ $what }” de outro computador…
       *[other] Recebendo { $count } arquivos de outro computador…
    }
notify-receiving-sized =
    { $count ->
        [0] Recebendo os arquivos de “{ $name }” ({ $size })…
        [1] Recebendo “{ $what }” de “{ $name }” ({ $size })…
       *[other] Recebendo { $count } arquivos de “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Recebendo os arquivos de outro computador ({ $size })…
        [1] Recebendo “{ $what }” de outro computador ({ $size })…
       *[other] Recebendo { $count } arquivos de outro computador ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Os arquivos estão prontos. Pressione de novo o atalho de colar para colá-los
        [1] “{ $what }” está pronto. Pressione de novo o atalho de colar para colá-lo
       *[other] { $count } arquivos estão prontos. Pressione de novo o atalho de colar para colá-los
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Os arquivos não foram recebidos: a conexão com “{ $name }” foi perdida
        [1] “{ $what }” não foi recebido: a conexão com “{ $name }” foi perdida
       *[other] { $count } arquivos não foram recebidos: a conexão com “{ $name }” foi perdida
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Os arquivos não foram recebidos: a conexão com outro computador foi perdida
        [1] “{ $what }” não foi recebido: a conexão com outro computador foi perdida
       *[other] { $count } arquivos não foram recebidos: a conexão com outro computador foi perdida
    }
notify-failed-no-space =
    { $count ->
        [0] Os arquivos não foram recebidos: este computador está sem espaço
        [1] “{ $what }” não foi recebido: este computador está sem espaço
       *[other] { $count } arquivos não foram recebidos: este computador está sem espaço
    }
notify-failed-not-writable = Não é possível soltar nesta pasta: sem permissão de gravação
notify-failed-path-too-long =
    { $count ->
        [0] Os arquivos não foram recebidos: o caminho de destino é longo demais
        [1] “{ $what }” não foi recebido: o caminho de destino é longo demais
       *[other] { $count } arquivos não foram recebidos: o caminho de destino é longo demais
    }
notify-failed-contains-link =
    { $count ->
        [0] Os arquivos não foram transferidos: eles contêm links simbólicos, que o arrastar não consegue levar. Use copiar e colar
        [1] “{ $what }” não foi transferido: ele contém links simbólicos, que o arrastar não consegue levar. Use copiar e colar
       *[other] { $count } arquivos não foram transferidos: eles contêm links simbólicos, que o arrastar não consegue levar. Use copiar e colar
    }
notify-failed-return-lost =
    { $count ->
        [0] Os arquivos arrastados de volta para este computador não foram recebidos. Arraste de novo ou use copiar e colar
        [1] “{ $what }”, arrastado de volta para este computador, não foi recebido. Arraste de novo ou use copiar e colar
       *[other] { $count } arquivos arrastados de volta para este computador não foram recebidos. Arraste de novo ou use copiar e colar
    }
notify-failed-not-sent =
    { $count ->
        [0] Os arquivos não foram enviados para “{ $name }”: esse computador não está conectado ou o envio de arquivos para ele está desativado
        [1] “{ $what }” não foi enviado para “{ $name }”: esse computador não está conectado ou o envio de arquivos para ele está desativado
       *[other] { $count } arquivos não foram enviados para “{ $name }”: esse computador não está conectado ou o envio de arquivos para ele está desativado
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Os arquivos não foram enviados para outro computador: esse computador não está conectado ou o envio de arquivos para ele está desativado
        [1] “{ $what }” não foi enviado para outro computador: esse computador não está conectado ou o envio de arquivos para ele está desativado
       *[other] { $count } arquivos não foram enviados para outro computador: esse computador não está conectado ou o envio de arquivos para ele está desativado
    }
notify-send-failed =
    { $count ->
        [0] Os arquivos não foram enviados: um arquivo não pôde ser lido ou mudou durante o envio
        [1] “{ $what }” não foi enviado: um arquivo não pôde ser lido ou mudou durante o envio
       *[other] { $count } arquivos não foram enviados: um arquivo não pôde ser lido ou mudou durante o envio
    }
notify-failed-other =
    { $count ->
        [0] Os arquivos não foram recebidos: veja o log do RoamKey para mais detalhes
        [1] “{ $what }” não foi recebido: veja o log do RoamKey para mais detalhes
       *[other] { $count } arquivos não foram recebidos: veja o log do RoamKey para mais detalhes
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Não é possível soltar arquivos aqui. Os arquivos foram salvos na pasta de recebidos
notify-failed-moved-away = O cursor saiu da posição de destino, então nada foi colocado no app. Os arquivos foram salvos na pasta de recebidos
notify-failed-input-changed = Houve um clique, um toque de tecla ou uma troca de janela durante a transferência, então nada foi colocado no app. Os arquivos foram salvos na pasta de recebidos
notify-failed-not-accepted = O app não confirmou o recebimento dos arquivos. Eles foram salvos na pasta de recebidos. Verifique o app e, se precisar, arraste-os de novo
notify-failed-elevated = Esta janela é executada como administrador e não aceita itens soltos. Os arquivos foram salvos na pasta de recebidos
notify-failed-folder-gone = A pasta original não existe mais, então nada foi colocado nela. Os arquivos foram salvos na pasta de recebidos
notify-failed-not-placed = Não foi possível colocar os arquivos na pasta original. Eles foram salvos na pasta de recebidos
notify-failed-no-room = Não há espaço suficiente no disco dessa pasta, então não foi possível colocar os arquivos nela. Eles foram salvos na pasta de recebidos

## The transfer window (macOS)

notify-window-waiting = Aguardando o outro computador enviar…
notify-window-received = Recebido: { $done }
notify-window-received-of = Recebido: { $done } de { $total }
notify-window-placing = Colocando em “{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] Os arquivos foram colocados em “{ $folder }”
        [1] “{ $what }” foi colocado em “{ $folder }”
       *[other] { $count } arquivos foram colocados em “{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] Os arquivos foram colocados no app
        [1] “{ $what }” foi colocado no app
       *[other] { $count } arquivos foram colocados no app
    }
notify-window-pasted =
    { $count ->
        [0] Os arquivos foram recebidos e colados
        [1] “{ $what }” foi recebido e colado
       *[other] { $count } arquivos foram recebidos e colados
    }
notify-window-cancelled =
    { $count ->
        [0] O recebimento dos arquivos foi cancelado
        [1] O recebimento de “{ $what }” foi cancelado
       *[other] O recebimento de { $count } arquivos foi cancelado
    }
notify-window-cancel = Cancelar
notify-window-reveal = Mostrar no Finder
notify-window-close = Fechar

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } link não foi transferido (links simbólicos não podem ser enviados para o Windows)
       *[other] { $count } links não foram transferidos (links simbólicos não podem ser enviados para o Windows)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } link não foi transferido (links simbólicos não podem ser enviados para o Windows); os outros arquivos foram recebidos
       *[other] { $count } links não foram transferidos (links simbólicos não podem ser enviados para o Windows); os outros arquivos foram recebidos
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } link não foi enviado (links simbólicos e junções não podem ser enviados para outros computadores)
       *[other] { $count } links não foram enviados (links simbólicos e junções não podem ser enviados para outros computadores)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } link não foi enviado (links simbólicos e junções não podem ser enviados para outros computadores); os outros arquivos foram enviados
       *[other] { $count } links não foram enviados (links simbólicos e junções não podem ser enviados para outros computadores); os outros arquivos foram enviados
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } nome inválido neste computador foi renomeado:
       *[other] { $count } nomes inválidos neste computador foram renomeados:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] e mais { $count }; veja o log do RoamKey
       *[other] e mais { $count }; veja o log do RoamKey
    }
notify-renamed-more-short =
    { $count ->
        [one] e mais { $count }
       *[other] e mais { $count }
    }

## Long text

notify-text-too-long = Este texto é longo demais para ser copiado para seus outros computadores ({ $size }; o limite é { $limit }). Salve-o como arquivo e copie o arquivo.
notify-text-peer-outdated = “{ $name }” precisa de uma versão mais recente do RoamKey para receber textos longos. Textos curtos continuam funcionando.
notify-text-peer-outdated-no-name = O outro computador precisa de uma versão mais recente do RoamKey para receber textos longos. Textos curtos continuam funcionando.
notify-text-failed = O texto longo copiado em “{ $name }” não chegou. Copie-o novamente.
notify-text-failed-no-name = O texto longo copiado em outro computador não chegou. Copie-o novamente.
notify-text-receiving = Recebendo texto longo de “{ $name }” ({ $size })…
notify-text-receiving-no-name = Recebendo texto longo de outro computador ({ $size })…
notify-text-ready = O texto longo chegou. Você já pode colá-lo.

## Other

notify-peer-unsupported = “{ $name }” ainda não oferece suporte à transferência de arquivos. Teclado, mouse e área de transferência de texto continuam funcionando.
notify-peer-unsupported-no-name = O outro computador ainda não oferece suporte à transferência de arquivos. Teclado, mouse e área de transferência de texto continuam funcionando.
notify-unnamed-files = Arquivo

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] { $count } tecla pressionada não chegou a “{ $name }”. Confira o que você digitou lá.
       *[other] { $count } teclas pressionadas não chegaram a “{ $name }”. Confira o que você digitou lá.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] { $count } tecla pressionada não chegou ao outro computador. Confira o que você digitou lá.
       *[other] { $count } teclas pressionadas não chegaram ao outro computador. Confira o que você digitou lá.
    }
