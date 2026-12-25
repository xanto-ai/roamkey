---
title: RoamKey e Apple Universal Control comparados
description: O Universal Control liga um Mac a outros Macs e iPads em um mesmo ID Apple. O RoamKey liga Macs a computadores Windows e Linux. Um comparativo com fontes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

O Universal Control é uma configuração embutida no macOS e no iPadOS. Com ele, o teclado, o mouse ou o trackpad de um Mac controla até dois outros Macs ou iPads próximos que estejam conectados com a mesma Conta Apple[^uc]. O RoamKey é um programa separado que liga Macs a computadores Windows e Linux e não precisa de conta. O Universal Control é para quem tem apenas Macs e iPads. O RoamKey é para mesas em que um Mac fica ao lado de um PC com Windows ou de um computador Linux, ou em que os Macs pertencem a contas diferentes.

![RoamKey: O cursor vai de um Mac para um computador Windows, o texto é digitado lá com o mesmo teclado, e o cursor volta](/media/mac-windows.webp)

## Lado a lado

| | RoamKey | Universal Control |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. | Parte do sistema: ele é ativado em System Settings > Displays, e os passos de configuração na página de suporte não contêm nenhuma instalação. A página de suporte não menciona preço[^uc]. Termos de licença: Não verificado. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte, para desktops Wayland; sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. Sem versão para celulares nem tablets. | macOS Monterey 12.4 ou posterior e iPadOS 15.4 ou posterior. Macs: iMac e iMac Pro de 2017 ou posteriores e o iMac (Retina 5K, 27-inch, Late 2015); outros Macs de 2016 ou posteriores, exceto o MacBook Air (13-inch, 2017). iPads: todo iPad Pro, iPad (6th generation) ou posterior, iPad Air (3rd generation) ou posterior, iPad mini (5th generation) ou posterior. A página lista apenas Macs e iPads, não Windows nem Linux[^uc]. |
| Conta ou hardware especial | Sem conta. O computador principal é o que tem o teclado e o mouse ligados. Os computadores estão na mesma rede local, com fio ou Wi-Fi. Sem limite de computadores. | Todo dispositivo está conectado com a mesma Conta Apple, com autenticação de dois fatores. Os dispositivos estão a até 10 metros (30 pés) uns dos outros, com Bluetooth, Wi-Fi e Handoff ativados. O iPad não pode estar compartilhando a conexão celular, e o Mac não pode estar compartilhando a conexão com a internet. Um Mac e até dois outros Macs ou iPads, três dispositivos no total[^uc]. |
| Área de transferência e arquivos | Texto simples, até 4 KiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | O conteúdo pode ser copiado entre os dispositivos. Arrastar e soltar entre dispositivos é suportado, por exemplo arquivos entre Macs, ou um arquivo no app Arquivos de um iPad; onde arrastar não funciona, podem-se usar Command-C e Command-V[^uc]. O que exatamente a área de transferência leva, como imagens e arquivos: Não verificado. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | Não verificado. A página de suporte não menciona criptografia[^uc]. |
| Configuração | Instale o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; clique em **Permitir** em cada um e depois arraste os blocos para que correspondam à sua mesa. | Empurre o cursor além da borda da tela para se conectar a um dispositivo próximo; depois ele pode se reconectar automaticamente. Nos ajustes de Displays, arraste as imagens dos dispositivos para organizá-los; um iPad ou outro Mac pode ficar à esquerda, à direita ou abaixo, e a tela de um Mac também pode ficar acima[^uc]. |
| Manutenção | A versão 0.19.0, lançada em 2026-12-22, é a primeira versão pública. O RoamKey não se atualiza sozinho. | Um recurso do macOS e do iPadOS; a página de suporte não lhe dá número de versão próprio e mostra a data de publicação 15 de julho de 2026[^uc]. |

## Quando o Universal Control é a melhor escolha

- **Você tem apenas Macs e iPads.** O Universal Control faz parte do macOS e do iPadOS e é ativado nos ajustes de cada dispositivo[^uc].
- **Um dos dispositivos é um iPad.** O Universal Control suporta iPads[^uc]. O RoamKey é software de desktop e não tem versão para tablets nem celulares.
- **Você arrasta arquivos e fotos entre dispositivos.** O Universal Control suporta arrastar e soltar entre dispositivos com o mouse ou o trackpad, por exemplo um arquivo no app Arquivos de um iPad[^uc]. O RoamKey arrasta arquivos apenas entre computadores com macOS ou Windows, e não de um computador controlado para outro.
- **Seu Mac é mais antigo.** O Universal Control funciona a partir do macOS Monterey 12.4 nos Macs que a Apple lista[^uc]. O instalador do RoamKey exige Apple silicon e macOS 15 ou posterior.
- **Você quer usar qualquer um dos teclados.** Depois que os dispositivos estão conectados, o teclado, o mouse ou o trackpad de qualquer um deles funciona em todos[^uc]. No RoamKey, apenas o teclado e o mouse do computador principal passam para os outros computadores.
- **Você tem três dispositivos ou menos.** O Universal Control cobre um Mac e até mais dois dispositivos[^uc].

## Quando o RoamKey é a melhor escolha

- **Há um PC com Windows ou um computador Linux na mesa.** O RoamKey tem instaladores para macOS e Windows e é compilado a partir do código-fonte no Linux, então um teclado e um mouse funcionam entre esses sistemas. O tutorial [Como compartilhar um teclado e um mouse entre um Mac e um PC com Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) mostra a configuração.
- **Seus Macs estão conectados a contas diferentes.** Por exemplo, um Mac do trabalho e um Mac seu. O RoamKey não tem conta: os computadores só precisam estar na mesma rede local.
- **Você tem mais de três computadores.** O RoamKey não tem limite de computadores. Você os coloca em uma área de disposição, em qualquer lado, e o cursor pode atravessar vários em sequência.
- **Você não quer depender do Bluetooth.** O Universal Control precisa de Bluetooth, Wi-Fi e Handoff ativados, com os dispositivos a até 10 metros uns dos outros[^uc]. O RoamKey funciona em qualquer rede local, com fio ou Wi-Fi.
- **Você usa um teclado de Mac com o Windows.** Com **Usar Command como Control** ativado para um computador Windows ou Linux, Command+C, V, A e Z chegam lá como Ctrl+C, V, A e Z.

![RoamKey: A janela do computador principal com um Mac no meio e quatro computadores conectados ao redor: dois com Windows, um com Linux e mais um Mac](/media/window-cross.en.webp)

O RoamKey tem limites próprios: o texto da área de transferência para em 4 KiB por cópia, as imagens não são sincronizadas e o app precisa ser instalado em todos os computadores.

## Como migrar

O Universal Control é uma configuração do sistema, encontrada em System Settings > Displays[^uc].

1. Instale o RoamKey em todos os computadores pela [página de download](/download/). Em cada Mac, o macOS pede que você permita Acessibilidade e Monitoração de Entrada na primeira inicialização, e uma janela **Configurar RoamKey** guia você.
2. Clique em **Usar como computador principal** no computador com o teclado e o mouse.
3. Clique em **Permitir** em cada computador que você reconhecer e depois arraste os blocos para que correspondam à sua mesa.

[Primeiros passos](/docs/getting-started/) tem os detalhes, e [Suporte por sistema](/docs/os-support/) lista o que funciona em cada sistema. Os outros programas estão na [visão geral](/compare/software-kvm-overview/).

[^uc]: Suporte da Apple, artigo 102459 sobre o Universal Control, <https://support.apple.com/en-us/102459>.
