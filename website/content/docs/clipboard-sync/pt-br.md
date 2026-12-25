---
title: Como funciona a sincronização da área de transferência entre os computadores
description: O que a sincronização da área de transferência do RoamKey envia, a chave de cada sentido e de cada computador, como deixar os gerenciadores de senhas de fora e os limites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre a sincronização da área de transferência, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.2
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Copie texto em um computador e cole em outro: o RoamKey sincroniza a área de transferência nos dois sentidos entre os computadores conectados. Ele cobre texto simples de até 100 MiB por cópia e, no macOS e no Windows, também arquivos e pastas. As conexões novas vêm com ela ativada, e cada sentido pode ser desativado para cada par de computadores.

![Texto copiado em um Mac é colado em uma janela em um computador Windows](/media/clipboard.en.webp)

## O que é sincronizado

- **Texto** no macOS, no Windows e no Linux. Ele é enviado assim que você o copia.
- **Arquivos e pastas** no macOS e no Windows. Eles só são enviados quando você cola; veja [Copiar e arrastar arquivos](/docs/copying-files/).

O texto da área de transferência também chega a computadores que não estão ao lado do computador principal na disposição. Um computador que ainda aguarda para ser adicionado não recebe nada; veja [Adicionar um computador](/docs/adding-a-computer/).

## Uma chave para cada sentido

Cada sentido é controlado separadamente, e as duas pontas precisam permiti-lo para que o texto da área de transferência flua nesse sentido.

| Sentido | Chave em `config.toml` | Onde | Na janela de configurações |
| --- | --- | --- | --- |
| Saída | `clipboard_send` | cada entrada `[[clients]]` | **Compartilhar a área de transferência com o outro computador** |
| Entrada | `clipboard_receive` | cada entrada `[authorized_fingerprints]` | **Aceitar a área de transferência do outro computador** |

Com `clipboard_send` ativada, o que você copia neste computador vai para esse outro computador. Com `clipboard_receive` ativada, o texto da área de transferência desse outro computador é aplicado à área de transferência deste computador.

![Cada direção da área de transferência tem a própria chave: com uma delas desativada, as cópias deixam de passar nessa direção e continuam chegando na outra](/media/clipboard-direction.webp)

Os arquivos têm o seu próprio par de chaves, `file_send` e `file_receive`, nos mesmos dois lugares. O texto é avaliado pelas chaves `clipboard_*` e os arquivos pelas chaves `file_*`, então desativar os arquivos deixa a sincronização de texto funcionando, e vice-versa. As duas pontas são verificadas em cada sentido.

Em um `config.toml` escrito à mão, uma chave de área de transferência ausente conta como desativada, e uma chave de arquivo ausente segue a chave de área de transferência. Os padrões das conexões novas estão em [Padrões de compartilhamento](/docs/configuration/#sharing-defaults).

## Área de transferência de um computador controlado

Um computador que é apenas controlado não tem uma entrada `[[clients]]` para o computador que o controla. Ele ainda pode enviar a própria área de transferência: as cópias dele voltam pela conexão de entrada que o controlador já tem. Um computador no meio pode, assim, conduzir os outros, e você não precisa configurar cada computador como cliente de todos os outros. As duas pontas permitem:

- **Computador controlado**: `clipboard_send = true` na entrada `[authorized_fingerprints]` do controlador (na janela de configurações: **Devolver a área de transferência ao outro computador**).
- **Controlador**: `clipboard_receive = true` na entrada `[[clients]]` desse computador (na janela de configurações: **Aceitar a área de transferência do outro computador**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

O controlador aplica o texto e o repassa aos outros computadores com que compartilha a área de transferência, de modo que todos os computadores acabam com a mesma área de transferência. As cópias feitas no computador controlado só são enviadas enquanto o controlador está conectado. Uma cópia feita durante a desconexão não entra em fila.

## Deixar apps de fora da área de transferência

Uma lista de exclusão marca aplicativos cujo conteúdo da área de transferência nunca deve ser enviado adiante, como gerenciadores de senhas, editores sensíveis ou o Apple Messages. O RoamKey verifica o app que está em primeiro plano no momento da cópia.

Na janela de configurações, abra **Privacidade da área de transferência → Gerenciar**. Ela tem um seletor com busca dos apps em execução neste computador, com nome e ícone, e uma lista dos apps excluídos agora, cada um removível com um clique.

![A janela “Privacidade da área de transferência” com dois apps excluídos e um seletor para adicionar outro](/media/window-clipboard-privacy.en.webp)

No `config.toml` a lista é `clipboard_suppress_apps`, com um espaço para cada sistema:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Cada computador lê e grava somente o espaço do próprio sistema e deixa os outros intactos. Um único arquivo de configuração pode, portanto, ser usado em vários computadores, por exemplo por meio de um repositório de dotfiles, sem que um computador grave os identificadores dele no espaço errado.

## Exclusão automática no macOS

Além da sua lista, o RoamKey no macOS deixa de fora o conteúdo da área de transferência que traz o tipo [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). Essa é a convenção da comunidade usada por 1Password, Bitwarden, KeePassXC e a maioria dos gerenciadores de senhas modernos, então as cópias deles são excluídas sem uma entrada na lista.

## Três ou mais computadores

Toda cópia que o RoamKey envia leva a impressão digital do certificado do computador de onde veio. O RoamKey se lembra da origem e do conteúdo de cada cópia por 1 segundo e não repassa a mesma de novo. Com três ou mais computadores, uma cópia não volta ao ponto de partida: de A para B e para C, ela não retorna a A.

## Textos longos

Copiar textos longos é novo. Até agora, isso só foi testado no macOS, ainda não no Windows nem no Linux.

Um texto curto viaja junto com o anúncio da cópia. Um texto com mais de alguns quilobytes é buscado imediatamente pelo outro computador, pela mesma conexão TCP criptografada que os arquivos usam. Isso funciona nestas condições:

- **Os dois computadores precisam de uma versão com suporte a textos longos.** Um computador com uma versão mais antiga continua recebendo textos curtos.
- **A porta TCP precisa estar acessível.** Ela tem o mesmo número da porta UDP da entrada, `4252` por padrão; veja [Firewall e portas](/docs/command-line/#firewall-and-ports).
- **Só contam as chaves da área de transferência.** Os textos longos seguem `clipboard_send` e `clipboard_receive`, não as chaves dos arquivos.

Uma notificação avisa quando um texto passa do limite, quando um computador conectado usa uma versão antiga demais para textos longos e quando um texto longo não chegou. Durante uma transferência lenta, uma notificação diz que o texto está sendo recebido e a seguinte, que você já pode colá-lo. No Windows e no Linux, essas notificações precisam que o processo da janela do RoamKey esteja em execução; apenas com o serviço em segundo plano elas não são mostradas, e o log diz somente que um aviso não foi mostrado, sem o texto dele.

No Linux, os textos longos têm ainda alguns limites próprios:

- A área de transferência é lida por inteiro duas vezes por segundo enquanto contém um texto longo, porque o Linux não oferece uma forma barata de notar uma mudança.
- Copiar de novo o mesmo texto longo não o envia outra vez. Copie outra coisa entre uma cópia e outra.
- A lista de exclusão é verificada depois que o texto foi lido, então não saia de um app da lista logo depois de copiar um texto longo.
- Sob X11, alguns programas podem não conseguir colar textos muito longos. O que conta é o tamanho máximo de requisição do servidor X, muitas vezes em torno de 16 MiB.

## Limites

- **Somente texto e arquivos**, e arquivos apenas no macOS e no Windows. Imagens e texto formatado (RTF, HTML) não são sincronizados, nem uma área de transferência que guarda vários formatos ao mesmo tempo.
- **Texto de até 100 MiB por cópia.** Um texto mais longo não é enviado, e uma notificação avisa isso. A área de transferência do computador em que você copiou não é afetada.
- **Somente UTF-8.** Sequências de bytes inválidas são rejeitadas.
- **Cópias muito rápidas podem contar como uma só.** O RoamKey percebe uma mudança verificando a área de transferência em intervalos, porque o macOS não tem um evento nativo para isso. Duas cópias feitas em sucessão muito rápida, dentro de uma verificação, podem ser unidas.
- **Conexões de uma versão anterior.** Uma conexão que o computador principal criou automaticamente em uma versão que ainda não perguntava sobre computadores novos não recebe texto da área de transferência até que o cursor tenha passado uma vez para esse computador. Veja [Como o RoamKey criptografa a conexão](/docs/encryption/#connections-from-earlier-versions).
