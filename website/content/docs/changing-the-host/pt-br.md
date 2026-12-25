---
title: Tornar outro computador o principal sem perder a disposição
description: Clique em Tornar este computador o principal em um computador controlado para passar o papel para ele. O que os outros computadores fazem e o que fazer quando o principal está off-line.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre trocar o computador principal, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Em um computador controlado, clique em **Tornar este computador o principal**. Este computador passa a ser o principal e o antigo computador principal passa a ser um computador controlado. A disposição continua a mesma: todos os computadores mantêm as posições relativas. Os outros computadores seguem o novo computador principal sozinhos.

![Um computador controlado vira o computador principal com um clique e mostra a mesma disposição](/media/handover.en.webp)

## O que os outros computadores fazem

O antigo computador principal avisa os outros computadores pelas suas conexões criptografadas, e somente os computadores que pertencem a ele são avisados. Eles entram no novo computador principal sem perguntar, sob duas condições: o novo computador principal está na disposição que eles salvaram e você não clicou em **Desconectar** neles.

- Um computador com **Perguntar antes de se conectar a um computador principal** ativado pergunta: “O computador principal transferiu o controle para “…”. Deseja se conectar a ele?”, com o nome do novo computador principal entre aspas.
- Um computador que estava off-line na hora segue quando voltar.

![A pergunta em um computador controlado depois que o computador principal transferiu o controle para outro, com os botões “Não conectar” e “Conectar”](/media/window-handed-over.en.webp)

## Quais computadores contam como permitidos

Os computadores que já estavam na disposição são tratados como adicionados no novo computador principal. Eles não mostram “Aguardando adição”, se conectam na hora e ocupam as células antigas.

Os computadores que aparecem depois da troca aguardam para ser adicionados, como de costume, e você os arrasta para a disposição. Veja [Adicionar um computador](/docs/adding-a-computer/).

## Quando o antigo computador principal está off-line

Quando o antigo computador principal está off-line, o botão fica desativado e diz “O computador principal está off-line. Desconecte primeiro e depois torne este computador o principal”.

1. Clique em **Desconectar**.
2. Clique em **Usar como computador principal**.

![A janela de um computador controlado cujo computador principal está off-line](/media/window-host-offline.en.webp)

Isso não é uma troca, então os outros computadores precisam ser adicionados de novo no novo computador principal.

## Outras mensagens

- “Não foi possível assumir: o computador principal não respondeu”
- “Não foi possível assumir: o computador principal recusou”
- “O computador principal usa uma versão mais antiga do RoamKey, que não consegue transferir o controle”
- “O computador principal está transferindo o controle para outro computador”

## Limites

Um computador que executa uma versão anterior à área de disposição não pode assumir nem ser assumido como computador principal. Os outros limites da disposição estão listados em [Organizar os computadores](/docs/arranging-computers/#limits).

O que um computador controlado faz quando aparece um computador principal diferente sem uma troca está descrito em [Quem pode controlar um computador](/docs/who-may-control/).
