---
title: "KVMs por software gratuitos entre um Mac e um PC com Windows"
description: "Quais programas gratuitos compartilham um teclado e um mouse entre um Mac e um PC com Windows, o que cada um copia e criptografa e quais nomes não servem, com fontes."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] e Lan Mouse[^lmreadme] são gratuitos, de código aberto e funcionam tanto no macOS quanto no Windows. O ShareMouse também tem uma edição gratuita para essa dupla, para uso pessoal e sem área de transferência compartilhada[^smshop]. O RoamKey copia texto simples e arquivos entre os dois computadores; o instalador para Mac exige Apple silicon e macOS 15 ou posterior. O Deskflow também compartilha a área de transferência e ainda é compatível com Macs Intel[^dreadme]. O Lan Mouse ainda não compartilha a área de transferência[^lmreadme].

![RoamKey: O cursor vai de um Mac para um computador Windows, o texto é digitado lá com o mesmo teclado, e o cursor volta](/media/mac-windows.webp)

## Os programas gratuitos para essa dupla

A tabela olha só o que importa com um Mac e um PC com Windows na mesma mesa. "Não verificado" significa que as páginas que lemos em 2026-12-24 não responderam à pergunta.

| Programa | O que gratuito significa | No Mac | No PC | Copiar e colar | Criptografia |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Tudo, sob GPL-3.0-or-later, em casa e no trabalho | macOS 15 ou posterior em Apple silicon; instalador assinado e notarizado | Windows 10 ou posterior de 64 bits; instalador assinado | Texto simples de até 100 MiB por cópia, e arquivos; sem imagens | Sempre ativada[^rk] |
| [Deskflow](/compare/deskflow/) | Tudo, sob GPL-2.0 com uma exceção para o OpenSSL[^dreadme] | macOS 13 ou superior em Apple silicon, macOS 12 ou superior em Intel; o app não é notarizado[^dreadme] | Windows 10 v1809 ou superior, mais o Visual C++ Redistributable[^dreadme] | Compartilhamento da área de transferência[^dreadme]; arquivos: Não verificado | TLS, ativado por padrão[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Tudo, sob GNU GPL versão 3[^lmlicense] | Pacotes para Intel e ARM; o app não é notarizado[^lmreadme]; versão mínima do macOS: Não verificado | Instalador, ou `winget install lan-mouse`[^lmreadme]; versão mínima do Windows: Não verificado | Ainda não[^lmreadme] | Todo o tráfego, com DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), edição Free | Uso pessoal, 2 computadores com uma tela cada[^smshop] | macOS 14-15 e 26-27[^smdl] | Windows 10 e 11[^smdl] | Não na edição Free[^smshop] | Não na edição Free: a criptografia é ativada ao definir uma senha[^smnet], e só as edições pagas têm proteção por senha[^smshop] |

Input Leap e Barrier são gratuitos[^illicense][^blicense] e também citam os dois sistemas[^ilreadme][^breadme], mas nenhum dos dois continua em desenvolvimento: o repositório do Input Leap foi arquivado em 26 de julho de 2026[^ilreadme], e as últimas notas de versão do Barrier dizem que ele não é mais mantido[^b240]. Não começaríamos uma instalação nova com eles. [A página deles](/compare/input-leap-and-barrier/) explica o que fazer se você já usa um deles.

## Nomes que aparecem, mas não servem

Você pode encontrar estes quatro nomes na mesma busca. Cada um faz o seu trabalho, mas nenhum é um programa gratuito que liga um Mac e um PC com Windows com o mouse que você tiver.

- **Mouse Without Borders** é gratuito[^ptlicense], mas seus requisitos de sistema listam apenas o Windows[^ptinstall]. Para dois PCs com Windows, é [um bom candidato](/compare/mouse-without-borders/).
- **Universal Control** conecta Macs e iPads[^uc]. Um PC com Windows não pode participar.
- **Synergy** funciona nos dois sistemas e pode ser testado de graça por 30 dias; depois disso é um produto pago. O Synergy 3 Lite, por exemplo, custa $49, em pagamento único[^spurchase].
- **Logitech Flow** funciona entre Windows e macOS, mas exige um mouse compatível com o Flow[^flow]. Se você já tem um, comece por ele.

## Qual escolher para os seus dois computadores

- **Um Mac com Apple silicon, e você copia arquivos entre os dois:** RoamKey. Ele copia arquivos e pastas nos dois sentidos com o copiar e colar de sempre. Isso é novo no Windows e precisa de mais testes.
- **Um Mac Intel, ou macOS anterior ao 15:** Deskflow, a partir do macOS 12 em Intel e do macOS 13 em Apple silicon[^dreadme]. O RoamKey não tem instalador para esses Macs. O Lan Mouse também tem um pacote para Macs Intel[^lmreadme].
- **Você costuma copiar trechos longos de texto:** Deskflow. O limite da área de transferência dele é um ajuste contado em megabytes[^dconfig]. O RoamKey aceita texto simples de até 100 MiB por cópia, mas copiar textos longos é novo nele e ainda não foi testado no Windows.
- **Só importam o ponteiro e as teclas:** o Lan Mouse faz isso sem área de transferência[^lmreadme], e a edição Free do ShareMouse também, para uso pessoal[^smshop].
- **Um computador de trabalho:** RoamKey, Deskflow ou Lan Mouse. O ShareMouse gratuito não é pensado para uso em empresa nem para trabalho que lhe dê lucro[^smfreeware].

## O que esperar do RoamKey aqui

O RoamKey é um programa nosso. É uma versão modificada do Mousehop, que por sua vez é um fork do lan-mouse[^rk]. Estes são os limites dele para essa dupla. Imagens e texto formatado não são sincronizados. Ele não se atualiza sozinho: você baixa cada versão nova. A versão 0.19.0, de 2026-12-22, é a primeira versão pública, então o histórico dele é bem mais curto que o do Deskflow, que remonta a 2001[^dreadme].

Em troca, há pouco para configurar. Você abre nos dois computadores, escolhe como host o que tem o teclado e o mouse e arrasta o outro para a disposição. Normalmente não há endereços para digitar, nem conta, nem nível pago.

![RoamKey: Clicar em “Usar como computador principal” e depois arrastar os cartões de dois computadores para a disposição, onde eles viram blocos conectados](/media/setup.en.webp)

[Compartilhar teclado e mouse entre um Mac e um PC com Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) percorre os passos, incluindo as permissões que o macOS pede. Os instaladores estão na [página de download](/download/).

[^rk]: README do RoamKey para a versão 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; a criptografia é descrita no guia, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>.
[^dreadme]: Repositório do Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositório do Deskflow, documentação de configuração, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repositório do Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositório do Lan Mouse, arquivo de licença, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Site do ShareMouse, página da loja com a tabela de edições, <https://www.sharemouse.com/shop/>.
[^smdl]: Site do ShareMouse, página de download, <https://www.sharemouse.com/download/>.
[^smnet]: Documentação do ShareMouse, configurações de rede, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Site do ShareMouse, termos da edição gratuita, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repositório do Input Leap, README e aviso de arquivamento, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositório do Input Leap, arquivo de licença, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repositório do Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositório do Barrier, arquivo de licença, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas da versão v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, instalação do PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositório do PowerToys, arquivo de licença, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Suporte da Apple, artigo 102459 sobre o Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Site do Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, página de produto do Flow, <https://www.logitech.com/en-us/software/flow.html>.
