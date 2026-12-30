# Brazilian Portuguese: new versions of RoamKey.

## Card in the main window: titles
update-available = O RoamKey { $version } está disponível
update-behind = Alguns computadores têm uma versão mais antiga
update-preparing = Preparando o RoamKey { $version }…
update-waiting-files = Aguardando a chegada dos arquivos
update-blocked-one = “{ $name }” não está pronto
update-blocked-here = Este computador não está pronto
update-blocked-some =
    { $n ->
        [one] { $n } computador não está pronto
       *[other] { $n } computadores não estão prontos
    }
update-countdown =
    { $n ->
        [one] Instalação em { $n } segundo
       *[other] Instalação em { $n } segundos
    }
update-installing = Instalando o RoamKey { $version }…
update-done = Atualizado para o RoamKey { $version }
update-one-more-step = Atualizado, falta só um passo
update-not-all = Alguns computadores não foram atualizados
update-not-done = Não foi possível atualizar

## Card in the main window: explanations below the title
update-this-has = Este computador tem a versão { $version }
update-this-is-new = Este computador já tem a versão { $version }
update-count =
    { $n ->
        [one] { $n } de { $m } computadores será atualizado
       *[other] { $n } de { $m } computadores serão atualizados
    }
update-on-host = Atualize pelo computador principal “{ $name }”
update-by-hand = Para os computadores que você atualiza manualmente, baixe o instalador em “Página de download”
update-keep-working = Você pode continuar trabalhando. A instalação começa assim que tudo estiver pronto
update-keep-working-all = Você pode continuar trabalhando. A instalação só começa quando todos os computadores estiverem prontos
update-files-moving = A atualização continua quando todos os arquivos chegarem
update-nothing-installed = Nada foi instalado ainda
update-will-reopen = O RoamKey fecha e abre de novo sozinho; o teclado e o mouse param por um instante
update-started-by = Iniciada no computador principal “{ $name }”
update-all-done =
    { $n ->
        [2] Os dois computadores estão atualizados
        [one] { $n } computador está atualizado
       *[other] Todos os { $n } computadores estão atualizados
    }

## Card in the main window: list of computers
update-this-computer = Este computador
update-plan-update = Será atualizado
update-plan-current = Já está atualizado
update-plan-offline = Off-line, não será atualizado desta vez
update-plan-too-old = Versão antiga demais para se atualizar sozinha; atualize manualmente
update-plan-platform = Neste sistema, atualize manualmente; veja como em “Página de download”
update-plan-disk-image = Primeiro mova o RoamKey para a pasta “Aplicativos” e depois abra-o de lá
update-plan-not-writable = O RoamKey não pode ser substituído onde está; atualize manualmente
update-plan-not-installed = Não foi instalado com o instalador; atualize manualmente
update-plan-there = Atualize naquele computador
update-stage-idle = Aguardando
update-stage-downloading = Baixando, { $n }%
update-stage-checking = Verificando o download
update-stage-ready = Pronto
update-stage-installing = Instalando
update-stage-done = Atualizado
update-rolled-back = Não atualizado; a versão antiga voltou
update-needs-permission = Atualizado, mas o teclado e o mouse ainda não funcionam. Naquele computador, siga os passos que o RoamKey mostra para permitir o uso de novo
update-needs-permission-here = Atualizado, mas o teclado e o mouse ainda não funcionam. Siga os passos que o RoamKey mostra para permitir o uso de novo

## Why something did not work
update-error-no-info = Sem resposta do GitHub, do Gitee e do roamkey.ai. Verifique a conexão com a internet
update-error-bad-info = As informações recebidas sobre novas versões não são confiáveis e não foram usadas. Tente de novo mais tarde
update-error-not-offered = Esta versão foi retirada e não pode mais ser instalada
update-error-download = O download não foi concluído. Verifique a conexão com a internet
update-error-corrupt = O arquivo baixado não é o correto, por isso não foi instalado
update-error-publisher = O app baixado não é dos criadores do RoamKey, por isso não foi instalado
update-error-no-space = Espaço livre insuficiente
update-error-not-writable = Sem permissão para substituir o RoamKey; atualize manualmente
update-error-system-too-old = O sistema operacional é antigo demais para esta versão
update-error-install = Não foi possível instalar; a versão antiga continua em uso
update-error-did-not-start = A nova versão não abriu, por isso a antiga voltou
update-error-busy = Já há outra atualização em andamento
update-error-interrupted = O RoamKey foi fechado ou o computador foi desligado no meio da atualização
update-error-offline = O computador ficou off-line
update-error-missing = Não se conectou de novo desde a atualização. Verifique se ele está ligado e se o RoamKey está aberto
update-error-other = Ocorreu um problema inesperado. Tente de novo

## Card in the main window: buttons
update-start = Atualizar
update-start-all = Atualizar todos
update-skip = Pular esta versão
update-whats-new = Novidades
update-details = Detalhes
update-less = Mostrar menos
update-page = Página de download
update-retry = Tentar de novo
update-without-failed = Atualizar os outros primeiro
update-cancel = Cancelar
update-dismiss = Entendi

## Settings window, "About" group
update-auto-title = Procurar novas versões automaticamente
update-auto-hint = Acessa o GitHub, o Gitee e o roamkey.ai uma vez por dia. Nada sobre você é enviado.
update-check-title = Nova versão
update-check-button = Procurar agora
update-view = Ver
update-check-never = Nenhuma busca feita ainda
update-checking = Procurando…
update-up-to-date = Você tem a versão mais recente
update-check-failed = Não foi possível procurar uma nova versão

## System notifications, once per version while the window is closed
update-notify-available = O RoamKey { $version } está disponível. Abra o RoamKey para atualizar.
update-notify-on-host = O RoamKey { $version } está disponível. Atualize pelo computador principal “{ $name }”.
