---
title: RoamKey e Lan Mouse comparados
description: O RoamKey é uma versão modificada do Mousehop, um fork do Lan Mouse. O que os dois programas têm em comum, onde diferem e qual combina com qual mesa.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

O RoamKey e o Lan Mouse têm as mesmas raízes: o RoamKey é uma versão modificada do Mousehop, que por sua vez é um fork do lan-mouse[^roamkey]. O RoamKey não é afiliado a nenhum dos dois projetos nem endossado por eles e não consegue se conectar a eles. A principal diferença é o que foi acrescentado por cima. O RoamKey encontra computadores sozinho, organiza qualquer número deles em uma área de disposição e sincroniza texto e arquivos da área de transferência; o Lan Mouse tem pacotes em várias distribuições Linux e ainda não suporta a área de transferência[^lmreadme]. O Lan Mouse é para quem quer o projeto original, sobretudo no Linux. O RoamKey é para mesas mistas de Macs e PCs com Windows que também precisam de copiar e colar.

## O que os dois têm em comum

Os dois são software livre sob a GPL, versão 3[^lmlicense]. Os dois criptografam a entrada do teclado e do mouse com DTLS, e o README do Lan Mouse traz a mesma observação do guia do RoamKey: no momento não há mitigações contra ataques de canal lateral baseados em tempo[^lmreadme]. Os dois listam os mesmos desktops Linux, e em ambos um computador Linux sob X11 só pode ficar do lado receptor[^lmreadme]. Os dois têm uma interface de linha de comando e um modo em segundo plano[^lmreadme].

## Lado a lado

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. | Grátis e de código aberto. O arquivo de licença é a GNU GPL versão 3[^lmlicense], e o `Cargo.toml` declara `GPL-3.0-or-later`[^lmcargo]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte: GNOME 45 ou posterior, KDE Plasma 6.1 ou posterior e a maioria dos compositores baseados em wlroots. Sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | GNOME >= 45; KDE Plasma >= 6.1; a maioria dos compositores baseados em wlroots, incluindo Sway (>= 1.8), Hyprland e Wayfire; Windows; macOS. O X11 só tem emulação de entrada, então só pode ficar do lado receptor. O README diz que o app do macOS não é notarizado pela Apple. Ele também cita um app de prova de conceito para Android e iOS, de outro autor, que pode ser usado como controle remoto[^lmreadme]. Versões mínimas do Windows e do macOS: Não verificado. |
| Conta ou hardware especial | Sem conta. O computador principal é o que tem o teclado e o mouse ligados. | Se é preciso uma conta: Não verificado. Uma conexão é configurada autorizando a impressão digital do certificado do outro computador, com **Authorize** na interface[^lmreadme]. |
| Área de transferência e arquivos | Texto simples, até 4 KiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | A área de transferência ainda não é suportada: "Clipboard support" é um item em aberto no roteiro do README[^lmreadme]. Transferência de arquivos: Não verificado; o README não a menciona. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | Todo o tráfego de rede é criptografado, com a implementação de DTLS do WebRTC.rs[^lmreadme]. |
| Configuração | Clique em **Usar como computador principal** no computador com o teclado e o mouse. Os outros são encontrados sozinhos; clique em **Permitir** em cada um. Arraste os blocos para qualquer lado, em qualquer quantidade. Adicionar um computador pelo endereço IP é a alternativa. | Na interface, clique em **Add** e digite o nome do host do outro computador; o computador que recebe autoriza a impressão digital. Um arquivo de configuração, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, tem as posições esquerda, direita, superior e inferior. Há uma interface de linha de comando e um modo em segundo plano, `lan-mouse daemon`. A porta UDP 4242, ou a que você escolher, precisa estar aberta no firewall[^lmreadme]. Descoberta automática: Não verificado. |
| Manutenção | A versão 0.19.0, lançada em 2026-12-22, é a primeira versão pública. | Em 2026-12-24 às 15:23 UTC, a última versão no GitHub era a v0.11.0, publicada em 2026-06-12[^lmlatest]; a anterior, v0.10.0, é de 2024-11-07[^lmreleases]. O repositório também tem uma tag v0.12.0[^lmtags], em um commit de 2026-12-24, 12:48 UTC, com a mensagem "chore: Release"[^lmcommits], e o crates.io mostrava a 0.12.0 como a versão estável mais recente[^lmcrates]. Naquele momento a lista de versões no GitHub não continha a v0.12.0[^lmreleases]. O repositório não está arquivado, e o último push dele é de 2026-12-24[^lmrepo]. |

## Quando o Lan Mouse é a melhor escolha

- **Você quer um pacote para Linux.** O Lan Mouse está no repositório oficial do Arch, no nixpkgs e no repositório Terra do Fedora, e no Windows pode ser instalado com o winget[^lmreadme]. O RoamKey ainda não tem pacote para Linux e é compilado a partir do código-fonte.
- **O Linux é o seu sistema principal.** O Lan Mouse cobre muitos desktops Linux, em particular compositores baseados em wlroots como o Sway e o Hyprland, e o README dele descreve um serviço do systemd[^lmreadme]. O RoamKey lista os mesmos desktops, mas as partes mais novas dele têm limites ali: copiar arquivos ainda não é suportado no Linux, e organizar vários computadores não foi testado no Linux.
- **Você quer o projeto original.** O Lan Mouse é onde este código começou, e o repositório dele tem uma tag nova, v0.12.0, em um commit do dia em que verificamos[^lmtags][^lmcommits]. O RoamKey existe graças a esse trabalho.
- **Você não precisa de uma área de transferência compartilhada.** Se mover o cursor e digitar é tudo o que você quer, o Lan Mouse faz isso com criptografia para todo o tráfego[^lmreadme].

## Quando o RoamKey é a melhor escolha

- **Você quer copiar e colar entre computadores.** O RoamKey sincroniza texto da área de transferência, até 4 KiB por cópia, e copia arquivos e pastas entre macOS e Windows. No Lan Mouse, o suporte à área de transferência ainda é um item em aberto no roteiro[^lmreadme].
- **Você não quer digitar nomes de host.** No RoamKey, o computador principal encontra sozinho os outros computadores na rede local, e um computador novo não recebe nada até que você clique em **Permitir**.
- **Você quer posicionar os computadores livremente.** O RoamKey tem uma área de disposição onde você arrasta blocos para qualquer lado, e o cursor pode atravessar vários computadores em sequência. O arquivo de configuração do Lan Mouse tem quatro posições: esquerda, direita, superior e inferior[^lmreadme].
- **Você usa um Mac.** O app do RoamKey para macOS é assinado com um Developer ID e notarizado pela Apple. O README do Lan Mouse diz que o app dele para macOS não é notarizado[^lmreadme].
- **Você quer a interface no seu idioma.** O RoamKey vem em 18 idiomas e alterna entre eles sem reiniciar.

## Como migrar

O RoamKey não consegue se conectar ao lan-mouse, então todos os computadores mudam ao mesmo tempo[^roamkey].

1. Instale o RoamKey em todos os computadores: a [página de download](/download/) tem os instaladores, e [Compilar a partir do código-fonte](/docs/building-from-source/) cobre o Linux.
2. Clique em **Usar como computador principal** no computador com o teclado e o mouse e depois em **Permitir** em cada um dos outros; veja [Primeiros passos](/docs/getting-started/).

O RoamKey usa a própria porta, 4252 por padrão: UDP para a entrada e o mesmo número em TCP para arquivos. Verifique a regra do firewall se você criou uma à mão. [O RoamKey no Linux](/guides/roamkey-on-linux/) trata do Linux com mais detalhes, e a [visão geral](/compare/software-kvm-overview/) tem os outros programas.

[^roamkey]: README do RoamKey para a versão 0.19.0, seção "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Repositório do Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositório do Lan Mouse, arquivo de licença, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Repositório do Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Interface do GitHub, última versão do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Interface do GitHub, versões do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Interface do GitHub, tags do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Interface do GitHub, commits do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Interface do crates.io, o crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Interface do GitHub, repositório do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.
