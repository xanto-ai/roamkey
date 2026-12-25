---
title: RoamKey e Logitech Flow comparados
description: O Logitech Flow funciona com mouses Logitech compatíveis com o Flow no Windows e no macOS. Como ele se compara ao RoamKey, que compartilha o teclado e o mouse de um computador.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

O Logitech Flow é um recurso do app Logi Options+. Ele move um mouse Logitech compatível com o Flow, e junto com ele um teclado Logitech compatível com o Flow, entre computadores com Windows ou macOS[^flow]. O RoamKey é um programa grátis que compartilha o teclado e o mouse ligados a um computador, o computador principal, e também roda no Linux. O Logitech Flow é para quem já tem dispositivos Logitech compatíveis e dois ou três computadores[^lplus]. O RoamKey é para quem não tem dispositivos compatíveis com o Flow, tem um computador Linux ou tem mais computadores.

![RoamKey: Um mouse comum, um mouse vertical e um touchpad se revezam, e com cada um deles o cursor passa para o outro computador](/media/any-mouse.webp)

## Lado a lado

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. | Preço: Não verificado. A página do produto oferece o download e não indica preço para ele. É necessário um mouse Logitech compatível com o Flow[^flow]. Termos de licença: Não verificado. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte, para desktops Wayland; sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | A página do Flow lista Windows 10 e superiores e macOS 14 e superiores[^flow]. O Logi Options+ não tem versão para Linux: "There is currently no native Linux build."[^lplus] |
| Conta ou hardware especial | Sem conta. O RoamKey compartilha o teclado e o mouse ligados ao computador principal. Sem limite de computadores. | Um mouse Logitech compatível com o Flow, pareado com cada computador em um canal próprio; para o teclado acompanhar, um teclado Logitech compatível com o Flow; o Logi Options+ em cada computador, todos na mesma rede[^flow]. Até três computadores[^lplus]: dois ou três, conforme quantos dispositivos Easy-Switch o mouse suporta[^lold], e a página do produto fala em dois[^flow]. Entrar com um Logi ID é recomendado para fazer backup das configurações, e o instalador offline não contém o Flow, que a Logitech inclui entre os recursos que dependem da nuvem[^lplus]. Se o Flow exige login: Não verificado. |
| Área de transferência e arquivos | Texto simples, até 4 KiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | Texto, imagens e arquivos podem ser transferidos entre os computadores com copiar e colar[^flow]. Arrastar arquivos de um computador para outro não é suportado, segundo um artigo sobre o software Logitech Options anterior, editado pela última vez em outubro de 2022[^lold]. Se isso ainda vale para o Logi Options+: Não verificado. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | O artigo sobre o software Logitech Options anterior diz que os computadores montam uma rede segura ponto a ponto na porta TCP 59866 e que todo o tráfego enviado por ela é criptografado[^lold]. Se essa afirmação também cobre o Logi Options+: Não verificado. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; clique em **Permitir** em cada um e depois arraste os blocos para que correspondam à sua mesa. | Segundo o artigo sobre o software Logitech Options anterior: os computadores pareados com o mesmo mouse são encontrados automaticamente, um serviço de nuvem da Logitech ajuda a descobrir computadores atrás de um roteador ou firewall, a primeira conexão precisa de acesso à internet e os computadores são arrastados para a posição na interface[^lold]. O artigo do Logi Options+ pede exatamente a mesma sub-rede de Wi-Fi ou de rede com fio e diz que o Flow pausa enquanto um computador está em repouso ou mostra a tela de bloqueio[^lplus]. |
| Manutenção | A versão 0.19.0, lançada em 2026-12-22, é a primeira versão pública. | O artigo de suporte sobre o Logi Options+ foi editado pela última vez em 2026-11-26[^lplusapi]. Versão atual e data de lançamento do Logi Options+: Não verificado. |

## Quando o Logitech Flow é a melhor escolha

- **Você já usa dispositivos Logitech compatíveis com o Flow.** Com um mouse compatível com o Flow, como os mouses MX que a página do produto destaca, o Logitech Flow é configurado em três passos: instalar o Logi Options+ em cada computador, parear o mouse com cada um deles e conectá-los à mesma rede[^flow].
- **Você copia imagens entre computadores.** O Logitech Flow transfere texto, imagens e arquivos com copiar e colar[^flow]. O RoamKey sincroniza texto simples e arquivos, não imagens.
- **Seus computadores usam apenas Windows e macOS, e são dois ou três.** A Logitech descreve o Flow como controlando até três computadores Windows e macOS na mesma rede local[^lplus].
- **Seu Mac usa o macOS 14.** A página do Logitech Flow lista macOS 14 e superiores[^flow]. O instalador do RoamKey exige macOS 15 ou posterior em Apple silicon.

## Quando o RoamKey é a melhor escolha

- **Você não tem dispositivos compatíveis com o Flow.** O RoamKey compartilha o teclado e o mouse ligados ao computador principal, e eles continuam conectados a esse único computador.
- **Há um computador Linux na mesa.** O RoamKey é compilado a partir do código-fonte no Linux e suporta desktops Wayland. O Logi Options+ não tem versão para Linux[^lplus].
- **Você tem mais de três computadores.** O RoamKey não tem limite de computadores. Você os coloca em uma área de disposição, em qualquer lado, e o cursor pode atravessar vários em sequência.
- **Você quer que tudo fique na rede local.** O RoamKey não tem conta e funciona apenas na rede local, sem nenhum servidor no meio.
- **Você quer ler o código-fonte.** O RoamKey é software livre sob a licença GPL-3.0-or-later, e o código dele é público.

O RoamKey tem limites próprios: o texto da área de transferência para em 4 KiB por cópia, e as imagens não são sincronizadas.

## Como migrar

Com o RoamKey, o teclado e o mouse continuam conectados a um computador, o computador principal, e o RoamKey leva a entrada deles aos outros pela rede local.

1. Instale o RoamKey em todos os computadores pela [página de download](/download/).
2. Deixe o teclado e o mouse conectados ao computador em que você mais se senta. Clique em **Usar como computador principal** nele.
3. Clique em **Permitir** em cada um dos outros computadores e depois arraste os blocos para que correspondam à sua mesa.

![A janela do RoamKey antes de conectar qualquer coisa: o nome e o endereço do computador e o botão “Usar como computador principal”](/media/window-home.en.webp)

[Primeiros passos](/docs/getting-started/) descreve cada passo, e [Tornar outro computador o principal](/docs/changing-the-host/) mostra como outro computador assume o papel. Os outros programas estão na [visão geral](/compare/software-kvm-overview/).

[^flow]: Logitech, página do produto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Suporte da Logitech, artigo sobre o Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Suporte da Logitech, artigo "Logitech Flow" sobre o software Logitech Options anterior, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; a data da última edição está na interface da central de ajuda, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Suporte da Logitech, o mesmo artigo do Logi Options+ pela interface da central de ajuda, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
