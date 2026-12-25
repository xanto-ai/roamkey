---
title: O RoamKey comparado com o Input Leap e o Barrier
description: O Input Leap está arquivado e o Barrier não é mais mantido. O que os dois programas cobrem, com uma fonte para cada afirmação, e o que o RoamKey faz de diferente.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

O Barrier e o Input Leap são programas grátis e de código aberto da mesma família: o Barrier nasceu como fork do código do Synergy 1.9[^breadme], e o Input Leap é um fork do Barrier feito pelas pessoas que mantinham o Barrier[^ilreadme]. A principal diferença em relação ao RoamKey hoje é a manutenção. O repositório do Input Leap foi arquivado em 26 de julho de 2026 e é somente leitura[^ilreadme], e as notas do Barrier v2.4.0 dizem que o Barrier não é mais mantido[^b240]. Os dois continuam sendo uma opção para quem já os usa ou tem sistemas que os programas mais novos não cobrem. O RoamKey é para quem monta algo novo em Macs, PCs com Windows e desktops Linux com Wayland atuais.

![RoamKey: Três computadores com três teclados e três mouses; dois dos conjuntos saem da mesa, e um basta para os três computadores](/media/one-desk.webp)

## Lado a lado

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. | Grátis e de código aberto. O arquivo de licença é a GNU GPL versão 2 com uma isenção que permite o OpenSSL[^illicense]. | Grátis e de código aberto. O arquivo de licença é a GNU GPL versão 2 com uma exceção para o OpenSSL[^blicense]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte, para desktops Wayland; sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | Windows 10 e 11; macOS 10.12 e mais novos; Linux; FreeBSD; OpenBSD. Sem Windows de 32 bits[^ilreadme]. O suporte a Wayland veio com a v3.0.0, com a observação de que o XWayland não vai funcionar direito[^il300]. | Windows 7, 8, 8.1, 10 e 11; macOS, onde a interface precisa de 10.12 Sierra ou mais novo; Linux; FreeBSD; OpenBSD. Sem Windows de 32 bits. O Wayland não é suportado: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Conta ou hardware especial | Sem conta. O computador principal é o que tem o teclado e o mouse ligados. | Não verificado. As páginas que lemos não mencionam nenhum dos dois. | Não verificado. As páginas que lemos não mencionam nenhum dos dois. |
| Área de transferência e arquivos | Texto simples, até 100 MiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | O compartilhamento da área de transferência é suportado, mas não atualmente no Linux com Wayland. Arrastar e soltar não funciona no Linux[^ilreadme]. A v3.0.0 acrescentou um limite de tamanho da área de transferência e, sob X11, a conversão ao copiar e colar imagens png, tiff, jpg e webp[^il300]. | O compartilhamento da área de transferência é suportado. Arrastar e soltar não funciona no Linux[^breadme]. A v2.4.0 acrescentou `--drop-target`, que "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | Não verificado. O README e as notas de versão que lemos não dizem se a criptografia vem ativada por padrão. | Desde a v2.4.0, a criptografia é o padrão na linha de comando: `--enable-crypto` passou a ser o padrão e `--disable-crypto` a desativa. As conexões SSL são confirmadas com impressões digitais SHA256. A verificação da identidade dos clientes vem desativada por padrão[^b240]. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; arraste cada um para a disposição, para o lugar que ele ocupa na sua mesa. | No servidor, arraste uma tela nova para a grade; os nomes das telas precisam coincidir exatamente, inclusive maiúsculas e minúsculas. No cliente, digite o endereço IP do servidor ou use o Bonjour ou a configuração automática quando solicitado. `--config` carrega um arquivo de configuração[^ilreadme]. | Os mesmos passos: telas arrastadas para uma grade no servidor, o endereço IP do servidor ou a configuração automática do Bonjour no cliente e `--config` para um arquivo de configuração[^breadme]. |
| Manutenção | Versão 0.19.2, lançada em 2026-12-25. A primeira versão pública foi a 0.19.0, em 2026-12-22. | A página do repositório diz: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Última versão v3.0.3, publicada em 2025-06-13[^illatest]. Último commit no branch padrão: 2025-11-27[^ilcommits]. | As notas da v2.4.0 dizem: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Última versão v2.4.0, publicada em 2021-11-01[^blatest]. Último commit no branch padrão: 2022-02-04[^bcommits]. O próprio repositório não está arquivado[^brepo]. |

## Quando o Input Leap ou o Barrier é a melhor escolha

- **Eles já funcionam para você.** Se a sua configuração funciona hoje, nada obriga a mudar. Antes de contar com qualquer um dos dois por vários anos, leia o aviso de arquivamento do Input Leap[^ilreadme] e a nota de manutenção do Barrier[^b240] citados na tabela.
- **Você tem um sistema mais antigo.** O Barrier lista Windows 7, 8 e 8.1[^breadme], e o Input Leap lista macOS 10.12 e mais novos[^ilreadme]. Os instaladores do RoamKey exigem Windows 10 ou posterior de 64 bits, ou macOS 15 ou posterior em Apple silicon.
- **Você usa FreeBSD ou OpenBSD.** Os dois programas os listam[^ilreadme][^breadme]. O RoamKey cobre macOS, Windows e Linux.
- **Você quer um pacote da sua distribuição.** O README do Barrier aponta para uma lista de pacotes em muitas distribuições[^breadme]. O RoamKey ainda não tem pacote para Linux e é compilado a partir do código-fonte.
- **Você copia imagens sob X11.** A v3.0.0 do Input Leap acrescentou a conversão de imagens png, tiff, jpg e webp na área de transferência sob X11[^il300]. O RoamKey sincroniza texto simples e arquivos, não imagens.

## Quando o RoamKey é a melhor escolha

- **Você quer um programa com uma versão atual.** O RoamKey 0.19.2 foi lançado em 2026-12-25. Para o estado do Input Leap e do Barrier, veja a linha de manutenção acima[^ilreadme][^b240].
- **Seu desktop Linux usa Wayland.** O RoamKey pode controlar e ser controlado sob Wayland no GNOME 45 ou posterior, no KDE Plasma 6.1 ou posterior e na maioria dos compositores baseados em wlroots, e o texto da área de transferência funciona no Linux. O Barrier não suporta o Wayland[^breadme], e o Input Leap atualmente não compartilha a área de transferência no Linux com Wayland[^ilreadme].
- **Você não quer digitar nomes de tela e endereços.** No RoamKey, o computador principal encontra sozinho os outros computadores na rede local. Um computador novo não recebe nada até que você o arraste para a disposição.
- **Você copia arquivos entre um Mac e um PC com Windows.** O RoamKey copia arquivos e pastas entre macOS e Windows; no Windows isso é novo e precisa de mais testes. Veja [Copiar arquivos](/docs/copying-files/).
- **Você quer criptografia sem uma chave para ativar.** O RoamKey sempre criptografa a entrada do teclado e do mouse com DTLS e os arquivos com TLS. [Criptografia](/docs/encryption/) descreve contra o que isso protege.

## Como migrar

Se você quer ficar perto do que já tem, veja primeiro o Deskflow: o README dele declara que o Deskflow, a partir da v1.17.0.96, é compatível em rede com o Input Leap e o Barrier[^dreadme]. Veja [RoamKey e Deskflow comparados](/compare/deskflow/).

Com o RoamKey, todos os computadores precisam executar o RoamKey, então todos mudam juntos:

1. Instale o RoamKey em todos os computadores pela [página de download](/download/).
2. Clique em **Usar como computador principal** no computador com o teclado e o mouse e depois arraste cada um dos outros para a disposição. [Primeiros passos](/docs/getting-started/) tem os detalhes.

Nomes de tela não são necessários: cada computador aparece com o próprio nome. Todos os programas estão na [visão geral](/compare/software-kvm-overview/).

![RoamKey: Três computadores lado a lado na área de disposição, cada um sob o próprio nome, com o computador principal no meio](/media/window-three.en.webp)

[^ilreadme]: Repositório do Input Leap, README e aviso de arquivamento, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositório do Input Leap, arquivo de licença, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, notas da versão v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Interface do GitHub, última versão do Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Interface do GitHub, commits do Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Repositório do Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositório do Barrier, arquivo de licença, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas da versão v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interface do GitHub, última versão do Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Interface do GitHub, commits do Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Interface do GitHub, repositório do Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Repositório do Deskflow, README, <https://github.com/deskflow/deskflow>.
