---
title: Quem pode controlar um computador e quando ele pergunta antes
description: Quando um computador entra sozinho em um computador principal, quando ele pergunta antes, o que Desconectar faz e o que acontece quando o computador principal fica off-line ou muda.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre entrar em um computador principal, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Um computador entra sozinho em um computador principal em uma única situação: ele nunca entrou em um computador principal, enxerga exatamente um e não viu nenhum outro desde que o RoamKey iniciou. Em todas as outras situações ele pergunta a você ou não faz nada. Um computador que já entrou em um computador principal aceita somente esse.

![A janela de um computador controlado: conectado ao computador principal, com os botões “Desconectar” e “Tornar este computador o principal”](/media/window-member.en.webp)

## O que acontece em cada situação

A tabela descreve o computador que seria controlado. Nas mensagens, NOME representa o nome do computador principal.

| Situação | O que acontece |
| --- | --- |
| Ele nunca entrou em um computador principal, enxerga exatamente um e não viu nenhum outro desde que o RoamKey iniciou | Ele entra nesse computador principal automaticamente, depois de observar por cerca de 3 segundos, caso outro computador principal apareça no mesmo instante. |
| Ele nunca entrou em um computador principal, enxerga exatamente um, mas viu dois ou mais desde que o RoamKey iniciou | Ele não entra sozinho. Ele pergunta, como faz para um computador principal novo quando **Perguntar antes de se conectar a um computador principal** está ativado: “NOME quer controlar este computador. Prefere se conectar a ele?” com **Conectar** e **Não conectar**. |
| Ele nunca entrou em um computador principal e enxerga vários | Ele os lista (“Há vários computadores principais por perto. Escolha um”) e espera que você escolha um com **Conectar**. Se você recusar um, os demais continuam sem entrada automática. |
| Ele já entrou em um computador principal | Ele aceita somente esse. Quando o computador principal volta, a conexão é retomada sozinha. |
| Aparece um computador principal diferente | Ele não entra. Ele pergunta: “NOME quer controlar este computador. Prefere se conectar a ele?” com **Conectar** e **Não conectar**. Se você se conectar, o computador principal anterior perde o acesso na hora. **Não conectar** é lembrado até o RoamKey reiniciar. |
| **Perguntar antes de se conectar a um computador principal** está ativado | Todo computador principal novo gera uma pergunta primeiro. Os computadores principais aos quais ele já pertence se reconectam sem perguntar. |
| Você clicou em **Desconectar** | O computador principal perde o acesso imediatamente e o computador volta à tela inicial. Ele nunca se reconecta sozinho: quando esse computador principal está na rede, a tela inicial oferece “Reconectar a NOME”, e só clicar nisso restaura a conexão. Clicar em **Usar como computador principal** neste computador também encerra o estado de desconectado. |

![A pergunta que um computador faz antes de se conectar a um computador principal ao qual não pertence, com os botões “Não conectar” e “Conectar”](/media/window-stranger-host.en.webp)

## Perguntar antes de se conectar a um computador principal

A chave **Perguntar antes de se conectar a um computador principal** está nas **Configurações**, no grupo Conexões de entrada. Ative-a se um computador nunca deve entrar em um computador principal novo sem a sua resposta. Enquanto você não responder, o computador não é mostrado na janela desse computador principal.

![A chave “Perguntar antes de se conectar a um computador principal” na janela “Configurações”, ativada](/media/window-ask-before.en.webp)

O registro dos computadores principais que um computador viu é mantido somente enquanto o RoamKey está em execução. O motivo é explicado em [Como o RoamKey criptografa a conexão](/docs/encryption/#how-a-computer-decides-to-join).

## Quando o computador principal fica off-line ou deixa de ser o principal

Se o computador principal desaparece da rede porque foi encerrado ou entrou em repouso, o computador controlado permanece na tela dele e mostra “O computador principal está off-line”. Ele se recupera sozinho quando o computador principal volta.

Se o computador principal deixa de ser o principal, o computador volta à tela inicial, mas ainda se lembra dele e entra de novo quando ele voltar a ser um computador principal.

## Dois computadores principais ao mesmo tempo

Um computador que já é um computador principal nunca entra em outro. Se dois computadores se tornam principais quase ao mesmo tempo, ambos continuam principais e os outros pedem que você escolha.

![A janela de um computador que vê dois computadores principais por perto e pergunta a qual deles se conectar](/media/window-choose-host.en.webp)

Para passar o papel de computador principal de um computador para outro de propósito, veja [Tornar outro computador o principal](/docs/changing-the-host/). Como o computador principal trata um computador que se anuncia está descrito em [Adicionar um computador](/docs/adding-a-computer/).
