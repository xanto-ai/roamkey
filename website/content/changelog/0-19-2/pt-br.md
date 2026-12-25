---
title: RoamKey 0.19.2
description: Arraste um novo computador para o lugar, copie textos de até 100 MiB, receba arquivos em segundo plano no Mac e digite com conexão ruim sem perder teclas.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: As palavras RoamKey 0.19.2 ao lado do logotipo do RoamKey
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

O RoamKey 0.19.2 foi lançado em 25/12/2026. Ele melhora quatro coisas: adicionar um computador, copiar textos longos, receber arquivos em um Mac e digitar com uma conexão ruim. A versão pública anterior era a 0.19.0.

O [registro de alterações no código-fonte](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) também lista uma versão entre as duas, com duas correções para computadores que mudam para outra rede. Ela nunca foi publicada separadamente. As correções dela chegam com esta versão, e tudo o que está abaixo é novo desde a 0.19.0.

## Arraste um novo computador para o lugar

Arraste o cartão de um novo computador de **Computadores aguardando para serem adicionados** para a disposição e solte. O computador se conecta e fica onde você soltar, também entre outros dois. Isso substitui os botões **Permitir** e **Ignorar**.

![Um cartão é arrastado para um lugar livre na área de disposição; um contorno tracejado mostra onde o computador vai ficar](/media/window-drag-card.en.webp)

Para deixar um computador de fora, feche o cartão dele (**Não adicionar**). Para adicioná-lo sem arrastar, escolha **Adicionar** no menu do cartão. Veja mais em [Adicionar um computador](/docs/adding-a-computer/).

## Copie textos de até 100 MiB

Agora é possível copiar textos de até 100 MiB para outro computador. Na 0.19.0, um texto com mais de cerca de 4 KB se perdia sem nenhum aviso. Os textos longos usam a mesma conexão criptografada que os arquivos.

- Uma notificação avisa quando um texto é longo demais, quando o outro computador usa uma versão antiga demais e quando um texto não chegou. Durante uma transferência lenta, uma notificação diz que o texto está sendo recebido e a seguinte, que você já pode colá-lo.
- Os dois computadores precisam da 0.19.2. Um computador com uma versão mais antiga continua recebendo textos curtos.
- Copiar textos longos só foi testado no macOS até agora, ainda não no Windows nem no Linux.

As condições e os limites estão em [Como funciona a sincronização da área de transferência](/docs/clipboard-sync/#long-text).

## Os arquivos chegam ao Mac em segundo plano

Solte arquivos em uma janela do Finder ou na mesa de um Mac, ou pressione ⌘V ali uma vez, e continue com outra coisa. Os arquivos aparecem nessa pasta assim que estão completos. Na primeira vez que você cola assim, o macOS pergunta se o RoamKey pode controlar o Finder.

![Arquivos são soltos em uma pasta, o trabalho continua em outro lugar e os arquivos aparecem na pasta assim que estão completos](/media/files-background.webp)

Uma pequena janela no canto da tela mostra o que está chegando, de qual computador e quanto já chegou, com um botão para cancelar. Depois, ela diz para onde os arquivos foram ou por que não chegaram. A janela é do próprio RoamKey, então não depende dos ajustes de notificações do Mac. Veja mais em [Copiar e arrastar arquivos](/docs/copying-files/#the-transfer-window-on-a-mac).

![A pequena janela no canto de um Mac: uma transferência em andamento com a barra de progresso e uma já concluída](/media/window-transfer.en.webp)

## Digitar com uma conexão ruim

Enquanto você controla outro computador, cada tecla pressionada e cada clique são repetidos até que esse computador os confirme. Por isso, uma queda curta da rede não perde nem duplica mais nenhuma tecla: o que você digitou é executado em ordem.

- Se a conexão ficar interrompida por mais de 5 segundos, o mouse e o teclado voltam ao computador principal. Uma notificação diz quantas teclas pressionadas não chegaram e a qual computador. Elas não são digitadas sozinhas mais tarde.
- O atalho que traz o mouse de volta sempre funciona, também enquanto a conexão está interrompida.
- Os dois computadores precisam da 0.19.2. Com uma versão mais antiga em qualquer um dos lados, as teclas se comportam como antes.
- Isso foi testado entre Macs, ainda não em um computador Windows ou Linux real.

Os detalhes estão em [Digitar com uma conexão ruim](/docs/arranging-computers/#typing-over-a-poor-connection).

## Outras mudanças e correções

- **Mudança de rede.** Os computadores voltam a se conectar sozinhos depois de mudar para outra rede ou de voltar dela. Na 0.19.0, às vezes era preciso reiniciar o RoamKey para isso.
- **Conexões de antes da busca automática.** Elas voltam a encontrar o computador quando o nome do host dele muda com a rede, e não o confundem mais com outro computador de mesmo nome.
- **Colocar um computador entre outros dois.** Um bloco solto entre outros dois agora entra entre eles de uma só vez. Se você o soltar no meio de um bloco, os dois continuam trocando de lugar.
- **O cursor em um Mac controlado.** Ele não fica mais preso ali quando se perde no caminho o sinal de que você soltou o botão direito, do meio ou lateral do mouse.
- **Arquivos soltos em uma janela do Finder.** Em versões recentes do macOS, eles se perdiam quando você tocava no mouse ou no teclado durante a transferência. Isso não acontece mais.
- **Arquivos soltos em outro app no Mac.** Se um clique, uma tecla pressionada ou uma rolagem cancela a entrega, os arquivos agora são guardados por um dia em vez de serem apagados.
- **Discos exFAT.** No Mac, agora é possível colocar arquivos em uma pasta de um disco exFAT.
- **Computadores que ainda não aceitaram entrar.** Eles não são mais mostrados na janela do computador principal. O cartão deles aparece assim que aceitam.

## Limites conhecidos

- Copiar arquivos de e para o Windows ainda é novo. Isso ainda não foi testado do início ao fim em uma área de trabalho real do Windows.
- No Windows, um comando enviado com `roamkey cli` pode se perder.

## Atualização

Atualize todos os seus computadores juntos. Copiar textos longos e repetir teclas perdidas só funciona quando os dois computadores têm a 0.19.2.

O RoamKey não verifica se há novas versões e não se atualiza sozinho. Baixe o instalador na [página de download](/download/), encerre o RoamKey, instale esta versão sobre a antiga e faça o mesmo nos outros computadores. As configurações e as conexões são mantidas. No Linux e em Macs Intel, compile a partir do código-fonte; veja [Compilar a partir do código-fonte](/docs/building-from-source/).
