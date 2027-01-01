---
title: "O RoamKey no macOS, no Windows e no Linux: o que funciona onde"
description: Quais sistemas e desktops Linux o RoamKey suporta, o que cada um consegue fazer, os problemas conhecidos e o backend que o RoamKey usa em cada desktop.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre os sistemas suportados, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

O RoamKey roda no macOS, no Windows e no Linux. O macOS e o Windows têm instaladores; o Linux é compilado a partir do código-fonte. No Linux, um computador pode ser o computador principal nos desktops Wayland suportados, mas no X11 ele só pode ser controlado. Copiar arquivos funciona no macOS e no Windows e ainda não é suportado no Linux. Não há versão para celulares nem tablets.

## O que funciona onde

| Recurso | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Controlar outros computadores | Sim | Sim | Wayland; não X11 |
| Ser controlado | Sim | Sim | Wayland e X11 |
| Texto da área de transferência | Sim | Sim | Sim |
| Copiar e arrastar arquivos | Sim | Novo, precisa de testes | Ainda não |
| Organizar vários computadores | Sim | Sim | Ainda não testado |

A sincronização da área de transferência cobre texto simples de até 100 MiB por cópia, e arquivos. Imagens e texto formatado não são sincronizados.

![Um único teclado e mouse, ligados ao computador Windows no meio, controlam também um Mac portátil e um computador Linux; uma disposição de vários computadores com Linux ainda não foi testada](/media/three-systems.webp)

## Sistemas e desktops suportados

- **macOS**: o instalador exige Apple silicon e macOS 15 ou posterior. Em um Mac Intel, compile o RoamKey a partir do código-fonte.
- **Windows**: o instalador exige Windows 10 ou posterior de 64 bits.
- **Linux**: GNOME 45 ou posterior, KDE Plasma 6.1 ou posterior e a maioria dos compositores baseados em wlroots, incluindo Sway 1.8 ou posterior, Hyprland e Wayfire. Ainda não há pacote para Linux; veja [Compilar o RoamKey a partir do código-fonte](/docs/building-from-source/).

A instalação está descrita em [Instalar o RoamKey](/docs/installation/).

## Problemas conhecidos

- **X11** tem atualmente apenas emulação de entrada. Um computador com X11 só pode ser usado do lado receptor: ele pode ser controlado, mas não pode controlar outros computadores.
- **Sway e outros compositores baseados em wlroots.** Os compositores sem libei do lado receptor atualmente não tratam eventos de teclas modificadoras no lado do cliente. As teclas Ctrl, Shift, Alt e Super então não funcionam quando o computador que envia não usa o backend `layer-shell`.
- **Wayfire.** Use uma versão recente do [Wayfire](https://github.com/WayfireWM/wayfire) (ela precisa ser posterior a 23 de outubro) e adicione `shortcuts-inhibit` à lista de plugins na configuração do Wayfire. Caso contrário, a captura de entrada não funciona.
- **Windows.** O cursor do mouse fica invisível ao enviar entrada para um sistema Windows se não houver um mouse real conectado a essa máquina.
- **Organizar computadores.** A área de disposição, a travessia de vários computadores e os blocos com papel de parede ainda não foram testados no Linux e podem não funcionar ali como descrito. Os outros limites da disposição estão em [Organizar os computadores](/docs/arranging-computers/#limits).
- **Textos longos.** Copiar textos com mais de alguns quilobytes é novo. Até agora, isso só foi testado no macOS, ainda não no Windows nem no Linux, e no Linux há alguns limites próprios; veja [Textos longos](/docs/clipboard-sync/#long-text).
- **Arquivos.** Os limites de copiar e arrastar arquivos estão em [Copiar e arrastar arquivos](/docs/copying-files/).

## Celulares e tablets

O RoamKey é um software de desktop para macOS, Windows e Linux. Não há versão para celulares nem tablets.

## Backends de captura e emulação

Para enviar eventos, um computador precisa de um backend de captura de entrada. Para receber eventos, ele precisa de um backend de emulação de entrada e de um backend de captura de entrada. O RoamKey escolhe automaticamente um backend adequado, com base no ambiente de desktop ou compositor ativo.

### Emulação de entrada

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sim | | | | | |
| Wayland (KDE) | | Sim | Sim | | | |
| Wayland (GNOME) | | Sim | Sim | | | |
| Windows | | | | Sim | | |
| macOS | | | | | Sim | |
| X11 | | | | | | Sim |

- `wlroots` usa os protocolos [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) e [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). A maioria dos compositores baseados em wlroots os tem.
- `libei` usa a [libei](https://gitlab.freedesktop.org/libinput/libei). Está disponível no GNOME 45 ou posterior e no KDE Plasma 6.1 ou posterior.
- `xdp` usa o [portal remote-desktop do freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Está disponível no GNOME e no Plasma.
- `x11`, `windows` e `macos` são os backends para sessões X11, Windows e macOS.

### Captura de entrada

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Sim | | | | |
| Wayland (KDE) | Sim | Sim | | | |
| Wayland (GNOME) | | Sim | | | |
| Windows | | | Sim | | |
| macOS | | | | Sim | |
| X11 | | | | | Ainda não |

- `layer-shell` cria uma janela de um pixel de largura nas bordas das telas para capturar o cursor, usando o [protocolo layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` usa a [libei](https://gitlab.freedesktop.org/libinput/libei). Está disponível no GNOME 45 ou posterior e no KDE Plasma 6.1 ou posterior.
- `windows` e `macos` são os backends de captura de entrada no Windows e no macOS.
- A captura `x11` ainda não está disponível; ela está em desenvolvimento.
- No Hyprland, o RoamKey prefere automaticamente a captura `layer-shell`, porque a conexão ou desconexão de monitores ali pode perturbar a captura pelo portal. Uma escolha explícita de backend continua tendo precedência.
- Os computadores que executam a versão atual trocam a disposição completa dos monitores. Entrar em uma tela, voltar dela e posicionar o cursor passam então a seguir as bordas externas reais, também quando os monitores estão escalonados ou em coordenadas negativas. Os computadores mais antigos continuam usando um retângulo em volta de todas as telas.
- No `layer-shell`, quando o RoamKey devolve o cursor a este computador como alternativa local, ele posiciona o cursor na borda atual da tela depois de liberar o bloqueio do cursor, se o compositor tiver entrada de ponteiro virtual. Os outros compositores usam a dica de posição do bloqueio do cursor.
