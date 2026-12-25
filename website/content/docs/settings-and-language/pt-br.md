---
title: As configurações do RoamKey e como mudar o idioma
description: Onde fica cada opção na janela Configurações, como trocar a interface entre os 18 idiomas e o que as traduções não cobrem.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre configurações e idioma, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.0
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Abra as **Configurações** com o botão Configurações na barra de título da janela do RoamKey. As opções estão organizadas em nove grupos, do estado até Geral e Sobre. Para mudar o idioma, escolha um em **Configurações › Geral › Idioma**: a interface muda na hora, sem reiniciar, e a escolha é lembrada.

## Os grupos nas Configurações

![O grupo “Geral” da janela “Configurações”: idioma, nome do host e porta, impressão digital do certificado e “Abrir ao fazer login”](/media/window-general.en.webp)

A longa página de configurações das versões anteriores agora é a janela **Configurações**. Tudo continua lá, nestes grupos:

| Grupo | Conteúdo |
| --- | --- |
| Estado da leitura e execução de entrada | Se a captura e a emulação de entrada estão ativadas, com **Reativar** |
| Geral | **Idioma**, nome do host e porta, impressão digital do certificado, **Abrir ao fazer login** |
| Liberação automática ao controlar outro computador | Limite de liberação |
| Conexões de saída | **Adicionar** (pelo endereço IP) e uma linha por conexão com as próprias opções: compartilhamento da área de transferência e de arquivos, Command como Control, tecla modificadora exigida para cruzar, endereço de conexão |
| Conexões de entrada | **Autorizar**, a lista de computadores autorizados, **Perguntar antes de se conectar a um computador principal** |
| Descoberta de rede | Descoberta mDNS |
| Privacidade da área de transferência | Apps excluídos |
| Atalho de liberação | A combinação de teclas que libera o mouse |
| Sobre | Versão, compilação, código-fonte |

Escolher **Detalhes…** em um bloco da área de disposição abre as **Configurações** com a linha desse computador expandida.

Estas páginas explicam as opções: [Adicionar um computador](/docs/adding-a-computer/) para **Adicionar** e **Autorizar**, [Quem pode controlar um computador](/docs/who-may-control/) para **Perguntar antes de se conectar a um computador principal**, [Como funciona a sincronização da área de transferência](/docs/clipboard-sync/) para o compartilhamento e os apps excluídos, e [O arquivo de configuração](/docs/configuration/) para as opções de uma conexão.

## Mudar o idioma

![A janela do computador principal alternando entre idiomas e depois para o modo escuro](/media/languages.webp)

A interface está disponível em 18 idiomas. Cada um aparece no seletor de idioma com o próprio nome:

English, 简体中文 (chinês simplificado), 繁體中文 (chinês tradicional), Español (espanhol), العربية (árabe), Bahasa Indonesia (indonésio), Português (Brasil) (português do Brasil), Français (francês), 日本語 (japonês), Русский (russo), Deutsch (alemão), Italiano (italiano), Nederlands (holandês), Polski (polonês), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) e हिन्दी (híndi).

A primeira entrada do seletor, **Igual ao sistema**, é a padrão.

A escolha é gravada como `ui_language` no `config.toml`, e as notificações enviadas pelo RoamKey usam o mesmo idioma. A saída da linha de comando e o log continuam em inglês.

O árabe é exibido da direita para a esquerda. A área de disposição não é espelhada: um computador à direita continua desenhado à direita, para que as direções reais permaneçam corretas.

## Como Igual ao sistema escolhe

O RoamKey percorre a lista de idiomas preferidos do sistema e usa o primeiro que tem. Se não tiver nenhum deles, usa o inglês. As variantes regionais são associadas ao idioma a que pertencem, e cada idioma tem uma única tradução:

- O português de Portugal mostra o português do Brasil. O espanhol de qualquer região mostra a única tradução em espanhol.
- O chinês com escrita tradicional, ou de Taiwan, Hong Kong ou Macau, mostra o chinês tradicional. Qualquer outro chinês mostra o chinês simplificado.
- Com os idiomas do sistema sueco e depois alemão, a interface fica em alemão.

## Limitações conhecidas

- Alguns textos vêm do GTK e da libadwaita e não seguem o idioma escolhido no RoamKey: o menu de contexto dos campos de texto (Recortar, Copiar, Colar, Selecionar tudo, Inserir emoji), a dica “Pesquisar” na lista de apps, a dica do botão de fechar dos avisos e os nomes de botões lidos pelos leitores de tela.
- Um idioma só é oferecido se o computador tiver fontes que consigam exibi-lo. Isso é verificado para chinês, japonês, coreano, russo, árabe e híndi. Se o idioma do sistema não tiver essas fontes, o RoamKey usa o inglês.
- O texto dos pedidos de permissão do macOS segue o idioma do sistema, não o escolhido no RoamKey.
- A entrada de desktop do Linux e as informações da central de programas mantêm os idiomas que já têm (inglês, alemão e chinês simplificado).
- As traduções foram produzidas por IA e não foram revisadas por falantes nativos. As verificações automáticas cobrem traduções ausentes, termos consistentes e texto cortado, não se uma frase soa natural. Correções são bem-vindas.
