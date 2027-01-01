---
title: Quais KVMs de software funcionam no Wayland?
description: Comparação atual de RoamKey, Deskflow, Lan Mouse, Input Leap e Barrier no Wayland, com requisitos dos compositores e limitações conhecidas.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey mostrando computadores Linux, macOS e Windows organizados ao redor de um host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland é uma família de sessões de compositor, portanto “tem suporte a Wayland” não garante o mesmo resultado em todos os desktops. O guia público do RoamKey 0.19.2 cita GNOME 45 ou mais recente, KDE Plasma 6.1 ou mais recente e a maioria dos compositores wlroots, incluindo Sway 1.8 ou mais recente, Hyprland e Wayfire. Ele também registra limites para X11, Sway e Wayfire[^rk].

![RoamKey mostra Linux Desk acima do host Studio Mac, com computadores Windows à esquerda e à direita e um Mac mini abaixo](/media/window-cross.en.webp)

## Comparação atual

A tabela registra o que as páginas oficiais de cada projeto dizem em 2027-01-01. “Não verificado” significa que a página consultada não fez uma afirmação clara sobre essa coluna. Isso não significa que o recurso não possa funcionar.

| Programa | Entrada no Wayland | Condições ou limitações | Área de transferência no Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Sim | GNOME 45+, KDE Plasma 6.1+ e a maioria dos compositores wlroots, incluindo Sway 1.8+, Hyprland e Wayfire. X11 apenas recebe entradas. Sway e algumas sessões wlroots podem perder modificadores; Wayfire precisa de uma versão recente e `shortcuts-inhibit`. | Não verificado |
| Deskflow[^deskflow] | Sim | A README diz que `libei` e `libportal` habilitam Wayland. Pacotes Linux exigem `libei` 1.3+ e `libportal` 0.8+; alguns recursos podem não existir ou apresentar falhas. | Não verificado |
| Lan Mouse[^lan] | Sim | A matriz lista backends wlroots, KDE e GNOME. X11 apenas recebe entradas. Wayfire precisa de uma versão recente e `shortcuts-inhibit`; sessões wlroots sem o backend necessário podem perder modificadores. | Não verificado |
| Input Leap[^input] | Adicionado na v3.0.0 | A nota da versão anuncia suporte a Wayland e avisa que XWayland não funcionará corretamente. O repositório está arquivado[^inputarchive]. | Não verificado |
| Barrier[^barrier] | Não verificado | A README descreve Wayland como um objetivo futuro e diz que, no fim de 2021, não havia data prevista para conclusão. | Não verificado |

## O que significa o suporte a Wayland do RoamKey

O RoamKey pode receber entradas no X11, mas o guia público não descreve X11 como sessão transmissora. Para um desktop Wayland, o guia lista GNOME 45+, KDE Plasma 6.1+ e a maioria dos compositores wlroots como compatíveis. Uma sessão Sway ou outra wlroots sem o suporte `libei` necessário no receptor pode perder eventos Control, Shift, Alt ou Super quando o dispositivo transmissor não usa o backend `layer-shell`. O Wayfire precisa de uma versão recente e do plugin `shortcuts-inhibit` na configuração[^rk].

O mesmo guia diz que o canvas, a passagem por vários computadores e os blocos de papel de parede ainda não foram testados no Linux. Verifique essas partes no seu desktop, mesmo quando o encaminhamento de teclado e mouse funciona. O comportamento da área de transferência especificamente no Wayland também está **Não verificado** nesta comparação.

![Um laptop Mac, uma tela Windows e um terminal Linux são controlados por um único teclado e mouse](/media/three-systems.webp)

## Diferenças entre as outras opções

- **Deskflow** documenta Wayland por meio de `libei` e `libportal` e informa as versões necessárias das bibliotecas Linux. A README também alerta que alguns recursos Wayland podem não existir ou apresentar falhas[^deskflow].
- **Lan Mouse** publica uma matriz de backends. Ela lista captura wlroots, `libei` para GNOME e KDE e um portal de área de trabalho remota para emulação de entrada. O backend X11 é marcado como somente receptor, e as instruções do Wayfire incluem `shortcuts-inhibit`[^lan].
- **Input Leap** anunciou suporte a Wayland na v3.0.0, com um alerta sobre XWayland. Como o repositório está arquivado, confira a versão que pretende instalar e não presuma que haverá correções posteriores[^input][^inputarchive].
- **Barrier** ainda descreve Wayland como trabalho futuro na README. A página não fornece uma lista atual de compositores compatíveis, por isso esta comparação marca sua entrada Wayland como **Não verificado**[^barrier].

## Qual testar primeiro?

- Se seu desktop é GNOME 45+, KDE Plasma 6.1+ ou um compositor wlroots listado, compare as limitações do RoamKey com a matriz de backends do Lan Mouse. Os dois projetos documentam caminhos Wayland e condições específicas do compositor[^rk][^lan].
- Se você quer uma configuração baseada em `libei` e `libportal`, o Deskflow documenta essas dependências e seus problemas conhecidos no Wayland[^deskflow].
- Se você já tem um build Input Leap v3.0.0, as notas de versão cobrem Wayland e alertam sobre XWayland. O repositório arquivado é motivo para conferir o build exato, em vez de presumir manutenção contínua[^input][^inputarchive].
- Se Wayland é obrigatório, a própria README do Barrier não oferece hoje um caminho compatível em que você possa confiar[^barrier].

Nenhum programa desta tabela transmite a tela do outro computador. Eles compartilham entradas pela rede, então o compositor e as permissões de captura em cada computador continuam decidindo o que funciona. Para RoamKey, instale a mesma versão pública em todos os computadores e comece pelo [guia Linux](/guides/roamkey-on-linux/). A [comparação entre Mac e Windows](/compare/free-software-kvm-for-mac-and-windows/) trata de outro par de sistemas.

[^rk]: RoamKey public guide for version 0.19.2, OS support and caveats, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README, Wayland FAQ and Linux requirements, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README, OS support and detailed backend matrix, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 release notes, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap repository archive notice, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README, Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
