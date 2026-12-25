---
title: RoamKey e Synergy comparados
description: Como o RoamKey e o Synergy diferem em preço, licença, sistemas, área de transferência, arquivos, criptografia e configuração, com uma fonte para cada afirmação sobre o Synergy.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

O Synergy é um programa comercial que compartilha um teclado e um mouse entre computadores. Ele é vendido como três produtos, Synergy 1, Synergy 3 e Synergy 4 Dragon, e cada um tem níveis que definem o número de computadores e alguns dos recursos[^features]. O RoamKey é software livre, com um único download e sem níveis. O Synergy é para quem quer uma empresa que teste cada versão e ofereça suporte ao cliente, ou que usa uma distribuição Linux de suporte de longo prazo[^sdeskflow]. O RoamKey é para quem quer um programa grátis e de código aberto para Macs, PCs com Windows e desktops Linux com Wayland, com criptografia sempre ativada.

Uma observação sobre nomes: a empresa se chamou Symless por alguns anos e voltou a se chamar Synergy em julho de 2026[^about]. O site continua em symless.com, e o rodapé dele cita a Synergy App Ltd[^shome]. A página de download chama o terceiro produto de "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Três computadores com três teclados e três mouses; dois dos conjuntos saem da mesa, e um basta para os três computadores](/media/one-desk.webp)

## Lado a lado

| | RoamKey | Synergy |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. Sem nível pago e sem limite de computadores. | Pago. Uma licença pessoal é um pagamento único[^purchase]. Preços exibidos em 2026-12-24 para um visitante dos Estados Unidos, em dólares americanos: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Em 2026-12-25, a página também oferecia a alguns visitantes uma assinatura de $5 por mês que cobre todos os produtos Synergy[^purchase]. Preços do Synergy 4 Dragon: Não verificado. A página escolhe a moeda pelo país do visitante, então os preços variam conforme a região[^purchase]. O nível define o número de computadores: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Licença: o Synergy declara que o Synergy 1 e o Core dentro do Synergy 3 e do Synergy 4 estão sob a GPL 2.0[^sdeskflow]; o wiki do Deskflow, em uma lista marcada como correta em outubro de 2024, indica o Synergy 3 como proprietário[^forks]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte: GNOME 45 ou posterior, KDE Plasma 6.1 ou posterior e a maioria dos compositores baseados em wlroots. Sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | Windows 10 e posteriores: x64 e Arm para o Synergy 1, x64 para o Synergy 3 e o Synergy 4 Dragon. macOS 12 e posteriores em Apple silicon e Intel para os três. Linux: o Synergy 1 lista a gama mais ampla, incluindo Rocky 8 e Ubuntu 22.04, em x64 e Arm; o Synergy 3 lista deb, rpm, Arch e Flatpak, em x64 e Arm; o Synergy 4 Dragon lista Debian 13, Fedora 43 e posteriores, Ubuntu 26.04 e Arch, em x64[^features]. Os três funcionam em Wayland e em X11[^sdeskflow]. A página de compra também cita o Raspberry Pi OS[^purchase]. |
| Conta ou hardware especial | Sem conta e sem chave de licença. O computador principal é o que tem o teclado e o mouse ligados, e os computadores estão na mesma rede local. | Os requisitos de sistema na página de compra: os computadores estão na mesma rede e cada um tem a própria tela. Uma conexão com a internet não é necessária para o uso. Uma licença pessoal é ativada na primeira vez que o programa inicia como servidor ou como cliente; para redes sem internet, a conta oferece uma chave serial offline[^purchase]. O Synergy 4 Dragon está em acesso antecipado e, durante esse período, não tem ativação[^features]. A página de download tem um login para descobrir qual produto você possui[^sdownload]. Se é preciso estar conectado a uma conta para executar o programa: Não verificado. |
| Área de transferência e arquivos | Texto simples, até 100 MiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | Texto e imagens são copiados e colados em todos os níveis dos três produtos. Transferência de arquivos: nenhuma no Synergy 1 e no Synergy 3; no Synergy 4 Dragon apenas nos níveis Plus e Max[^features]. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. Cada computador tem o seu próprio certificado. | Depende do produto e do nível. O TLS está no Synergy 1 Pro, no Synergy 3 Plus e Max e em todos os níveis do Synergy 4 Dragon, onde vem ativado por padrão. O Synergy 1 Basic e o Synergy 3 Lite não o incluem[^features]. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; arraste cada um para a disposição, para o lugar que ele ocupa na sua mesa. | O Synergy 1 não tem descoberta automática: você digita um endereço IP. O Synergy 3 e o Synergy 4 Dragon encontram os computadores automaticamente[^features]. Se os computadores são organizados arrastando na interface: Não verificado. |
| Manutenção | Versão 0.19.2, lançada em 2026-12-25. A primeira versão pública foi a 0.19.0, em 2026-12-22. O RoamKey não se atualiza sozinho: as versões novas são instaladas à mão. | A página de download mostrava em 2026-12-24: Synergy 1 v1.22.5 (16 de dezembro de 2026), Synergy 3 v3.9.1 (29 de outubro de 2026), Synergy 4 Dragon Beta v4.2.0 (21 de dezembro de 2026)[^sdownload]. O Synergy declara que os três são desenvolvidos e recebem novos recursos e correções[^sdeskflow]. |

## Quando o Synergy é a melhor escolha

- **Você quer uma empresa por trás do programa.** O Synergy se descreve como o produto comercial construído sobre o Deskflow, o projeto de código aberto. A empresa testa as versões antes de publicá-las e oferece suporte ao cliente, e as licenças comerciais dela acrescentam suporte prioritário, configurações bloqueadas e ajuda para instalá-lo em muitos computadores[^sdeskflow]. No RoamKey, os erros e as dúvidas vão para a lista de issues no GitHub.
- **Você usa uma distribuição Linux de suporte de longo prazo.** O Synergy 1 suporta essas distribuições, por exemplo Ubuntu 22.04 e Rocky Linux 8[^sdeskflow]. O RoamKey ainda não tem pacote para Linux e é compilado a partir do código-fonte.
- **Os seus computadores Linux usam X11.** O Synergy declara que os três produtos funcionam em X11 e em Wayland[^sdeskflow]. Com o RoamKey, um computador Linux sob X11 só pode ser controlado.
- **Você tem um Mac Intel ou um macOS mais antigo.** O Synergy lista macOS 12 e posteriores, em Apple silicon e em Intel[^features]. O instalador do RoamKey exige Apple silicon e macOS 15 ou posterior; em um Mac Intel, o RoamKey é compilado a partir do código-fonte.
- **Você copia imagens entre computadores.** Todos os níveis do Synergy copiam e colam texto e imagens[^features]. O RoamKey sincroniza texto simples e arquivos, não imagens.
- **Você quer experimentar primeiro e pagar uma vez.** As licenças pessoais são um pagamento único, com um teste grátis de 30 dias que não exige cartão e reembolso em até 30 dias[^purchase].
- **Você valoriza uma longa história.** O Synergy foi lançado pela primeira vez em 2001, e a empresa o assumiu em 2008[^about].

## Quando o RoamKey é a melhor escolha

- **Você não quer pagar nem escolher um nível.** O RoamKey é grátis, e todos os recursos estão no único download: criptografia, sincronização da área de transferência, cópia de arquivos e qualquer número de computadores. No Synergy, o nível decide o número de computadores e, no Synergy 1 e no Synergy 3, se o TLS está incluído[^features].
- **Você copia arquivos entre um Mac e um PC com Windows.** O RoamKey copia arquivos e pastas entre macOS e Windows com copiar e colar; no Windows isso é novo e precisa de mais testes. O Synergy 1 e o Synergy 3 não listam transferência de arquivos[^features]. Veja [Copiar arquivos](/docs/copying-files/).
- **Você não quer conta nem ativação.** O RoamKey não tem nada em que fazer login e nada para ativar. Uma licença pessoal do Synergy 1 ou do Synergy 3 é ativada quando o programa inicia pela primeira vez[^purchase]; o Synergy 4 Dragon não tem ativação durante o acesso antecipado[^features].
- **Sua empresa paga pelo software.** O RoamKey tem uma licença para todos e nenhuma edição comercial separada. Para o Synergy, a página de compra diz que uma licença Business é necessária quando uma empresa paga pelo Synergy, reembolsa o valor, o implanta ou o gerencia, e que uma licença pessoal é a correta quando você paga com o seu próprio dinheiro, mesmo que use o Synergy para trabalhar[^purchase].

O RoamKey também tem limites que importam aqui. A versão 0.19.0 é a primeira versão pública dele, imagens e texto formatado não são sincronizados e, no Linux, ainda não há pacote nem cópia de arquivos. A lista completa está em [Suporte por sistema](/docs/os-support/).

## Como migrar

1. Instale o RoamKey em todos os computadores que compartilham o teclado e o mouse. Os instaladores estão na [página de download](/download/); [Instalação](/docs/installation/) tem os detalhes.
2. Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Arraste cada computador que você reconhecer para a disposição. [Primeiros passos](/docs/getting-started/) mostra cada passo.
3. Arraste os blocos até que correspondam à sua mesa.

![RoamKey: Clicar em “Usar como computador principal” e depois arrastar os cartões de dois computadores para a disposição, onde eles viram blocos conectados](/media/setup.en.webp)

O RoamKey não precisa de chave de licença nem de conta, então não há mais nada a configurar. Para comparar com outros programas, veja a [visão geral dos programas de KVM por software](/compare/software-kvm-overview/).

[^features]: Site do Synergy, recursos por produto e nível, <https://symless.com/synergy/features>.
[^purchase]: Site do Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^sdownload]: Site do Synergy, página de download, <https://symless.com/synergy/download>.
[^sdeskflow]: Site do Synergy, página sobre o Synergy e o Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Site do Synergy, página sobre a empresa, <https://symless.com/synergy/about>.
[^shome]: Site do Synergy, página inicial, <https://symless.com/synergy>.
[^forks]: Wiki do Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
