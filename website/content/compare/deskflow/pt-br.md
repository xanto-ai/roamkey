---
title: RoamKey e Deskflow comparados
description: O RoamKey e o Deskflow são grátis e de código aberto. Esta página compara sistemas, área de transferência, criptografia, configuração e manutenção, com fontes para o Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

O RoamKey e o Deskflow são programas grátis e de código aberto que compartilham um teclado e um mouse, e o Deskflow, como o RoamKey, criptografa a conexão por padrão[^dreadme]. A principal diferença é alcance contra configuração. O Deskflow lista mais sistemas, incluindo FreeBSD e Macs Intel, e declara compatibilidade de rede com o Input Leap, o Barrier e o Synergy 1[^dreadme]. O RoamKey encontra sozinho os outros computadores e tem instaladores assinados para macOS e Windows. O Deskflow é para quem precisa desses sistemas ou dessa compatibilidade. O RoamKey é para quem tem Macs, PCs com Windows e desktops Linux com Wayland e não quer digitar endereços.

![RoamKey: O cursor vai de um Mac para um computador Windows, o texto é digitado lá com o mesmo teclado, e o cursor volta](/media/mac-windows.webp)

## Lado a lado

| | RoamKey | Deskflow |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. Sem nível pago. | Grátis e de código aberto, sob GPL-2.0 com uma exceção para o OpenSSL[^dreadme]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte: GNOME 45 ou posterior, KDE Plasma 6.1 ou posterior e a maioria dos compositores baseados em wlroots. Sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | Windows 10 v1809 ou superior. macOS 13 ou superior para as compilações do projeto para Apple silicon; macOS 12 ou superior para Macs Intel ou compilações locais. O Linux precisa de libei 1.3+ e libportal 0.8+ para o servidor e o cliente, e de Qt 6.7+ para a interface; para sistemas que não atendem a isso, o README sugere o Flatpak. O FreeBSD é oficialmente suportado. O Wayland é suportado, com a observação "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| Conta ou hardware especial | Sem conta. O computador principal é o que tem o teclado e o mouse ligados. | Não verificado. As páginas que lemos não mencionam nem conta nem hardware especial. |
| Área de transferência e arquivos | Texto simples, até 100 MiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | O compartilhamento da área de transferência é suportado[^dreadme]. Uma configuração limita o tamanho da área de transferência, em megabytes, e outra desativa o compartilhamento da área de transferência[^dconfig]. As notas da v1.27.0 listam suporte à área de transferência no Wayland[^d127]. Quais formatos, como texto e imagens: Não verificado. Copiar ou arrastar arquivos: Não verificado. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. Cada computador tem o seu próprio certificado. | A criptografia TLS vem ativada por padrão[^dreadme]. A configuração `tlsEnabled` tem o padrão `true`[^dconfig]. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; arraste cada um para a disposição. Os instaladores são assinados, e o app do macOS é notarizado pela Apple. | Uma interface e um arquivo de configuração em texto simples; o cliente recebe o endereço IP ou o nome do host do servidor[^dconfig]. Sem descoberta automática, e o projeto não pretende desenvolver uma, segundo uma página do wiki marcada como correta em outubro de 2024[^forks]. Ele pode rodar pela linha de comando sem a interface[^dwiki]. O README diz que o macOS informa que apps sem assinatura estão danificados, porque o projeto não usa um certificado da Apple para a notarização, e que o Windows precisa do Microsoft Visual C++ Redistributable instalado separadamente[^dreadme]. Organizar os computadores arrastando: Não verificado. |
| Manutenção | Versão 0.19.2, lançada em 2026-12-25. A primeira versão pública foi a 0.19.0, em 2026-12-22. O RoamKey não se atualiza sozinho. | Última versão v1.27.0, publicada em 2026-10-01[^dlatest]. Uma compilação contínua de pré-lançamento, "Continuous v1.27.0.38", tem data de 2026-12-23[^dreleases]. O repositório não está arquivado, e o último push dele é de 2026-12-23[^drepo]. |

## Quando o Deskflow é a melhor escolha

- **Você precisa de um sistema que o RoamKey não cobre.** O Deskflow cita Windows, macOS, Linux e sistemas derivados do BSD, suporta oficialmente o FreeBSD e suporta Macs Intel a partir do macOS 12[^dreadme]. O RoamKey só tem instaladores para Macs com Apple silicon e Windows de 64 bits.
- **Alguns dos seus computadores já executam um programa relacionado.** O Deskflow, a partir da v1.17.0.96, é compatível em rede com o Input Leap, o Barrier e o Synergy 1; o Synergy 3 ainda não é compatível[^dreadme]. Com o RoamKey, todos os computadores precisam executar o RoamKey.
- **Você não quer compilar a partir do código-fonte no Linux.** Para sistemas Linux que não atendem aos requisitos de bibliotecas dele, o README do Deskflow sugere o Flatpak[^dreadme]. O RoamKey ainda não tem pacote para Linux.
- **Você quer definir o limite da área de transferência por conta própria.** O Deskflow tem uma configuração para o limite de tamanho da área de transferência, contado em megabytes[^dconfig]. No RoamKey, o limite do texto é fixo, de 100 MiB por cópia, e um texto mais longo não é enviado.
- **Você valoriza uma longa história.** O Deskflow foi criado como Synergy em 2001 por Chris Schoeneman[^dreadme]. Ele é o projeto upstream oficial do Synergy, que o patrocina contribuindo com código e apoio financeiro[^drel].

## Quando o RoamKey é a melhor escolha

- **Você não quer digitar endereços.** No RoamKey, o computador principal encontra sozinho os outros computadores na rede local, e um computador novo não recebe nada até que você o arraste para a disposição. Segundo o wiki dele, o Deskflow não tem descoberta automática[^forks].
- **Você quer instaladores que abrem sem passos extras.** O app do RoamKey para macOS é assinado com um Developer ID e notarizado pela Apple, e o instalador do Windows é assinado e não precisa de direitos de administrador. Para o Deskflow, veja as observações sobre notarização e sobre o Visual C++ Redistributable no README dele[^dreadme].
- **Os seus desktops Linux usam Wayland.** O RoamKey pode controlar e ser controlado sob Wayland no GNOME 45 ou posterior, no KDE Plasma 6.1 ou posterior e na maioria dos compositores baseados em wlroots, e o texto da área de transferência funciona ali. O README do Deskflow diz que o Wayland é suportado e que alguns recursos podem estar indisponíveis ou quebrados no Wayland[^dreadme]. O RoamKey tem limites próprios no Linux: ainda não há cópia de arquivos, e nem textos longos nem a organização de vários computadores foram testados ali.

![RoamKey: A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

## Como migrar

O Deskflow é configurado com um servidor e clientes, e cada cliente recebe o endereço do servidor[^dconfig]. O RoamKey não tem endereços para digitar: você escolhe o computador principal, que é o que tem o teclado e o mouse, e ele encontra os outros.

1. Instale o RoamKey em todos os computadores, pela [página de download](/download/) ou, no Linux, [compilando a partir do código-fonte](/docs/building-from-source/).
2. Siga [Primeiros passos](/docs/getting-started/): **Usar como computador principal** e depois arraste os outros para a disposição.

Se um computador não for encontrado, o RoamKey também pode adicioná-lo pelo endereço IP; veja [Adicionar um computador](/docs/adding-a-computer/). Os outros programas estão na [visão geral](/compare/software-kvm-overview/).

[^dreadme]: Repositório do Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositório do Deskflow, documentação de configuração, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, notas da versão v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki do Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki do Deskflow, página inicial, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki do Deskflow, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Interface do GitHub, última versão do Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Interface do GitHub, versões do Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Interface do GitHub, repositório do Deskflow, <https://api.github.com/repos/deskflow/deskflow>.
