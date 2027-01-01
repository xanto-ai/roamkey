---
title: O que é um KVM por software e como ele difere de um comutador KVM?
description: Um KVM por software compartilha um teclado e um mouse entre computadores pela rede local. Como ele difere de um comutador KVM de hardware e o que ele não consegue fazer.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Um KVM por software é um programa que faz um teclado e um mouse funcionarem em vários computadores pela rede local. Cada computador mantém a própria tela, e o cursor passa de um para o seguinte na borda da tela. Um comutador KVM de hardware é uma caixa com cabos que comuta o teclado, o mouse e o monitor juntos.

## O que as letras significam

KVM vem de keyboard, video and mouse (teclado, vídeo e mouse). Um comutador KVM de hardware costuma ser uma caixa sobre a mesa. Um teclado, um mouse e um monitor são ligados a ela, e cabos vão da caixa a cada computador. Um botão na caixa, ou uma combinação de teclas, escolhe o computador ao qual os três estão ligados naquele momento. Os computadores não sabem uns dos outros, e normalmente nenhum programa precisa ser instalado neles.

![Com um switch KVM, o toque em um botão traz o outro computador para a tela compartilhada; com um KVM de software, os dois computadores mantêm as próprias telas e o cursor cruza a borda entre elas](/media/switch-box.webp)

Um KVM por software empresta o nome, mas trata apenas duas das três letras. Ele compartilha o teclado e o mouse. Ele não leva o sinal de vídeo.

## Como um KVM por software funciona

O RoamKey é um KVM por software, então serve de exemplo aqui.

1. O RoamKey está instalado e aberto em todos os computadores.
2. Um computador é o principal: aquele ao qual o teclado e o mouse estão ligados.
3. O computador principal lê o que você digita e como você move o mouse. Enquanto o cursor está em outro computador, o computador principal envia essa entrada a esse computador pela rede local, e o RoamKey ali a reproduz.
4. Você informa ao computador principal onde os computadores ficam na sua mesa organizando blocos na janela dele. Onde dois blocos compartilham uma borda, o cursor passa de uma tela para a outra.

![Um cursor sai do Mac do meio, entra no computador Windows à direita, onde um texto é digitado, e depois segue até o MacBook à esquerda, tudo com um só teclado e um só mouse](/media/hero.en.webp)

Nada é comutado. Todas as telas continuam ligadas, e o teclado acompanha o cursor. Os passos estão em [Primeiros passos](/docs/getting-started/).

## As diferenças lado a lado

| | Comutador KVM de hardware | KVM por software, como o RoamKey |
| --- | --- | --- |
| O que você precisa | Uma caixa e um conjunto de cabos para cada computador | O programa em cada computador e uma rede local |
| Telas | Normalmente um monitor mostra um computador por vez | Cada computador tem a própria tela, e todas ficam visíveis juntas |
| Trocar de computador | Pressionar um botão ou uma combinação de teclas | Mover o cursor além da borda da tela |
| Texto e arquivos | Normalmente não passam entre os computadores | O texto da área de transferência é compartilhado; arquivos podem ser copiados entre macOS e Windows |
| Antes de o sistema iniciar | Normalmente funciona, porque o computador vê um teclado comum | Não funciona, porque o programa ainda não está em execução |
| Rede | Normalmente não é necessária | Todos os computadores precisam estar na mesma rede local |

## O que um KVM por software não consegue fazer

- **Ele não comuta o vídeo.** Cada computador precisa da própria tela. Se você quer um monitor para dois computadores, um comutador de hardware, ou o botão de entrada do monitor, precisa fazer essa parte.
- **Todos os computadores precisam estar em execução.** O RoamKey inicia quando você faz login no computador. Enquanto um computador está iniciando, na configuração do firmware ou antes que alguém faça login depois de uma reinicialização, o RoamKey não está em execução ali. Para esses momentos você precisa de um teclado ligado a esse computador.
- **Ele precisa da rede.** Os computadores precisam estar na mesma rede local. O RoamKey não funciona pela internet, e não há servidor no meio. A rapidez que o cursor tem depende da sua rede.
- **Ele depende do computador principal.** Se o computador principal for encerrado ou entrar em repouso, os outros computadores mostram **O computador principal está off-line** e se recuperam sozinhos quando ele volta. O teclado e o mouse de cada computador continuam funcionando nesse computador.
- **Ele suporta alguns sistemas, não todos.** O RoamKey roda no macOS, no Windows e no Linux, com limites no Linux. A tabela está em [Suporte por sistema](/docs/os-support/). Um comutador de hardware normalmente não depende do sistema que o computador executa.

## O que um KVM por software acrescenta

Como os computadores conversam entre si, um KVM por software pode fazer coisas que uma caixa com cabos normalmente não faz.

- O texto que você copia em um computador pode ser colado em outro. No RoamKey, isso é texto simples, até 100 MiB por cópia. Veja [Sincronização da área de transferência](/docs/clipboard-sync/).
- Arquivos e pastas podem ser copiados em um computador e colados em outro. No RoamKey, isso funciona no macOS e no Windows; o Linux ainda não oferece suporte. Veja [Copiar arquivos](/docs/copying-files/).
- A disposição segue a sua mesa: qualquer quantidade de computadores, em qualquer lado. Veja [Organizar os computadores](/docs/arranging-computers/).
- O RoamKey é grátis e de código aberto, e a conexão entre os computadores é criptografada.

## Qual escolher

Escolha um comutador KVM de hardware quando os computadores compartilham um monitor, quando você precisa do teclado antes de o sistema iniciar ou quando os computadores podem não estar na mesma rede ou não ter programas extras instalados.

Escolha um KVM por software quando cada computador tem a própria tela, por exemplo um desktop ao lado de um notebook, e você quer um teclado e um mouse, uma área de transferência compartilhada e nenhum cabo extra.

## Próximos passos

- [Baixe o RoamKey](/download/) e siga [Primeiros passos](/docs/getting-started/).
- Para um Mac e um computador Windows, veja [o guia passo a passo](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Existem vários KVMs por software. [A visão geral](/compare/software-kvm-overview/) os coloca lado a lado, com uma fonte para cada fato.
