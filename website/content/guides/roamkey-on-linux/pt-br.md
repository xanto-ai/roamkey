---
title: "Usar o RoamKey no Linux: Wayland, X11 e compilação a partir do código-fonte"
description: O que o RoamKey faz no Linux sob Wayland e sob X11, o que ainda não funciona ali e como compilá-lo a partir do código-fonte, já que não há pacote.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

O RoamKey roda no Linux, mas ainda não há pacote, então você o compila a partir do código-fonte. Sob Wayland, um computador Linux pode controlar outros computadores e ser controlado. Sob X11, ele só pode ser controlado. O texto da área de transferência funciona. Copiar arquivos ainda não é suportado no Linux, e organizar vários computadores não foi testado ali.

## O que funciona no Linux

| Recurso | No Linux |
| --- | --- |
| Controlar outros computadores | Sob Wayland; não sob X11 |
| Ser controlado | Sob Wayland e X11 |
| Texto da área de transferência | Sim |
| Copiar e arrastar arquivos | Ainda não |
| Organizar vários computadores | Ainda não testado |
| Instalador ou pacote | Nenhum; compile a partir do código-fonte |

A mesma tabela para os três sistemas está em [Suporte por sistema](/docs/os-support/).

![Um único teclado e mouse, ligados ao computador Windows no meio, controlam também um Mac portátil e um computador Linux; uma disposição de vários computadores com Linux ainda não foi testada](/media/three-systems.webp)

## Sob Wayland

Estes desktops são suportados:

- GNOME 45 ou posterior
- KDE Plasma 6.1 ou posterior
- A maioria dos compositores baseados em wlroots, incluindo Sway 1.8 ou posterior, Hyprland e Wayfire

O RoamKey escolhe sozinho como ler e reproduzir a entrada, conforme o desktop. No GNOME e no KDE Plasma ele usa a libei e, para reproduzir a entrada, também pode usar o portal `RemoteDesktop` do desktop. Nos compositores wlroots ele usa o protocolo layer-shell para ler a entrada e os protocolos de ponteiro e teclado virtuais do wlroots para reproduzi-la.

Três problemas conhecidos:

- **Teclas modificadoras em compositores wlroots.** Um compositor wlroots sem suporte à libei, quando é o computador controlado, trata as teclas modificadoras Ctrl, Shift, Alt e Super somente se o computador que envia a entrada usar o método layer-shell. Com outro remetente, essas teclas não funcionam.
- **Wayfire.** Use uma versão recente e adicione `shortcuts-inhibit` à lista de plugins na configuração do Wayfire. Sem isso, o RoamKey não consegue ler a entrada.
- **Organizar vários computadores.** A área de disposição, a travessia de vários computadores em sequência e os blocos com papel de parede não foram testados no Linux. Podem não funcionar ali como descrito.

## Sob X11

Sob X11, o RoamKey pode reproduzir a entrada, mas não pode lê-la. Na prática, um computador X11 pode ser controlado por um computador principal que execute macOS, Windows ou Linux sob Wayland, e o teclado e o mouse dele não podem passar para outros computadores. Ler a entrada sob X11 está no roteiro e ainda não foi feito.

## Compilar a partir do código-fonte

O RoamKey ainda não está nos repositórios de pacotes do Arch, do Fedora nem do nixpkgs. Você precisa do Rust e dos pacotes de desenvolvimento do GTK 4 e da libadwaita. Depois, um comando o compila e instala:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

O programa vai parar em `~/.cargo/bin`. Os nomes dos pacotes para Debian e Ubuntu, Arch, Fedora e Nix estão em [Compilar a partir do código-fonte](/docs/building-from-source/).

## Depois da compilação

- **Iniciar.** Execute `roamkey`. A janela abre, e os passos são os mesmos dos outros sistemas: veja [Primeiros passos](/docs/getting-started/).
- **Firewall.** O RoamKey usa a porta UDP 4252, a menos que você tenha escolhido outra, e o mesmo número de porta em TCP para textos longos. Execute `sudo roamkey firewall`. Com ufw ou firewalld, ele adiciona a regra sozinho; com nftables ou iptables, ele só mostra o comando, e você mesmo o executa. Ele abre apenas UDP. Para textos longos, libere você mesmo também o mesmo número de porta em TCP.
- **Iniciar no login.** O RoamKey se registra para iniciar quando você faz login, com um arquivo em `~/.config/autostart/`. Uma cópia que roda a partir do diretório `target` de uma cópia do código-fonte nunca é registrada.
- **Sem janela.** `roamkey daemon` executa o RoamKey em segundo plano, por exemplo como um serviço de usuário do systemd. Veja [Linha de comando](/docs/command-line/).
- **Configurações e logs.** O arquivo de configuração é `~/.config/roamkey/config.toml`, e o log fica em `~/.local/state/roamkey/`. Veja [Configuração](/docs/configuration/).

## O que ainda não funciona

- **Arquivos.** Um computador Linux não participa de copiar nem arrastar arquivos. Teclado, mouse e texto da área de transferência funcionam como de costume. Nas configurações dos outros computadores, **Enviar arquivos** e **Receber arquivos** não podem ser usados para um computador Linux: ficam em cinza.
- **Textos longos, ainda não testados.** Copiar textos com mais de alguns quilobytes é novo e ainda não foi testado no Linux. Há também alguns limites que valem apenas para o Linux. Eles estão listados em [Sincronização da área de transferência](/docs/clipboard-sync/#long-text).
- **Ser o computador principal sob X11.** Veja acima.
- **Um pacote.** Ainda não há pacote para Linux, e o RoamKey não se atualiza sozinho. Para atualizar, encerre o RoamKey, compile a nova versão e instale-a sobre a antiga. Use a mesma versão em todos os computadores.
- **Alguns textos no seu idioma.** A entrada de desktop existe apenas em inglês, alemão e chinês simplificado.

Várias partes do RoamKey ainda não foram testadas no Linux. Se algo não funcionar no seu desktop, [abra uma issue no GitHub](https://github.com/xanto-ai/roamkey/issues) e informe a sua distribuição, o seu desktop e se a sessão é Wayland ou X11. Os relatos de desktops Linux são os que mais ajudam agora.
