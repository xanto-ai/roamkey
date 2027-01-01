---
title: Por que o texto que copiei não chegou ao outro computador?
description: "Quando o texto copiado não chega ao outro computador: um teste rápido e depois as causas, uma a uma, das chaves e dos apps excluídos aos textos longos e à porta TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t010
product: 0.19.5
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Geralmente por um destes motivos: os computadores não estavam conectados quando você copiou, uma chave da área de transferência está desativada em um deles, o app está na lista de apps excluídos, ou o texto é longo e exige algo mais. Primeiro, copie de novo uma única linha curta. Se ela chega ou não indica onde procurar.

## Comece com uma linha curta

Abra um editor de texto simples, copie algumas palavras, mova o cursor para o outro computador e cole lá.

![Uma linha de texto copiada em um Mac é colada em uma mensagem em um computador Windows](/media/clipboard.en.webp)

| O que acontece | Onde procurar |
| --- | --- |
| A linha curta chega, e o seu texto também quando você o copia de novo | A primeira cópia foi feita cedo demais. Veja “A cópia foi feita cedo demais” |
| A linha curta chega, um texto longo não | Veja “O texto é longo” |
| A linha curta chega, uma cópia de um app específico não | Veja “O app está excluído” e “Não era texto simples” |
| O texto chega em um sentido só | Veja “Uma chave está desativada” |
| Nada chega em nenhum dos dois sentidos | Veja “Os computadores não estão conectados” e depois “Uma chave está desativada” |

## Os computadores não estão conectados

O texto só passa entre computadores conectados. Olhe a janela do computador principal: o bloco do outro computador precisa dizer “Conectado”. Se ele diz “Conectando…”, “Desconectado” ou “Off-line”, resolva isso primeiro; [Os computadores não se encontram ou não se conectam](/guides/computers-cannot-connect/) mostra os passos.

![A janela do computador principal com quatro computadores ao redor dele: um está conectado, um está se conectando, um está desconectado e um está off-line](/media/window-offline.en.webp)

Um computador que ainda aguarda como um cartão em **Computadores aguardando para serem adicionados** também não recebe texto, e o computador principal ignora o que é copiado nele. Arraste o cartão para a disposição.

Quando você copia entre dois computadores controlados, o texto passa pelo computador principal. Os dois precisam estar conectados a ele.

## A cópia foi feita cedo demais

O RoamKey não envia depois o que perdeu. O texto precisa ser copiado de novo nestes casos:

- Você o copiou antes de adicionar o outro computador.
- Você o copiou enquanto o outro computador estava em repouso, off-line ou desconectado. Uma cópia assim não é guardada para depois, em nenhum dos dois sentidos.
- Você copiou duas coisas quase no mesmo instante. O RoamKey olha a área de transferência em intervalos, e duas cópias muito rápidas podem contar como uma só.

**Copie outra coisa entre uma cópia e outra.** O RoamKey não envia o mesmo texto curto duas vezes seguidas, mesmo que a primeira cópia nunca tenha chegado. Copie primeiro qualquer outra palavra, espere um segundo e depois copie o seu texto de novo. Isso vale para cada “copie de novo” desta página.

Há um caso especial. Se o computador principal se conectou sozinho a um computador em uma versão antiga, que ainda não perguntava sobre computadores novos, esse computador não recebe texto até que você tenha movido o cursor para ele uma vez.

## Uma chave está desativada

Cada sentido tem a própria chave, e os dois computadores precisam permiti-lo. Uma única chave desativada, em qualquer um dos lados, interrompe esse sentido e deixa o outro funcionando.

![Dois computadores com uma chave para cada sentido da área de transferência: quando uma é desativada, a cópia para em uma barreira, e o outro sentido continua aberto](/media/clipboard-direction.webp)

Estas são as chaves quando um computador é o principal e controla o outro:

| Sentido | No computador principal | No computador controlado |
| --- | --- | --- |
| Do computador principal para o computador controlado | **Compartilhar a área de transferência com o outro computador** | **Aceitar a área de transferência do outro computador** |
| Do computador controlado para o computador principal | **Aceitar a área de transferência do outro computador** | **Devolver a área de transferência ao outro computador** |

1. No computador principal, abra o menu do bloco do computador e escolha **Detalhes…**. As Configurações abrem com a linha dele expandida.
2. No computador controlado, abra as **Configurações** e expanda a linha do computador principal em Conexões de entrada.
3. Ative o que estiver faltando. A alteração vale na hora. Depois copie outra palavra e, em seguida, o seu texto de novo.

As conexões novas começam com todas elas ativadas. Mesmo assim, três coisas podem deixá-las desativadas: alguém as desativou, a conexão vem de uma versão anterior à 0.18.0 ou a entrada no `config.toml` foi escrita à mão. Em uma entrada assim, uma chave de área de transferência ausente conta como desativada. As chaves do arquivo estão listadas em [Padrões de compartilhamento](/docs/configuration/#sharing-defaults).

As chaves **Enviar arquivos** e **Receber arquivos** não têm influência sobre o texto.

## O app está excluído

O RoamKey pode manter as cópias de apps escolhidos no computador em que são feitas. Ele verifica qual app está em primeiro plano no momento em que você copia.

1. No computador em que você copiou, abra as **Configurações**.
2. Em Privacidade da área de transferência, escolha **Gerenciar**.
3. Se o app está na lista e não deveria estar, remova-o. Depois copie outra palavra e, em seguida, o seu texto de novo. A lista vale só para este computador; o outro tem a dele.

Em um Mac há um segundo motivo. Muitos gerenciadores de senhas marcam as próprias cópias como ocultas, e o RoamKey nunca as envia, mesmo quando o app não está na lista. Isso é intencional, e não há nada a consertar. A marca é uma [convenção entre apps para Mac](https://nspasteboard.org/).

## O texto é longo

Um texto com mais de alguns quilobytes segue outro caminho: o outro computador o busca pela conexão TCP criptografada que os arquivos também usam. Um texto curto não precisa de nada disso, e é por isso que uma linha curta pode chegar enquanto um documento longo não chega. Verifique três coisas.

- **A versão.** Os dois computadores precisam do RoamKey 0.19.2 ou posterior. Antes disso, textos longos se perdiam sem nenhuma mensagem.
- **A porta TCP.** O TCP usa o mesmo número da porta UDP do teclado e do mouse, 4252 se você não o mudou. Se só o UDP está aberto em um firewall, o cursor e os textos curtos funcionam e os textos longos não. A porta precisa estar aberta no computador controlado, para os dois sentidos. No Windows, a regra que o RoamKey adiciona também cobre o TCP. No Linux, `sudo roamkey firewall` abre apenas UDP, então libere você mesmo a porta TCP. Veja [Firewall e portas](/docs/command-line/#firewall-and-ports).
- **O tamanho.** Uma cópia pode conter até 100 MiB de texto. O que passar disso não é enviado. Salve-o como arquivo; entre Macs e computadores Windows, você pode [copiar o arquivo](/docs/copying-files/) em vez do texto.

As notificações ajudam a distinguir esses casos. Nenhuma delas cita a porta TCP, e se é o computador em que você copiou que tem a versão antiga, nada aparece.

| Notificação | Onde aparece | O que fazer |
| --- | --- | --- |
| “Este texto é longo demais para ser copiado para seus outros computadores” | Onde você copiou | Salve o texto como arquivo |
| “precisa de uma versão mais recente do RoamKey para receber textos longos” | Onde você copiou | Atualize o RoamKey no computador que ela cita |
| “não chegou. Copie-o novamente.” | Onde você quer colar | Copie de novo; se ela voltar, verifique a porta TCP |
| “Recebendo texto longo de” | Onde você quer colar | Espere. Em seguida aparece “O texto longo chegou. Você já pode colá-lo.” ou a mensagem de que ele não chegou |

Entre dois computadores controlados, todas as mensagens, menos a primeira, podem aparecer no computador principal em vez disso. No Windows e no Linux, essas notificações só aparecem enquanto o processo da janela do RoamKey está em execução, não quando apenas o serviço em segundo plano está.

O suporte a textos longos é novo e até agora só foi testado no macOS, ainda não em um computador Windows ou Linux real. O Linux tem alguns limites próprios: nele, o mesmo texto longo também não é enviado duas vezes seguidas, e sob X11 alguns programas podem não conseguir colar um texto muito longo. Veja [Textos longos](/docs/clipboard-sync/#long-text).

## Não era texto simples

O RoamKey sincroniza texto simples, e arquivos entre Macs e computadores Windows. Imagens, capturas de tela e formatação não são sincronizadas. Para enviar uma imagem entre Macs e computadores Windows, salve-a primeiro e depois copie o arquivo salvo no Finder ou no Explorador de Arquivos.

## Se ainda assim não chegar

Anote quais sistemas você usa, a versão em cada um, o sentido que falha e se uma linha curta chega. O RoamKey mantém um log em cada computador; [Linha de comando](/docs/command-line/) diz onde. Com esses detalhes, [abra uma issue no GitHub](https://github.com/xanto-ai/roamkey/issues). Não inclua o texto que você copiou se ele for privado.
