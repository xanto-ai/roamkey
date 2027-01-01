---
title: Executar o RoamKey pela linha de comando ou como serviço em segundo plano
description: Os comandos roamkey para a janela, a interface de linha de comando e o modo daemon, as portas do firewall, o serviço do systemd e onde ficam os logs.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre a linha de comando, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Executar `roamkey` abre a janela. `roamkey cli` dá acesso aos comandos da interface de linha de comando, e `roamkey daemon` mantém o RoamKey em execução em segundo plano sem janela, por exemplo como um serviço do systemd. O RoamKey sempre grava o log em um arquivo, então há um registro mesmo quando ele foi iniciado sem um terminal.

## Abrir a janela

Por padrão, o frontend GTK abre quando você executa `roamkey`. Os passos a partir daí estão em [Como configurar o RoamKey](/docs/getting-started/): abra o RoamKey em todos os computadores, clique em **Usar como computador principal** no que tem o teclado e o mouse e arraste cada computador que você reconhecer da seção **Computadores aguardando para serem adicionados** para a disposição.

Se a descoberta não encontrar um computador, adicione-o pelo endereço IP nas **Configurações**; veja [Adicionar um computador](/docs/adding-a-computer/#add-a-computer-by-ip-address). As impressões digitais autorizadas podem ficar no arquivo de configuração; veja [O arquivo de configuração](/docs/configuration/).

Para iniciar sem a janela principal, execute `roamkey --hidden`; veja [Abrir ao fazer login](/docs/installation/#launch-at-login).

## Interface de linha de comando

Passe `cli` como argumento para acessar a interface de linha de comando. Para listar os comandos disponíveis:

```sh
roamkey cli help
```

![Três comandos digitados em um terminal: roamkey cli help, roamkey firewall e roamkey daemon](/media/terminal-commands.webp)

Para saber como usar um comando específico:

```sh
roamkey cli <cmd> help
```

Não há equivalente na linha de comando para adicionar ou dispensar um computador novo; isso é feito na janela do computador principal.

Um limite conhecido: no Windows, um comando enviado com `roamkey cli` pode se perder.

## Modo daemon

O RoamKey pode ser iniciado em modo daemon para mantê-lo em execução em segundo plano, por exemplo em um serviço do systemd. Use o subcomando `daemon`:

```sh
roamkey daemon
```

## No Windows

`roamkey.exe` é um aplicativo com interface gráfica, então ele só imprime no terminal quando você lhe dá algo para fazer: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Um `roamkey.exe` simples digitado em um prompt fica em silêncio e desanexado, então fechar esse terminal não leva o app junto. Defina `ROAMKEY_LOG_LEVEL` (por exemplo como `debug`) para fazer uma inicialização gráfica registrar no terminal mesmo assim.

Como em qualquer programa gráfico do Windows, o prompt volta imediatamente e não espera o comando terminar.

Com apenas `roamkey daemon` em execução, os avisos do Windows não são mostrados, porque eles são balões da bandeja do app RoamKey.

## Firewall e portas

Se um computador ainda não aparecer, verifique se a porta UDP `4252` (ou a que você escolheu) está aberta no seu firewall. Copiar arquivos e textos longos entre computadores também exige o mesmo número de porta aberto para TCP. A descoberta automática precisa ainda que o multicast (mDNS) passe pela rede local.

No Windows, o RoamKey adiciona a regra do firewall sozinho; veja [Instalar o RoamKey](/docs/installation/#windows). No Linux, execute `sudo roamkey firewall`. Com ufw ou firewalld, ele adiciona a regra sozinho; com nftables ou iptables, ele só mostra o comando, e você mesmo o executa. Ele abre apenas UDP. Para textos longos, libere você mesmo também o mesmo número de porta em TCP.

## Serviço do systemd

Para iniciar o RoamKey automaticamente com uma sessão gráfica, use o [arquivo de serviço do systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) do código-fonte. Copie o arquivo para `~/.config/systemd/user/` e ative o serviço:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Verifique se `ExecStart=/usr/bin/roamkey daemon` no arquivo aponta para o binário `roamkey` real. Altere-o se o binário não estiver em `/usr/bin`, por exemplo quando você o instalou à mão.

Escolher **Encerrar RoamKey** na bandeja do Linux interrompe o serviço de usuário em execução sem desativá-lo. Um serviço ativado, portanto, inicia de novo automaticamente na próxima sessão gráfica.

## Logs

O RoamKey sempre grava o log em um arquivo, além do stderr. Há um registro para inspecionar mesmo quando o app foi iniciado pelo Dock, pelo Finder, por um item de login ou pelo menu Iniciar, onde o stderr é descartado.

| Sistema | Diretório |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (padrão `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

O serviço em segundo plano grava `roamkey.log` e a janela grava `roamkey-gui.log`. Cada arquivo é rotacionado aos 20 MiB e mantém três gerações mais antigas (`roamkey.log.1` é a mais recente), então os logs nunca usam mais que cerca de 160 MiB no total. As falhas vão para `panic.log` no mesmo diretório; no Windows, é `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Duas variáveis de ambiente mudam isso:

- `ROAMKEY_LOG_LEVEL` define o filtro, na sintaxe do `env_logger`. O padrão é `info`, mais `debug` para o código que trata a travessia de uma borda e a passagem do papel de computador principal (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` desativa o arquivo e registra apenas no stderr.
