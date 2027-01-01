---
title: Como usar um teclado e um mouse com três ou mais computadores
description: Como organizar três ou mais computadores no RoamKey, em uma fileira ou em uma grade, o que acontece em uma borda sem vizinho e como trocar o computador principal depois.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t006
product: 0.19.5
related: [docs/arranging-computers, docs/changing-the-host, guides/computers-cannot-connect]
---

Torne um computador o principal e arraste cada um dos outros para a disposição. Cada computador vira um bloco em uma grade, e você posiciona os blocos para que correspondam à sua mesa. O cursor atravessa onde dois blocos compartilham uma borda e pode atravessar vários computadores em sequência. Não há limite de quantidade.

## Adicionar os computadores

1. Abra o RoamKey em todos os computadores.
2. No computador com o teclado e o mouse, clique em **Usar como computador principal**.
3. Os outros aparecem como cartões em **Computadores aguardando para serem adicionados**. Arraste cada um que você reconhecer para a disposição e solte-o onde ele está na sua mesa. Um contorno tracejado mostra onde ele vai ficar; pode ser também entre dois computadores.

Se você escolher **Adicionar** no menu de um cartão, o computador recebe a célula livre mais próxima do computador principal. O primeiro adicionado assim fica à direita do computador principal, o segundo à esquerda, o terceiro abaixo e o quarto acima. Os seguintes preenchem os cantos e depois o anel seguinte. Você pode mudar a disposição a qualquer momento.

![Uma disposição cresce de três computadores em fila para cinco e depois para nove ao redor do computador principal, e o cursor os visita cruzando as bordas que eles compartilham](/media/grid-nine.webp)

## Como a grade funciona

- A área de disposição é uma grade de células iguais, e cada computador ocupa uma célula.
- Um computador com vários monitores é um bloco. O cursor atravessa na borda externa de toda a área de trabalho dele.
- Dois blocos que compartilham uma borda são vizinhos. O cursor atravessa essa borda na altura ou largura correspondente.
- Os cantos não se conectam. O cursor chega a um bloco que está na diagonal de outro apenas por meio de blocos que compartilham uma borda.
- Os computadores sempre permanecem em um único bloco conectado. Se um movimento deixasse um computador isolado, ele é puxado de volta para junto dos outros.

## Uma fileira

Três telas lado a lado são um exemplo simples: o computador principal no meio, um computador à esquerda e um à direita.

O computador principal não precisa estar no meio. Com o computador principal à esquerda, depois o computador B e depois o computador C, você chega ao C atravessando o B: empurre o cursor além da borda direita do computador principal e depois além da borda direita do B. Ele volta pelo mesmo caminho. Onde quer que o cursor esteja, continua sendo o teclado e o mouse do computador principal.

![Arrastar o bloco de um computador para outro lado da área de disposição; um contorno tracejado mostra onde ele vai ficar](/media/arrange.en.webp)

## Uma grade

Os computadores também podem ficar acima e abaixo. Um notebook que fica sob um monitor recebe a célula abaixo do bloco desse computador.

![Nove computadores em uma grade na área de disposição: o computador principal no meio e oito computadores conectados ao redor](/media/window-nine.en.webp)

## Mover um bloco

- Arraste um bloco e solte. Um contorno tracejado mostra onde ele vai ficar. Isso vale também para o bloco do computador principal.
- Solte um bloco no meio de outro bloco e os dois trocam de lugar.
- Solte um bloco entre dois outros, perto da borda que eles compartilham, e ele entra entre os dois. Os blocos de um dos lados abrem espaço.
- Ou selecione um bloco e pressione uma tecla de seta, ou abra o menu do bloco e escolha **Mover para a esquerda**, **Mover para a direita**, **Mover para cima** ou **Mover para baixo**. Quando não há lugar livre nessa direção, o RoamKey diz “Não há espaço nesse lado”.
- Com muitos blocos, **Ajustar à janela** redimensiona a área de disposição.

![Um bloco é arrastado para o meio de dois computadores, e os blocos de um dos lados abrem espaço para ele](/media/window-insert.en.webp)

A nova disposição vale na hora e é salva. Ela continua lá depois de reiniciar e depois que um computador ficou off-line e voltou.

Cada bloco mostra o papel de parede do respectivo computador. Se você ainda não tem certeza de qual é qual, **Identificar** no menu de um bloco faz esse computador mostrar o nome dele na própria tela por alguns segundos.

## Bordas sem vizinho

Uma borda sem nenhum bloco ao lado se comporta como a borda de uma tela comum: o cursor para ali.

Quando um computador no meio está off-line, o cursor passa por cima dele em linha reta até o próximo computador que está on-line. Um computador que só pode ser alcançado contornando o que está off-line não pode ser alcançado por enquanto. O bloco dele diz isso.

![Um computador está off-line, e o bloco atrás dele diz que não dá para alcançá-lo agora](/media/window-unreachable.en.webp)

## Área de transferência e arquivos com vários computadores

O texto da área de transferência é compartilhado com todos os computadores conectados, inclusive os que não estão ao lado do computador principal. Entre dois computadores controlados, ele passa pelo computador principal.

Os arquivos podem ser copiados e colados entre Macs e computadores Windows do mesmo modo. Arrastar arquivos tem limites:

- Arrastar arquivos de um computador controlado para outro computador controlado não é suportado. Copie e cole.
- Arrastar arquivos do computador principal, passando por um computador, para outro mais distante não foi verificado.

## Outros limites a conhecer

- Enquanto um botão do mouse está pressionado, o cursor não passa de um computador controlado para o seguinte. Solte o botão e empurre de novo. Um arrastar de arquivos que começa no computador principal é a exceção.
- Organizar vários computadores ainda não foi testado no Linux.

## Trocar o computador principal

Para trabalhar com o teclado e o mouse de outro computador, clique em **Tornar este computador o principal** na janela do RoamKey dele.

- A disposição permanece. Todos os computadores mantêm as posições relativas entre si.
- Os outros computadores seguem o novo computador principal sozinhos, e você não precisa adicioná-los de novo. Um computador que tem **Perguntar antes de se conectar a um computador principal** ativado pergunta primeiro, e um computador em que você clicou em **Desconectar** não segue.
- Se o antigo computador principal está off-line, o botão fica desativado. Clique em **Desconectar** e depois em **Usar como computador principal**. Isso é um novo começo, e os outros computadores precisam ser adicionados de novo.

Os detalhes e as mensagens que você pode ver estão em [Tornar outro computador o principal](/docs/changing-the-host/).
