---
title: "O RoamKey em 18 idiomas: a interface e o site"
description: Quais são os 18 idiomas do RoamKey e do site, como o idioma é escolhido, como as traduções foram feitas e como relatar um erro em uma delas.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste post ao lado do logotipo do RoamKey
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

A interface do RoamKey vem em 18 idiomas, e este site também. Este post os lista, explica como o idioma é escolhido no app e no site e diz com clareza como as traduções foram feitas: por IA, sem revisão de falantes nativos. Se você encontrar um erro, conte para nós; a última seção explica como.

## Os idiomas

English, 简体中文 (chinês simplificado), 繁體中文 (chinês tradicional), Español (espanhol), العربية (árabe), Bahasa Indonesia (indonésio), Português (Brasil) (português do Brasil), Français (francês), 日本語 (japonês), Русский (russo), Deutsch (alemão), Italiano (italiano), Nederlands (holandês), Polski (polonês), Türkçe (turco), Tiếng Việt (vietnamita), 한국어 (coreano) e हिन्दी (híndi).

![A janela do computador principal alternando entre idiomas e depois para o modo escuro](/media/languages.webp)

## Como o app escolhe

Por padrão, o app segue o sistema. A opção se chama **Igual ao sistema**. O RoamKey percorre a lista de idiomas preferidos do sistema e usa o primeiro que suporta. Se não suportar nenhum deles, usa o inglês.

Cada idioma tem uma única tradução, então as variantes regionais a compartilham:

- O português de Portugal mostra o português do Brasil. O espanhol de qualquer região mostra a única tradução em espanhol.
- O chinês com escrita tradicional, ou de Taiwan, Hong Kong ou Macau, mostra o chinês tradicional. Qualquer outro chinês mostra o chinês simplificado.
- Se o sistema lista o sueco em primeiro lugar e o alemão em segundo, a interface fica em alemão.

Para escolher você mesmo, abra as **Configurações**, vá a Geral e altere **Idioma**. A interface muda na hora, sem reiniciar, e a escolha é lembrada. As notificações do RoamKey usam o mesmo idioma. A saída da linha de comando e o log continuam em inglês.

![O grupo “Geral” da janela “Configurações”: idioma, nome do host e porta, impressão digital do certificado e “Abrir ao fazer login”](/media/window-general.en.webp)

O árabe é exibido da direita para a esquerda. A área de disposição não é espelhada: um computador à direita da sua mesa continua desenhado à direita.

## Como o site escolhe

As páginas deste site existem nos 18 idiomas, cada uma no próprio endereço. O site não envia você para outro idioma por conta própria. Se você abre uma página em inglês e o seu navegador prefere um dos outros idiomas, um pequeno aviso diz que a página está disponível no seu idioma e leva até ela. Você pode fechar o aviso, e o seu navegador se lembra disso. O menu de idiomas no alto de cada página muda o idioma a qualquer momento.

Os artigos traduzidos devem usar as mesmas palavras da interface. Um botão que se chama **Discover** no app em inglês deve ter, em um artigo em alemão, o nome que tem no app em alemão.

## Como as traduções foram feitas

As traduções da interface e do site foram produzidas por IA. Elas não foram revisadas por falantes nativos. Para o app, verificações automáticas garantem que nenhum texto está faltando, que os termos são usados de modo consistente e que nenhum texto está cortado. Elas não conseguem dizer se uma frase soa natural.

Assim, uma frase pode soar rígida ou usar uma palavra que um falante nativo não escolheria. Onde uma página traduzida deste site diferir da página em inglês, vale a página em inglês.

## O que continua sem tradução

- Alguns textos do app vêm do toolkit de interface, não do RoamKey, e não seguem o idioma escolhido no RoamKey: o menu dos campos de texto com Recortar, Copiar e Colar, por exemplo, e os nomes de botões que os leitores de tela leem em voz alta.
- Os pedidos de permissão do macOS seguem o idioma do sistema.
- Um idioma só é oferecido se o computador tiver fontes que consigam exibi-lo. Isso é verificado para chinês, japonês, coreano, russo, árabe e híndi.
- No Linux, a entrada de desktop existe apenas em inglês, alemão e chinês simplificado.

## Relatar um erro

Correções são bem-vindas.

- Neste site, cada página traduzida tem um link no rodapé: “Encontrou um erro na tradução? Avise-nos”. Os artigos têm um link semelhante abaixo do texto.
- Para o app, [abra uma issue no GitHub](https://github.com/xanto-ai/roamkey/issues).

Os dois levam ao rastreador de issues no GitHub. Diga qual idioma você tem em mente, onde o texto aparece e o que ele deveria dizer.

A configuração de idioma e o restante da janela Configurações estão descritos em [Configurações e idioma](/docs/settings-and-language/).
