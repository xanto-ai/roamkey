---
title: Como configurar o RoamKey em dois ou mais computadores
description: Abra o RoamKey em cada computador, torne um deles o principal, arraste os outros para a disposição e atravesse a borda da tela. Com os três papéis que um computador pode ter.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre a primeira configuração, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Abra o RoamKey em todos os computadores. No computador que tem o teclado e o mouse, clique em **Usar como computador principal**. Os outros computadores aparecem sozinhos, e você arrasta cada um que reconhecer para a disposição. Depois, empurre o cursor além da borda da tela para controlar o computador seguinte. Você não digita nenhum endereço.

## Antes de começar

Instale o RoamKey em todos os computadores; veja [Instalar o RoamKey](/docs/installation/). Os computadores precisam estar na mesma rede local. Use o RoamKey apenas em uma rede em que você confia; os motivos estão em [Como o RoamKey criptografa a conexão](/docs/encryption/).

![A janela do RoamKey antes de conectar qualquer coisa: o nome e o endereço do computador e o botão “Usar como computador principal”](/media/window-home.en.webp)

## Configurar o computador principal e conectar os outros

1. Abra o RoamKey em todos os computadores. Cada um mostra a mesma janela pequena: o nome do computador, o endereço dele na rede local, um botão **Usar como computador principal** e a dica “O computador principal é o que tem o teclado e o mouse”. A linha de estado diz “Aguardando o computador principal…”.
2. No computador ao qual o teclado e o mouse estão ligados, clique em **Usar como computador principal**. A janela cresce e passa a mostrar “Procurando computadores por perto…”.
3. Os outros computadores aparecem nessa janela um a um, como cartões em uma seção **Computadores aguardando para serem adicionados**, abaixo da área de disposição. O estado em cada cartão diz “Aguardando adição”. Um computador que nunca entrou em um computador principal não tem nada a confirmar do lado dele, mas o computador principal ainda não se conecta a ele.
4. Arraste o cartão de cada computador que você reconhecer para a disposição acima e solte onde quer que esse computador fique. O computador principal se conecta a ele, coloca o bloco dele ali e o memoriza. A partir daí ele se conecta sozinho e você não é perguntado de novo. O botão de fechar em um cartão (**Não adicionar**) deixa o computador sem conexão e remove o cartão.
5. Arraste os blocos até que correspondam à posição dos computadores na sua mesa.
6. Mova o cursor sobre a borda da tela em que o bloco de um computador encosta no bloco deste computador. O teclado e o mouse passam a controlar aquele computador. Você pode continuar: um bloco além desse é alcançado atravessando, por sua vez, a borda daquele computador.

![Clicar em “Usar como computador principal” e depois arrastar os cartões de dois computadores para a disposição, onde eles viram blocos conectados](/media/setup.en.webp)

Os passos 3 e 4 são descritos em detalhe em [Adicionar um computador](/docs/adding-a-computer/), e o passo 5 em [Organizar os computadores](/docs/arranging-computers/). Um computador que já pertence a outro computador principal, ou que pergunta antes, se comporta de outro modo; veja [Quem pode controlar um computador](/docs/who-may-control/).

## Depois da primeira configuração

Fechar a janela não desconecta nada: o RoamKey continua em execução na barra de menus ou na bandeja do sistema.

Um computador que abre o RoamKey mais tarde, enquanto a janela do computador principal está aberta, aparece sozinho como um cartão que aguarda para ser adicionado. Clique em **Procurar** se algum tiver passado despercebido.

Se a descoberta automática não encontrar um computador, por exemplo em uma rede Wi-Fi de convidados que impede os dispositivos de se enxergarem, adicione-o manualmente. Veja [Adicionar um computador pelo endereço IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Os três papéis

Cada computador está em exatamente um de três estados.

| Papel | O que você vê | O que significa |
| --- | --- | --- |
| Em espera | A tela inicial com **Usar como computador principal** | Nada é compartilhado. O computador pode ser encontrado por um computador principal. |
| Computador principal | Uma janela maior com a área de disposição (um bloco por computador), abaixo dela uma seção **Computadores aguardando para serem adicionados** com um cartão para cada computador novo, além de **Procurar** e **Deixar de ser o computador principal** | O teclado e o mouse estão ligados aqui. Somente o teclado e o mouse do computador principal podem passar para outros computadores. O computador principal mantém uma conexão aberta com cada computador ativado, por isso cada bloco mostra se está conectado. Um computador que ainda não foi adicionado não está conectado. |
| Controlado | “Conectado ao computador principal”, o nome do computador principal, **Tornar este computador o principal** e **Desconectar** | Um computador principal controla este computador; teclado, mouse, área de transferência e arquivos são compartilhados. O teclado e o mouse deste computador só operam este próprio computador. |

![A janela de um computador controlado: conectado ao computador principal, com os botões “Desconectar” e “Tornar este computador o principal”](/media/window-member.en.webp)

Para passar o papel de computador principal a um computador controlado, veja [Tornar outro computador o principal](/docs/changing-the-host/).

## Deixar de ser o computador principal

**Deixar de ser o computador principal** leva o computador de volta à tela inicial, e os computadores que ele controlava voltam ao estado de espera. As conexões que ele criou permanecem nas configurações dele, desativadas, e a disposição também. As posições continuam lá na próxima vez que este computador for o principal.

As conexões que você configurou manualmente em uma versão anterior continuam funcionando nos dois sentidos, como antes; veja [Atualização](/docs/installation/#upgrade-to-a-new-version).
