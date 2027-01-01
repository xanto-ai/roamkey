---
title: "Programas de KVM por software comparados: o RoamKey e outros nove"
description: Uma tabela para o RoamKey, o Synergy, o Deskflow, o Input Leap, o Barrier, o Lan Mouse, o Mouse Without Borders, o Logitech Flow, o Universal Control e o ShareMouse.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título desta visão geral ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Esta página cobre dez maneiras de fazer um teclado e um mouse funcionarem em vários computadores. Elas diferem nos sistemas em que rodam, no que custam e em como são configuradas. A tabela os coloca lado a lado, e a seção seguinte diz qual combina com qual mesa. Toda afirmação sobre um programa que não seja o RoamKey tem uma fonte nas notas de rodapé, lida em 2026-12-24. Onde a página de um fornecedor não respondeu a uma pergunta, a tabela diz "Não verificado".

![RoamKey: Três computadores com três teclados e três mouses; dois dos conjuntos saem da mesa, e um basta para os três computadores](/media/one-desk.webp)

## Todos os programas em uma tabela

Cada nome leva a uma página com o comparativo completo.

| Programa | Preço e licença | Sistemas operacionais | Conta ou hardware especial | Área de transferência e arquivos | Criptografia | Configuração | Manutenção |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Grátis; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; sob X11 apenas controlado) | Sem conta | Texto até 100 MiB por cópia; arquivos no macOS e no Windows; sem imagens | Sempre ativada | Encontrados automaticamente, depois arrastados para o lugar | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Pago, por produto e nível; Synergy 3 de $49 a $69, pagamento único, em dólares americanos, como exibido em 2026-12-24; em 2026-12-25, alguns visitantes também recebiam a oferta de uma assinatura de $5 por mês[^spurchase] | Windows, macOS, Linux[^sfeatures] | Licença pessoal ativada quando o programa inicia pela primeira vez[^spurchase]; sem ativação no Synergy 4 Dragon durante o acesso antecipado[^sfeatures] | Texto e imagens; transferência de arquivos apenas no Synergy 4 Dragon Plus e Max[^sfeatures] | O TLS depende do nível; não está no Synergy 1 Basic nem no Synergy 3 Lite[^sfeatures] | Descoberta automática no Synergy 3 e no Synergy 4 Dragon; um endereço IP no Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Grátis; GPL-2.0 com uma exceção para o OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Não verificado | Compartilhamento da área de transferência[^dreadme]; arquivos: Não verificado | TLS, ativado por padrão[^dreadme] | Endereço do servidor digitado no cliente[^dconfig]; sem descoberta automática[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Grátis; GNU GPL versão 2 com uma isenção para o OpenSSL[^illicense] | Windows 10 e 11, macOS 10.12 e mais novos, Linux, FreeBSD, OpenBSD[^ilreadme] | Não verificado | Compartilhamento da área de transferência, não no Linux com Wayland[^ilreadme] | Não verificado | Telas arrastadas para uma grade; endereço do servidor no cliente[^ilreadme] | Repositório arquivado em 26 de julho de 2026[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Grátis; GNU GPL versão 2 com uma exceção para o OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 e 11, macOS, Linux, FreeBSD, OpenBSD; sem Wayland[^breadme] | Não verificado | Compartilhamento da área de transferência[^breadme] | O padrão na linha de comando desde a v2.4.0[^b240] | Telas arrastadas para uma grade; endereço do servidor no cliente[^breadme] | Não é mais mantido, dizem as notas da v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Grátis; GNU GPL versão 3[^lmlicense] | Linux (GNOME, KDE Plasma, compositores baseados em wlroots), Windows, macOS; X11 apenas do lado receptor[^lmreadme] | Conta: Não verificado | Área de transferência ainda não suportada[^lmreadme] | Todo o tráfego, com DTLS[^lmreadme] | Nome do host digitado, impressão digital autorizada[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Grátis, parte do Microsoft PowerToys[^pt]; MIT License[^ptlicense] | Windows 11, ou Windows 10 versão 2004 ou mais novo; os requisitos listam apenas o Windows[^ptinstall] | Conta: Não verificado; até 4 computadores[^mwb] | Área de transferência; um arquivo por vez, até 100 MB[^mwb] | Não verificado | Nome do computador e chave de segurança digitados à mão[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Preço: Não verificado; precisa de um mouse Logitech compatível com o Flow[^flow] | Windows 10 e superiores, macOS 14 e superiores[^flow]; sem Linux[^lplus] | Mouse Logitech compatível com o Flow[^flow]; até 3 computadores[^lplus] | Texto, imagens e arquivos com copiar e colar[^flow] | Criptografado, diz um artigo sobre o software Logitech Options anterior[^lold]; para o Logi Options+: Não verificado | Os computadores pareados com o mesmo mouse são encontrados automaticamente, diz o mesmo artigo[^lold] | Versão: Não verificado; artigo de suporte editado em 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Parte do macOS e do iPadOS; a página de suporte não menciona preço[^uc] | macOS Monterey 12.4 ou posterior, iPadOS 15.4 ou posterior; apenas Macs e iPads[^uc] | A mesma Conta Apple em todos os dispositivos; até 3 dispositivos[^uc] | Cópia de conteúdo; arrastar e soltar entre dispositivos[^uc] | Não verificado | Empurrar o cursor além da borda da tela[^uc] | Um recurso do sistema; a página de suporte não lhe dá número de versão próprio[^uc] |
| [ShareMouse](/compare/sharemouse/) | Edição Free para uso pessoal[^smhome]; edições pagas Standard e Professional[^smshop], preços: Não verificado | Windows 10/11, macOS 14-15, 26-27[^smdl]; sem Linux[^smfaq] | Conta: Não verificado; 2 computadores, ou até 9 no Professional[^smshop] | Edições pagas: texto formatado, bitmaps, arquivos e pastas[^smfeatures]; edição Free: nenhum[^smshop] | AES 128 quando uma senha é definida[^smnet]; apenas nas edições pagas[^smshop] | Outras instalações na rede local são adicionadas automaticamente[^smnet] | 7.0.33, lançada em 12/15/2026[^smdl] |

Os preços foram lidos a partir de uma rede nos Estados Unidos e podem diferir em outras regiões. O Synergy vem como três produtos com níveis[^sfeatures] e o ShareMouse como três edições[^smshop], então uma célula não consegue conter todos os casos; as páginas ligadas indicam o produto, o nível ou a edição de cada afirmação.

## Qual para quem

- **Apenas Macs e iPads, em uma Conta Apple, três dispositivos ou menos:** Universal Control. Ele faz parte do macOS e do iPadOS e suporta iPads[^uc].
- **Apenas PCs com Windows, quatro ou menos:** Mouse Without Borders, que faz parte do Microsoft PowerToys[^mwb].
- **Um mouse e um teclado Logitech compatíveis com o Flow, no Windows e no macOS:** Logitech Flow, um recurso do app Logi Options+[^flow].
- **Uma empresa com suporte ao cliente, ou licenças comerciais com suporte prioritário e ajuda para instalar em muitos computadores:** Synergy[^sdeskflow].
- **Grátis e de código aberto em muitos sistemas, incluindo FreeBSD e Macs Intel, ou computadores que já executam um programa relacionado:** Deskflow, que é compatível em rede com o Input Leap, o Barrier e o Synergy 1[^dreadme].
- **Linux com um pacote da sua distribuição e sem necessidade de uma área de transferência compartilhada:** Lan Mouse[^lmreadme].
- **Windows e macOS com texto formatado e imagens na área de transferência, e uma edição paga é aceitável:** ShareMouse[^smfeatures].
- **O Input Leap ou o Barrier já está instalado e faz o que você precisa:** você pode continuar com ele, mas leia antes o aviso de arquivamento do Input Leap[^ilreadme] e a nota de manutenção do Barrier[^b240].
- **Macs, PCs com Windows e desktops Linux com Wayland juntos, grátis, com criptografia sempre ativada e sem endereços para digitar:** RoamKey.

![RoamKey: A janela do computador principal com um Mac no meio e quatro computadores conectados ao redor: dois com Windows, um com Linux e mais um Mac](/media/window-cross.en.webp)

## Onde o RoamKey não é a escolha certa

O RoamKey não serve para toda mesa, e é melhor saber disso antes de instalá-lo.

- Não há versão para celulares nem tablets.
- Imagens e texto formatado não são sincronizados; a área de transferência leva texto simples e arquivos.
- Sob X11, um computador Linux pode ser controlado, mas não pode ser o computador principal.
- Ainda não há pacote para Linux nem instalador para Macs Intel; os dois são compilados a partir do código-fonte.
- Copiar arquivos ainda não é suportado no Linux, e no Windows é novo e precisa de mais testes.
- O RoamKey não se atualiza sozinho.

[Suporte por sistema](/docs/os-support/) tem a lista completa. Se a ideia em si é nova para você, comece por [O que é um KVM por software?](/guides/what-is-a-software-kvm/). Para experimentar o RoamKey, vá à [página de download](/download/).

[^rk]: README do RoamKey para a versão 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; a data de lançamento está na página da versão, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Site do Synergy, página de compra, <https://symless.com/synergy/purchase>.
[^sfeatures]: Site do Synergy, recursos por produto e nível, <https://symless.com/synergy/features>.
[^sdownload]: Site do Synergy, página de download, <https://symless.com/synergy/download>.
[^sdeskflow]: Site do Synergy, página sobre o Synergy e o Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Repositório do Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositório do Deskflow, documentação de configuração, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki do Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Interface do GitHub, última versão do Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Repositório do Input Leap, README e aviso de arquivamento, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositório do Input Leap, arquivo de licença, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Interface do GitHub, última versão do Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Repositório do Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositório do Barrier, arquivo de licença, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, notas da versão v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Interface do GitHub, última versão do Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Repositório do Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositório do Lan Mouse, arquivo de licença, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Interface do GitHub, última versão do Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, instalação do PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositório do PowerToys, arquivo de licença, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interface do GitHub, última versão do PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, página do produto Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Suporte da Logitech, artigo sobre o Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Suporte da Logitech, artigo "Logitech Flow" sobre o software Logitech Options anterior, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Suporte da Logitech, o artigo do Logi Options+ pela interface da central de ajuda, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Suporte da Apple, artigo 102459 sobre o Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Site do ShareMouse, página inicial, <https://www.sharemouse.com/>.
[^smshop]: Site do ShareMouse, página da loja com a tabela de edições, <https://www.sharemouse.com/shop/>.
[^smdl]: Site do ShareMouse, página de download, <https://www.sharemouse.com/download/>.
[^smfaq]: Site do ShareMouse, perguntas frequentes, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Site do ShareMouse, recursos, <https://www.sharemouse.com/features/>.
[^smnet]: Documentação do ShareMouse, configurações de rede, <https://www.sharemouse.com/doc/settings/network/>.
