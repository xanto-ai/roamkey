---
title: "O arquivo de configuração do RoamKey: config.toml explicado"
description: Onde fica o config.toml, um exemplo para copiar, as quatro chaves de compartilhamento, Command como Control, cruzar com uma tecla modificadora e os endereços de conexão.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre o arquivo de configuração, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

O RoamKey lê o arquivo `$XDG_CONFIG_HOME/roamkey/config.toml` quando inicia e carrega os computadores listados nele. `$XDG_CONFIG_HOME` tem como padrão `~/.config/`; no Windows, as configurações ficam em `%LOCALAPPDATA%\RoamKey\`. Para criar o arquivo, copie o exemplo abaixo. As opções de uma conexão também podem ser definidas na janela de configurações.

## Exemplo de configuração

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` pode ser `left`, `right`, `top` ou `bottom`.

![Em config.toml, position indica de que lado do computador principal um computador está: com left em vez de right, o bloco dele fica do outro lado](/media/config-file.webp)

Os símbolos de tecla em `release_bind` têm os nomes usados em [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Esses nomes estão sujeitos a mudança.

## Chaves que o próprio RoamKey grava

A disposição feita na área de disposição é salva em uma tabela `[arrangement]` com uma `[[arrangement.cell]]` por computador (`fp`, `x`, `y`, `name`, `os`). O computador principal fica em `x = 0, y = 0`. O RoamKey reescreve a tabela sempre que a disposição muda, e cada computador mantém a própria versão dela, que o computador principal atualiza. Não a edite enquanto o RoamKey estiver em execução: uma alteração assim não tem efeito e é sobrescrita.

O RoamKey também grava algumas chaves por conta própria depois que você usa os recursos de computador principal e de entrada:

- no nível superior: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` e a tabela `[arrangement]`;
- nas conexões que ele criou: `fingerprint`, `managed`, `entered` e `cell`.

Normalmente você não as escreve à mão. Elas estão descritas em [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys).

## Padrões de compartilhamento

Toda conexão tem quatro chaves de compartilhamento. O texto da área de transferência e os arquivos são separados: cada sentido tem a própria chave, por computador.

| Chave | Onde | Significado |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | o texto que você copia aqui vai para este computador |
| `clipboard_receive` | `[[clients]]` | o texto copiado neste computador é aplicado aqui |
| `file_send` | `[[clients]]` | os arquivos que você copia ou arrasta aqui podem ir para este computador |
| `file_receive` | `[[clients]]` | os arquivos copiados ou arrastados neste computador podem chegar aqui |

As mesmas quatro chaves existem em cada entrada `[authorized_fingerprints."<fingerprint>"]`. Ali, `*_send` significa “para este computador, pela conexão de entrada dele” e `*_receive` significa “deste computador”. Como as duas pontas trabalham juntas está descrito em [Como funciona a sincronização da área de transferência](/docs/clipboard-sync/).

- **Conexões novas.** Uma conexão que você adiciona, e um computador que você autoriza, começa com as quatro chaves ativadas. A janela de configurações as mostra como **Compartilhar a área de transferência com o outro computador**, **Aceitar a área de transferência do outro computador**, **Enviar arquivos** e **Receber arquivos**. Autorizar um computador que já está autorizado apenas atualiza o nome dele; as chaves mantêm os valores.
- **Entradas existentes.** Uma entrada mantém os valores que tem em `config.toml`.
- **Arquivos escritos à mão.** Uma chave de área de transferência ausente conta como desativada. Uma chave de arquivo ausente segue a chave de área de transferência da mesma entrada: `file_send` segue `clipboard_send`, e `file_receive` segue `clipboard_receive`. Na primeira vez que o RoamKey salva o arquivo, ele grava as duas chaves de arquivo de forma explícita, true ou false, então as chaves de arquivo ficam independentes a partir daí. A forma curta `"<fingerprint>" = "name"` de `authorized_fingerprints` tem todas as chaves desativadas.

Desativar uma chave tem efeito imediato e é mantido depois de reiniciar.

![As quatro chaves de compartilhamento de uma conexão na janela “Configurações”: duas para a área de transferência e duas para arquivos, todas ativadas](/media/window-sharing.en.webp)

## Command como Control em um Mac

Em um Mac, cada cliente de saída tem uma chave opcional **Usar Command como Control**. Ela vem desativada. É útil quando o outro computador executa Windows ou Linux: Command+C, V, A e Z chegam lá como Ctrl+C, V, A e Z.

Isso é um apelido de mão única, não uma troca. A tecla Control física continua agindo como Control, enquanto Command deixa de agir como a tecla Super ou Windows do outro computador para esse cliente. No arquivo, defina `command_as_ctrl = true` na entrada `[[clients]]`. A chave é ignorada quando o computador que envia não executa macOS.

## Exigir um modificador para cruzar

Cada cliente de saída tem uma chave opcional **Exigir tecla modificadora para cruzar**. Quando ela está ativada, mover-se para a borda desse cliente não faz nada, a menos que a tecla modificadora escolhida esteja pressionada. Com a tecla pressionada, a travessia se comporta exatamente como a travessia automática. Funciona tanto a tecla da esquerda quanto a da direita.

Escolha Control, Alt/Option, Shift ou Super/Command/Windows na janela de configurações. No arquivo, as configurações na entrada `[[clients]]` são `require_crossing_modifier = true` e `crossing_modifier = "control"`, `"alt"`, `"shift"` ou `"super"`. O padrão é desativado, então os clientes existentes mantêm a travessia automática.

Em backends que informam quais teclas modificadoras estão pressionadas na borda, o RoamKey faz essa verificação antes de travar ou ocultar o cursor. Uma travessia bloqueada fica então parada na borda da tela local, sem uma captura e liberação breves. Essa verificação é ignorada por completo enquanto a chave está desativada.

## Computadores com mais de um endereço

Um computador com mais de um endereço, por exemplo um notebook ligado por cabo e por Wi-Fi ao mesmo tempo, anuncia o endereço de cada interface por mDNS. O RoamKey descobre todos sem nenhuma configuração. Fazê-los competir e usar o que se conectar primeiro pode levar a um caminho Wi-Fi lento, por isso você pode escolher.

A lista **Endereço de conexão** na janela de configurações mostra cada candidato com o endereço IP, o tipo de interface (Com fio ou Wi-Fi) e a latência. O tipo de interface é anunciado pelo outro computador; a latência vem de uma sondagem leve em segundo plano. A lista oferece:

- **Automático**: faz todos os candidatos competirem, com preferência pela interface principal anunciada por mDNS. Ele nunca muda sozinho.
- **Mais rápido** (o padrão): prefere o candidato alcançável de menor latência e permanece nele. Ele só muda quando o caminho ativo cai ou outro é muito mais rápido por um tempo sustentado. Mudar significa reconectar, e uma reconexão joga o cursor de volta para este computador. O RoamKey, por isso, espera uma hora depois da última vez que o cursor entrou nesse computador (até que a conexão seja substituída de qualquer modo) e muda no máximo uma vez a cada cinco minutos por computador. Este modo funciona em qualquer rede sem configuração.
- **Um endereço específico**: fixa a conexão nesse endereço IP somente na rede atual. A fixação permanece (não há failover silencioso). Ela está ligada a uma impressão digital da rede (o endereço MAC do gateway padrão), então uma fixação feita em casa não quebra a conexão em outra rede. Ali, o RoamKey volta ao `mode` básico.

`mode` é armazenado na entrada `[[clients]]`. As fixações por rede são armazenadas em uma tabela `network_locks`, indexada pela impressão digital da rede, apenas com endereços IP numéricos. Os endereços descobertos, a latência e os rótulos de interface são estado em tempo real e não são armazenados.
