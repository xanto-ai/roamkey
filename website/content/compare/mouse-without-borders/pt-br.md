---
title: "Mouse Without Borders e um Mac: como o RoamKey se compara"
description: O Mouse Without Borders faz parte do PowerToys, cujos requisitos listam apenas o Windows. Como ele se compara ao RoamKey no macOS, no Windows e no Linux, com fontes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

O Mouse Without Borders é uma ferramenta dentro do Microsoft PowerToys, um conjunto de utilitários grátis e de código aberto da Microsoft[^pt]. Ele controla até quatro computadores com um só teclado e mouse[^mwb], e os requisitos de sistema do PowerToys listam apenas o Windows[^ptinstall]. O RoamKey roda no macOS, no Windows e no Linux. Se todos os computadores da mesa usam Windows e são quatro ou menos, o Mouse Without Borders é uma boa opção[^mwb]. O RoamKey é para mesas que também têm um Mac ou um computador Linux, ou mais de quatro computadores.

![RoamKey: O cursor vai de um Mac para um computador Windows, o texto é digitado lá com o mesmo teclado, e o cursor volta](/media/mac-windows.webp)

## Lado a lado

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. | Grátis e de código aberto, como parte do Microsoft PowerToys[^pt]. O PowerToys está sob a MIT License[^ptlicense]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte, para desktops Wayland; sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | Windows 11, ou Windows 10 versão 2004 (20H1, build 19041) ou mais novo, em um processador x64 ou ARM64. Os requisitos listam apenas o Windows; a página não menciona macOS nem Linux[^ptinstall]. |
| Conta ou hardware especial | Sem conta. O computador principal é o que tem o teclado e o mouse ligados. Sem limite de computadores. | Se é preciso uma conta: Não verificado; a página não menciona nenhuma. Dois computadores são ligados com uma chave de segurança: ela é gerada em um computador e digitada no outro, junto com o nome do primeiro computador. Até quatro computadores[^mwb]. |
| Área de transferência e arquivos | Texto simples, até 100 MiB por cópia. Arquivos e pastas de qualquer tamanho no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | A área de transferência é compartilhada e os arquivos são transferidos entre as máquinas. Os arquivos são copiados pela área de transferência, com um limite de 100 MB. Copiar e colar funciona com um único arquivo, e arrastar e soltar também, o que não funciona com arquivos de rede. Pastas e vários arquivos precisam ser colocados antes em um arquivo zip[^mwb]. Imagens pela área de transferência: Não verificado. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | Não verificado. A documentação descreve uma chave de segurança e não diz se a conexão é criptografada[^mwb]. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; arraste cada um para a disposição, para o lugar que ele ocupa na sua mesa. | Nas configurações do PowerToys. Você digita à mão o nome do outro computador e a chave de segurança e depois arrasta os ícones dos dispositivos para a ordem desejada; a disposição é uma fileira ou uma grade de 2 por 2. Ele pode ser instalado como serviço para controlar também a tela de bloqueio e programas executados com direitos elevados; a Microsoft avisa que isso traz um risco de segurança adicional[^mwb]. Descoberta automática: Não verificado. |
| Manutenção | Versão 0.19.2, lançada em 2026-12-25. A primeira versão pública foi a 0.19.0, em 2026-12-22. O RoamKey não se atualiza sozinho. | A última versão do PowerToys é "Release v0.103.3551", publicada em 2026-12-22[^ptlatest]. O repositório não está arquivado, e o último push dele é de 2026-12-24[^ptrepo]. A página da documentação foi atualizada pela última vez em 2026-06-13[^mwb]. |

## Quando o Mouse Without Borders é a melhor escolha

- **Todos os computadores usam Windows.** O Mouse Without Borders vem da Microsoft, não custa nada e faz parte do PowerToys[^pt].
- **Você quer digitar em todos os computadores ao mesmo tempo.** Um atalho envia a mesma entrada a todos os computadores, e outro atalho bloqueia todos eles[^mwb].
- **Você precisa da tela de bloqueio ou de programas elevados.** Instalado como serviço, o Mouse Without Borders controla a tela de bloqueio e programas executados com direitos elevados[^mwb].
- **Você tem um PC com Windows com processador ARM64.** O PowerToys lista x64 e ARM64[^ptinstall]. O instalador do RoamKey para Windows é uma compilação x64.
- **Você fica em até quatro computadores e um arquivo por vez.** Dentro desses limites, a área de transferência e arquivos únicos de até 100 MB estão cobertos[^mwb].

## Quando o RoamKey é a melhor escolha

- **Há um Mac ou um computador Linux na mesa.** O RoamKey tem instaladores para macOS e Windows e é compilado a partir do código-fonte no Linux. Um teclado e um mouse funcionam então nos três sistemas. O tutorial [Como compartilhar um teclado e um mouse entre um Mac e um PC com Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) mostra a configuração.
- **Você tem mais de quatro computadores.** O RoamKey não tem limite de computadores. Você os coloca em uma área de disposição, em qualquer lado, e o cursor pode atravessar vários em sequência.
- **Você copia pastas ou muitos arquivos.** Entre macOS e Windows, o RoamKey copia um arquivo ou muitos, e pastas inteiras, de qualquer tamanho; eles são enviados quando você cola. No Windows isso é novo e precisa de mais testes. Veja [Copiar arquivos](/docs/copying-files/).
- **Você quer saber que a conexão é criptografada.** O RoamKey sempre criptografa a entrada do teclado e do mouse com DTLS e os arquivos com TLS, e cada computador tem o seu próprio certificado.
- **Você não quer digitar nomes e chaves.** O computador principal encontra sozinho os outros computadores na rede local, e um computador novo não recebe nada até que você o arraste para a disposição.

O RoamKey tem limites próprios: imagens e texto formatado não são sincronizados, e copiar arquivos de e para o Windows é novo.

## Como migrar

Se todos os computadores usam Windows e a configuração atual faz o que você precisa, não há por que mudar. Quando um Mac entra na mesa, o RoamKey vai em todos os computadores, inclusive nos PCs com Windows.

1. Baixe os instaladores na [página de download](/download/). O instalador do Windows não precisa de direitos de administrador. Na primeira inicialização, se o Firewall do Windows ainda não tem uma regra para o RoamKey, o RoamKey pede uma vez a confirmação de administrador e adiciona uma.
2. Clique em **Usar como computador principal** no computador com o teclado e o mouse e depois arraste cada um dos outros para a disposição. Em um Mac, o macOS primeiro pede que você permita Acessibilidade e Monitoração de Entrada.

![RoamKey: A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

[Primeiros passos](/docs/getting-started/) tem todos os passos, e a [visão geral](/compare/software-kvm-overview/) lista os outros programas.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, instalação do PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositório do PowerToys, arquivo de licença, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Interface do GitHub, última versão do PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Interface do GitHub, repositório do PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
