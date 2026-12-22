# Brazilian Portuguese: settings window, release shortcut and language setting.

language-save-failed = Não foi possível salvar o idioma escolhido
language-title = Idioma
language-follow-system = Igual ao sistema

## Settings window, warnings at the top

settings-capture-status-title = Estado da leitura e execução de entrada
settings-capture-disabled-title = Leitura de entrada deste computador desativada
settings-capture-disabled-hint = Necessária para as conexões de saída (este computador controla outro) e de entrada (outro controla este).
settings-emulation-disabled-title = Execução de entrada neste computador desativada
settings-emulation-disabled-hint = Necessária para as conexões de entrada (outro computador controla este).
settings-reenable = Reativar
settings-relaunch-required-title = É preciso reiniciar
settings-relaunch-required-hint = Permissão “Acessibilidade” concedida: reinicie para ativar a leitura e a execução de entrada.
settings-relaunch = Reiniciar
settings-grant-hint = Conceda a permissão de “Acessibilidade” para ativar.
settings-grant = Conceder
settings-relaunch-manually = Encerre o RoamKey e abra-o de novo.

## Settings window, "General" group

settings-general-title = Geral
settings-hostname-port-title = Nome do host e porta
settings-hostname-unknown = Não foi possível determinar o nome do host
settings-fingerprint-title = Impressão digital do certificado
settings-launch-at-login = Abrir ao fazer login
settings-launch-at-login-hint = Inicia o RoamKey em segundo plano quando você faz login
settings-port-failed = A porta não foi alterada: { $detail }

## Settings window, "Outgoing Auto-Release" group
##
## While this computer controls another one, the pointer comes back when it is pushed against
## the edge of the other screen for a while.

settings-auto-release-title = Liberação automática ao controlar outro computador
settings-auto-release-hint = Liberação de reserva para quando o outro computador não consegue avisar que o cursor chegou à borda da tela dele, normalmente porque essa tela está bloqueada. Não afeta computadores que liberam o cursor por conta própria; o atalho para liberar o cursor continua funcionando nos dois casos.
settings-release-threshold-title = Limite de liberação
settings-release-threshold-hint = Pixels que é preciso continuar empurrando contra a borda de entrada antes que a liberação automática seja acionada.
settings-threshold-disabled = Desativado
settings-threshold-px = { $n } px
settings-threshold-off = Desligado

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Conexões de saída
settings-add = Adicionar
settings-no-connections-title = Nenhuma conexão
settings-no-connections-hint = Adicione um novo computador com o botão +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Conexões de entrada
settings-authorize = Autorizar
settings-no-devices-title = Nenhum computador registrado
settings-no-devices-hint = Autorize um novo computador com o botão “Autorizar”.

## Settings window, "Network Discovery" group

settings-discovery-title = Descoberta de rede
settings-discovery-hint = Anuncia (e consome) registros do Bonjour para que os computadores possam escolher a interface preferida do sistema em computadores com várias conexões de rede. Desative em redes em que o multicast mDNS seja bloqueado por firewall.
settings-mdns-title = Descoberta mDNS
settings-mdns-hint = Usa _roamkey._udp.local. para sugerir a ordem dos serviços.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Privacidade da área de transferência
settings-clipboard-privacy-hint = Os apps desta lista nunca compartilham a área de transferência com outros computadores; útil para gerenciadores de senhas e outras ferramentas cuja área de transferência você não quer sincronizar.
settings-suppressed-apps = Apps excluídos
settings-apps-count =
    { $n ->
        [one] { $n } app
       *[other] { $n } apps
    }
settings-manage = Gerenciar

## Settings window, "Release Shortcut" group

shortcut-title = Atalho de liberação
shortcut-hint = Mantenha este atalho pressionado para liberar o cursor e devolvê-lo a este computador enquanto outro computador o tem capturado. Clique no botão que mostra as teclas e pressione uma nova combinação para alterá-lo.
shortcut-release-title = Liberar o mouse
shortcut-release-hint = Padrão: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Clique e pressione uma combinação de teclas para definir o atalho de liberação. Esc cancela.
shortcut-click-to-set = Clique para definir
shortcut-press = Pressione um atalho…

## Settings window, "About" group

settings-about-title = Sobre
settings-version-title = Versão
settings-version-value = { $version } · build { $commit }
settings-copy-version-tooltip = Copiar os detalhes completos da versão
settings-built-title = Data da compilação
settings-source-title = Código-fonte

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac desbloqueado. Cruze a borda de tela configurada para retomar o encaminhamento.
settings-local-unsupported = { $name } copiou arquivos, mas este computador ainda não oferece suporte à transferência de arquivos.
settings-local-unsupported-no-name = Outro computador copiou arquivos, mas este computador ainda não oferece suporte à transferência de arquivos.
