# Brazilian Portuguese: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Usar como computador principal
home-hint = O computador principal é o que tem o teclado e o mouse
home-status-waiting = Aguardando o computador principal…
home-no-network = Sem conexão com uma rede
home-discovering = Procurando computadores por perto…
home-found-count =
    { $n ->
        [one] { $n } computador encontrado
       *[other] { $n } computadores encontrados
    }
home-found-awaiting =
    { $n ->
        [one] { $n } novo computador encontrado; arraste-o para a disposição para adicioná-lo
       *[other] { $n } novos computadores encontrados; arraste-os para a disposição para adicioná-los
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } novos computadores encontrados; { $m } aguardando para ser adicionado
       *[other] { $n } novos computadores encontrados; { $m } aguardando para serem adicionados
    }
home-none-new = Nenhum computador novo por perto
home-troubleshoot-title = Nenhum outro computador encontrado
home-troubleshoot-1 = Verifique se eles estão na mesma rede que este computador
home-troubleshoot-2 = Verifique se o RoamKey está aberto neles
home-troubleshoot-3 = Você também pode adicionar um pelo endereço IP
home-discover-button = Procurar

## Host screen

host-pending-title = Computadores aguardando para serem adicionados
host-pending-admit = Adicionar
host-pending-dismiss = Não adicionar
host-pending-card-label = { $name }, aguardando para ser adicionado. Arraste-o para a disposição para adicioná-lo ou pressione Enter para abrir o menu
host-pending-drag-hint = Solte-o sobre a disposição acima para adicioná-lo; solte-o em qualquer outro lugar para cancelar
host-pending-drop-hint = Solte para adicioná-lo onde está o contorno tracejado
host-connected-count =
    { $n ->
        [one] { $n } conectado
       *[other] { $n } conectados
    }
host-stop = Deixar de ser o computador principal
host-badge = Computador principal
host-owner-line = { $name } · { $addr }
host-details = Detalhes…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Conectado ao computador principal
controlled-hint = Teclado, mouse, área de transferência e arquivos são compartilhados
controlled-host-offline = O computador principal está off-line
controlled-disconnect = Desconectar

## Choosing and joining a host

choose-host-prompt = Há vários computadores principais por perto. Escolha um
choose-join = Conectar
stranger-host-prompt = “{ $name }” quer controlar este computador. Prefere se conectar a ele?
stranger-host-decline = Não conectar
reconnect-host = Reconectar a “{ $name }”

## Settings

settings-open = Configurações
settings-ask-before-join = Perguntar antes de se conectar a um computador principal
settings-ask-before-join-hint = Quando ativado, este computador pergunta a você antes que um computador principal possa controlá-lo

## Main window and computer status

app-title = RoamKey
device-status-connected = Conectado
device-status-connecting = Conectando…
device-status-offline = Off-line
device-status-disconnected = Desconectado
device-status-waiting-confirm = Aguardando o outro aceitar
controlled-connecting = Aguardando o computador principal se conectar
controlled-approve-hint = Em “{ $name }”, arraste este computador para a disposição
device-status-waiting-approval = Aguardando adição
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Arraste os computadores para refletir como eles estão dispostos na sua mesa
arrange-step-left = Mover para a esquerda
arrange-step-right = Mover para a direita
arrange-step-up = Mover para cima
arrange-step-down = Mover para baixo
arrange-identify = Identificar
arrange-remove = Remover
arrange-no-room = Não há espaço nesse lado
arrange-fit = Ajustar à janela
arrange-remove-title = Remover “{ $name }”?
arrange-remove-explain = Ele volta para a tela inicial dele. Depois que você clicar em “Procurar”, ele aparece de novo e você pode arrastá-lo para a disposição para adicioná-lo outra vez.
arrange-remove-cancel = Cancelar
device-unreachable = Há um computador off-line no caminho; não dá para alcançar este agora

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, computador principal
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posição à direita e { $m } posição abaixo do computador principal
           *[other] { $n } posição à direita e { $m } posições abaixo do computador principal
        }
       *[other] { $m ->
            [one] { $n } posições à direita e { $m } posição abaixo do computador principal
           *[other] { $n } posições à direita e { $m } posições abaixo do computador principal
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posição à direita e { $m } posição acima do computador principal
           *[other] { $n } posição à direita e { $m } posições acima do computador principal
        }
       *[other] { $m ->
            [one] { $n } posições à direita e { $m } posição acima do computador principal
           *[other] { $n } posições à direita e { $m } posições acima do computador principal
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] { $n } posição à esquerda e { $m } posição abaixo do computador principal
           *[other] { $n } posição à esquerda e { $m } posições abaixo do computador principal
        }
       *[other] { $m ->
            [one] { $n } posições à esquerda e { $m } posição abaixo do computador principal
           *[other] { $n } posições à esquerda e { $m } posições abaixo do computador principal
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] { $n } posição à esquerda e { $m } posição acima do computador principal
           *[other] { $n } posição à esquerda e { $m } posições acima do computador principal
        }
       *[other] { $m ->
            [one] { $n } posições à esquerda e { $m } posição acima do computador principal
           *[other] { $n } posições à esquerda e { $m } posições acima do computador principal
        }
    }
tile-position-right =
    { $n ->
        [1] à direita do computador principal
        [one] { $n } posição à direita do computador principal
       *[other] { $n } posições à direita do computador principal
    }
tile-position-left =
    { $n ->
        [1] à esquerda do computador principal
        [one] { $n } posição à esquerda do computador principal
       *[other] { $n } posições à esquerda do computador principal
    }
tile-position-below =
    { $n ->
        [1] abaixo do computador principal
        [one] { $n } posição abaixo do computador principal
       *[other] { $n } posições abaixo do computador principal
    }
tile-position-above =
    { $n ->
        [1] acima do computador principal
        [one] { $n } posição acima do computador principal
       *[other] { $n } posições acima do computador principal
    }

## Taking over as host

takeover-button = Tornar este computador o principal
takeover-in-progress = Assumindo o controle…
takeover-failed-no-answer = Não foi possível assumir: o computador principal não respondeu
takeover-failed-denied = Não foi possível assumir: o computador principal recusou
takeover-host-offline = O computador principal está off-line. Desconecte primeiro e depois torne este computador o principal
takeover-host-too-old = O RoamKey do computador principal é antigo demais
takeover-busy = O computador principal está transferindo o controle para outro computador
follow-host-prompt = O computador principal transferiu o controle para “{ $name }”. Deseja se conectar a ele?
