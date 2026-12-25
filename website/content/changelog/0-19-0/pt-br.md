---
title: RoamKey 0.19.0
description: A primeira versão pública do RoamKey. Os blocos mostram o papel de parede real de cada computador, há um novo ícone e os instaladores contêm as licenças. Com limites conhecidos.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: As palavras RoamKey 0.19.0 ao lado do logotipo do RoamKey
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

O RoamKey 0.19.0 foi lançado em 22/12/2026. É a primeira versão pública do RoamKey: um teclado e um mouse para todos os computadores da sua mesa. A lista abaixo diz o que mudou desde a 0.18.1.

![A janela do computador principal com um Mac no meio e quatro computadores conectados ao redor: dois com Windows, um com Linux e mais um Mac](/media/window-cross.en.webp)

## Novidades

- **Papéis de parede reais nos blocos.** Um bloco agora mostra o papel de parede real do computador dele, nítido por padrão. Enquanto o cursor está sobre um bloco, o papel de parede vira vidro fosco. A primeira tela e a janela de um computador controlado fazem o mesmo. Até que o papel de parede chegue, ou quando não for possível obtê-lo, o bloco mantém os blocos de cor ou o degradê.
- **Como o papel de parede viaja.** O computador principal busca uma cópia reduzida do papel de parede, com no máximo 640 pixels no lado maior, de cada computador conectado pela conexão criptografada. A cópia fica na memória e não faz parte do anúncio na rede local. Os dois computadores precisam desta versão.
- **Claro e escuro.** Um papel de parede que tem uma versão clara e uma escura é mostrado na que a área de trabalho usa, e acompanha a troca entre o modo claro e o escuro.
- **Um novo ícone** para o app, a bandeja e a barra de menus: uma tecla dividida entre dois computadores, com o cursor atravessando a divisão.
- **Licenças nos instaladores.** Os instaladores contêm a licença do RoamKey e as das bibliotecas que eles incluem.

## Corrigido

- Um evento enviado à janela que é maior que o buffer do socket não é mais cortado.
- Uma janela que para de ler é desconectada em vez de atrasar as outras.

## Limites conhecidos

- Texto com mais de cerca de 4 KB não é copiado para o outro computador.
- Copiar arquivos de e para o Windows é novo e precisa de mais testes.
- No Windows, um comando enviado com `roamkey cli` pode se perder.

## Atualização

O RoamKey ainda não se atualiza sozinho. Encerre o RoamKey, instale esta versão sobre a antiga e faça o mesmo nos outros computadores. As configurações e as conexões são mantidas.

## Download

Os instaladores estão na [página de download](/download/).

| Sistema | Requisitos |
| --- | --- |
| macOS | Apple silicon, macOS 15 ou posterior |
| Windows | Windows 10 ou posterior de 64 bits, sem direitos de administrador |
| Linux e Macs Intel | Compile a partir do código-fonte; veja [Compilar a partir do código-fonte](/docs/building-from-source/) |

Os dois instaladores são assinados, e o do macOS é notarizado pela Apple. As somas de verificação SHA-256 deles estão no arquivo `SHA256SUMS.txt` da versão. Eles são compilados a partir do código-fonte desta versão, que está sob GPL-3.0-or-later. O RoamKey é uma versão modificada do [Mousehop](https://github.com/jondkinney/mousehop).
