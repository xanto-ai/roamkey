---
title: RoamKey e ShareMouse comparados
description: O ShareMouse é um software comercial para Windows e macOS com uma edição grátis para uso pessoal. Como as edições dele se comparam ao RoamKey, com fontes.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste comparativo ao lado do logotipo do RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

O ShareMouse é um software comercial para Windows e macOS que vem nas edições Free, Standard e Professional[^shop][^dl]. O RoamKey é um software grátis e de código aberto para macOS, Windows e Linux, com uma única edição. O ShareMouse é para quem usa Windows e macOS e quer uma área de transferência mais rica, recursos de monitor e uma configuração sem computador principal, e aceita uma edição paga por isso. O RoamKey é para quem quer um programa grátis com criptografia sempre ativada, também no trabalho e no Linux.

![RoamKey: Três computadores com três teclados e três mouses; dois dos conjuntos saem da mesa, e um basta para os três computadores](/media/one-desk.webp)

## Lado a lado

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Preço e licença | Grátis. GPL-3.0-or-later. Sem nível pago e sem limite de computadores. | Software comercial em três edições: Free, Standard e Professional. As edições pagas são um pagamento único por uma licença válida para sempre que inclui 12 meses de manutenção; não há política de reembolso[^shop]. Preços do Standard e do Professional: Não verificado. A edição Free é para uso pessoal[^home]. Número de computadores: Free 2, Standard 2, Professional até 9[^shop]. O download pode experimentar todos os recursos por 30 minutos e por mais 30 depois de uma reinicialização[^dl]. |
| Sistemas operacionais | Instaladores para macOS 15 ou posterior em Apple silicon e para Windows 10 ou posterior de 64 bits. O Linux é compilado a partir do código-fonte, para desktops Wayland; sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Não é compatível com Linux, sem planos para isso no momento; sem iPhone, iPad nem Android[^faq]. |
| Conta ou hardware especial | Sem conta e sem chave de licença. O computador principal é o que tem o teclado e o mouse ligados. | Se é preciso uma conta: Não verificado; as páginas que lemos não mencionam nenhuma. As edições pagas precisam de uma breve conexão com a internet quando a licença é ativada. O ShareMouse é para a rede local e não pode ser usado pela internet[^faq]. |
| Área de transferência e arquivos | Texto simples, até 100 MiB por cópia. Arquivos e pastas no macOS e no Windows (novo no Windows, precisa de mais testes; ainda não no Linux). Imagens e texto formatado não são sincronizados. | Nas edições pagas, a área de transferência leva "formatted text, bitmaps, files and folders containing multiple files"[^features]. Arquivos e pastas podem ser arrastados e soltos[^drag], também entre Mac e Windows[^shop]. A área de transferência é transferida quando você pressiona uma tecla de atalho de colar dedicada no computador de destino, não no momento da cópia[^clip]. A edição Free não tem compartilhamento da área de transferência nem arrastar e soltar arquivos[^shop]. |
| Criptografia | Sempre ativada: DTLS para a entrada do teclado e do mouse, TLS para arquivos. | A criptografia vem com a proteção por senha opcional[^features]. Definir uma senha ativa a criptografia AES 128 (modo CBC) dos dados de rede: entrada do teclado, coordenadas do mouse, transferência da área de transferência e transmissão de arquivos[^net]. A proteção por senha existe apenas nas edições Standard e Professional[^shop]. |
| Configuração | Abra o RoamKey em todos os computadores e clique em **Usar como computador principal** no que tem o teclado e o mouse. Os outros são encontrados sozinhos; arraste cada um para a disposição, para o lugar que ele ocupa na sua mesa. | Por padrão, o ShareMouse adiciona automaticamente à configuração toda outra instalação do ShareMouse na rede local[^net]. Ele se descreve como "Zero configuration" e calcula sozinho as posições dos monitores. Não há computador principal fixo: qualquer computador pode controlar os outros[^features]. Organizar os monitores à mão: Não verificado. |
| Manutenção | Versão 0.19.2, lançada em 2026-12-25. A primeira versão pública foi a 0.19.0, em 2026-12-22. O RoamKey não se atualiza sozinho. | A página de download mostra a versão 7.0.33 para Windows e para Mac, ambas lançadas em 12/15/2026[^dl]. |

## Quando o ShareMouse é a melhor escolha

- **Você quer texto formatado, imagens e pastas na área de transferência.** As edições pagas do ShareMouse levam texto formatado, bitmaps, arquivos e pastas[^features]. O RoamKey sincroniza texto simples e arquivos, não imagens nem texto formatado.
- **Você quer controlar a partir de qualquer teclado.** O ShareMouse não tem computador principal fixo, então qualquer computador pode controlar os outros[^features]. No RoamKey, apenas o teclado e o mouse do computador principal passam para outros computadores; outro computador assume com **Tornar este computador o principal**.
- **Você quer que ele se configure sozinho.** O ShareMouse adiciona sozinho outras instalações na rede local[^net] e calcula as posições dos monitores[^features].
- **Você precisa dos recursos de monitor dele.** A tabela de edições lista, na edição Professional, compartilhar um monitor entre vários computadores, bloquear os computadores e iniciar as proteções de tela deles juntos, e enviar CTRL-ALT-DEL a um computador Windows remoto[^shop].
- **Seu Mac usa o macOS 14.** O ShareMouse lista macOS 14-15 e 26-27[^dl]. O instalador do RoamKey exige macOS 15 ou posterior em Apple silicon.
- **Você quer uma edição portátil.** A página de download do ShareMouse oferece uma Portable Edition para Windows e para Mac[^dl].

## Quando o RoamKey é a melhor escolha

- **Você usa no trabalho.** O RoamKey tem uma licença para todos. A edição Free do ShareMouse é para usuários pessoais[^home]; uma edição paga é necessária com mais de duas telas no total, em uma empresa ou organização, quando um recurso pago é usado ou quando você obtém renda com o trabalho[^freeware].
- **Você quer criptografia em todos os casos.** O RoamKey sempre criptografa a entrada do teclado e do mouse com DTLS e os arquivos com TLS. No ShareMouse, a criptografia começa quando uma senha é definida[^net], e a proteção por senha pertence às edições pagas[^shop].
- **Há um computador Linux na mesa.** O RoamKey é compilado a partir do código-fonte no Linux e suporta desktops Wayland. O ShareMouse não é compatível com Linux[^faq].
- **Você tem muitos computadores.** O RoamKey não tem limite de computadores. O ShareMouse Professional permite até 9, e as outras duas edições 2[^shop].
- **Você quer ler o código-fonte.** O RoamKey é software livre sob a licença GPL-3.0-or-later, e o código dele é público.

O RoamKey tem limites próprios: imagens e texto formatado não são sincronizados, e copiar arquivos de e para o Windows é novo.

## Como migrar

O RoamKey tem um computador principal, então decida primeiro qual computador tem o teclado e o mouse.

1. Instale o RoamKey em todos os computadores pela [página de download](/download/).
2. Clique em **Usar como computador principal** no computador com o teclado e o mouse.
3. Arraste o cartão de cada computador que você reconhecer para a disposição. Antes disso, um computador novo não recebe nada.
4. Arraste os blocos até que correspondam à sua mesa.

Para trabalhar depois a partir de outro teclado, clique em **Tornar este computador o principal** nele; a disposição permanece a mesma. Veja [Tornar outro computador o principal](/docs/changing-the-host/) e [Sincronização da área de transferência](/docs/clipboard-sync/). Os outros programas estão na [visão geral](/compare/software-kvm-overview/).

![RoamKey: A janela de um computador controlado: conectado ao computador principal, com os botões “Desconectar” e “Tornar este computador o principal”](/media/window-member.en.webp)

[^home]: Site do ShareMouse, página inicial, <https://www.sharemouse.com/>.
[^shop]: Site do ShareMouse, página da loja com a tabela de edições, <https://www.sharemouse.com/shop/>.
[^freeware]: Site do ShareMouse, termos da edição Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Site do ShareMouse, página de download, <https://www.sharemouse.com/download/>.
[^faq]: Site do ShareMouse, perguntas frequentes, <https://www.sharemouse.com/faq/>.
[^features]: Site do ShareMouse, recursos, <https://www.sharemouse.com/features/>.
[^clip]: Site do ShareMouse, compartilhamento da área de transferência, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Documentação do ShareMouse, arrastar e soltar, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Documentação do ShareMouse, configurações de rede, <https://www.sharemouse.com/doc/settings/network/>.
