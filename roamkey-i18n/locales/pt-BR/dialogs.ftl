# Brazilian Portuguese: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Configurar RoamKey
perm-accessibility-title = Acessibilidade
perm-accessibility-hint = Permite que o RoamKey mova o cursor e digite neste Mac enquanto você o controla de outro computador.
perm-open-settings = Abrir Ajustes
perm-input-monitoring-title = Monitoração de Entrada
perm-input-monitoring-hint = Permite que o RoamKey acompanhe o teclado e o mouse deste Mac para que eles possam passar para os seus outros computadores.
perm-restart-explain = A permissão “Acessibilidade” está ativada, e é tudo de que o RoamKey precisa para funcionar. Clique em “Reiniciar RoamKey” para começar a usá-lo; você pode ativar “Monitoração de Entrada” depois.
perm-restart = Reiniciar RoamKey
perm-headline-missing =
    { $n ->
        [one] O RoamKey precisa de mais { $n } permissão
       *[other] O RoamKey precisa de mais { $n } permissões
    }
perm-summary-waiting = O macOS só permite ativá-las manualmente. Em cada item que ainda não esteja permitido, clique em “Abrir Ajustes” e ative o RoamKey.
perm-footer-waiting = Esta janela se atualiza sozinha. Quando tudo estiver permitido, o RoamKey reinicia automaticamente.
perm-headline-all-allowed = Tudo está permitido
perm-summary-checking = Verificando novamente…
perm-headline-all-set = Tudo pronto
perm-summary-relaunching = Todas as permissões foram concedidas. O RoamKey está reiniciando para que elas entrem em vigor…
perm-headline-restarting = Reiniciando RoamKey
perm-summary-relaunching-ax = A permissão “Acessibilidade” está ativada. O RoamKey está reiniciando para que ela entre em vigor…
perm-summary-reopen-all = Todas as permissões foram concedidas. Encerre o RoamKey e abra-o de novo para que elas entrem em vigor.
perm-footer-cannot-restart = Esta cópia do RoamKey não consegue reiniciar sozinha.
perm-headline-almost-done = Quase pronto
perm-summary-reopen-ax = A permissão “Acessibilidade” está ativada. Encerre o RoamKey e abra-o de novo para que ela entre em vigor.
perm-allowed = Permitida
perm-not-allowed = Não permitida

## Lock recovery window (macOS only)

lock-hide = Ocultar
lock-hide-tooltip = Oculta esta orientação; ela não altera o estado de bloqueio do Mac
lock-locked-title = O Mac está bloqueado
lock-locked-instructions = O RoamKey pausou o encaminhamento e devolveu o teclado ao Mac. Use o teclado conectado fisicamente ao Mac: pressione Shift uma vez para reativar a tela sem digitar nenhum caractere e aguarde. Se esta janela ainda indicar bloqueio, digite a senha do seu Mac nesse mesmo teclado e pressione Return.
lock-locked-assurance = Nada é digitado aqui. O RoamKey nunca lê, armazena nem envia a sua senha.
lock-locked-status = Aguardando a confirmação do desbloqueio…
lock-unavailable-title = Estado do Mac indisponível
lock-unavailable-instructions = O RoamKey não consegue mais confirmar o estado de bloqueio do Mac. Não digite a sua senha enquanto esta mensagem for exibida. Mude o monitor para o Mac, use o Touch ID ou o Apple Watch, ou use a sua chave seletora de entrada de hardware.
lock-unavailable-assurance = O RoamKey nunca vai pedir nem transmitir a senha do seu Mac.
lock-unavailable-status = Aguardando o Mac se reconectar…
lock-unlocked-title = O Mac está desbloqueado
lock-unlocked-instructions = Mova o cursor para além da borda de tela configurada para iniciar uma nova sessão de encaminhamento.
lock-unlocked-assurance = A captura anterior não foi retomada automaticamente.
lock-unlocked-status = Desbloqueio confirmado
lock-peer-source = Estado autenticado de { $addr }

## Windows for adding and confirming a computer

authorize-title = Computador não autorizado
authorize-explain = Um computador não autorizado está tentando se conectar. Deseja autorizá-lo?
fingerprint-sha256 = Impressão digital SHA-256
fingerprint-title = Adicionar impressão digital do certificado
fingerprint-explain = A impressão digital do certificado identifica cada computador de forma única.
fingerprint-where = Você a encontra na seção `Geral` do computador que quer conectar.
fingerprint-description = Descrição
fingerprint-confirm = Confirmar

## Clipboard privacy window

privacy-suppressed-hint = Quando o app em primeiro plano neste computador corresponder a uma entrada abaixo, o conteúdo da área de transferência dele não será enviado aos outros computadores.
privacy-empty = Nenhum app excluído ainda — adicione um abaixo.
privacy-add-title = Adicionar um app
privacy-add-button = Adicionar à lista de exclusão
privacy-app-picker-title = App
privacy-pick-hint = Escolha um app em execução para excluí-lo.
privacy-remove-tooltip = Remover da lista de exclusão
