---
title: RoamKey 0.19.5
description: Recupere o controle de um Mac depois que o serviço de tela for reiniciado e mantenha o ponteiro em telas reais, em vez de telas virtuais invisíveis.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: As palavras RoamKey 0.19.5 ao lado do logotipo do RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

O RoamKey 0.19.5 foi lançado em 2026-12-30. Ele corrige dois problemas do macOS que podiam deixar um Mac controlado inacessível ou enviar o ponteiro para uma tela que você não conseguia ver. A versão pública anterior era a 0.19.2.

![Uma janela de Mac controlado mostra o Studio Mac conectado ao MacBook, com os botões Disconnect e Make This the Host Instead](/media/window-member.en.webp)

## Um Mac pode voltar a ser controlado depois que o serviço de tela reinicia

Se a tela de um Mac ficasse preta e o macOS pedisse a senha sem que o Mac fosse reiniciado, o RoamKey podia continuar funcionando sem uma conexão ativa com a tela desse Mac. O ponteiro então se recusava a entrar nele, e sair do RoamKey ou instalar uma versão mais nova não substituía o processo em segundo plano que havia ficado.

Na 0.19.5, o processo em segundo plano termina junto com o app que o iniciou, e o RoamKey substitui, ao iniciar, um processo que tenha ficado para trás. Instale esta versão no Mac para o qual você move o ponteiro, especialmente se ele apresentou esse problema.

## O ponteiro fica nas telas que você consegue ver

Alguns programas de controle remoto adicionam uma tela virtual ao lado de um monitor. Versões anteriores do RoamKey podiam enviar o ponteiro para lá, onde os cliques funcionavam, mas nada era visível. O RoamKey 0.19.5 usa telas reais e telas AirPlay. Um Mac sem monitor continua usando sua tela virtual, então pode ser controlado.

## Atualize todos os computadores

Instale a 0.19.5 em todos os computadores para que usem a mesma versão. Esta versão não muda o comportamento do Windows, mas manter uma única versão evita diferenças entre o host e os computadores que ele controla.

O instalador do macOS é autenticado pela Apple. O instalador do Windows, o programa principal e o desinstalador são assinados e têm marca de tempo. Baixe os instaladores na [página de downloads](/download/) ou veja o [lançamento no GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. Suas configurações e conexões são mantidas ao instalar esta versão sobre a anterior.

[^release]: Notas da versão e arquivos do RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
