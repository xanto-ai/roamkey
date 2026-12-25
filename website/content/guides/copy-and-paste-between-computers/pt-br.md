---
title: Como copiar e colar entre dois computadores com o RoamKey
description: O que a sincronização da área de transferência do RoamKey faz, quais são os limites (texto simples de até 100 MiB, arquivos no macOS e no Windows) e como desativá-la em um computador.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t004
product: 0.19.2
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Copie texto em um computador, mova o cursor para outro e cole: o RoamKey leva o texto junto. Ele trata texto simples de até 100 MiB por cópia e, no macOS e no Windows, também arquivos e pastas. O compartilhamento vem ativado nas conexões novas, e cada sentido tem a própria chave para cada computador, então você pode desativá-lo.

## Copiar texto

1. Selecione texto em um computador e copie como de costume.
2. Mova o cursor para o outro computador.
3. Cole como de costume.

![Texto copiado em um Mac é colado em uma janela em um computador Windows](/media/clipboard.en.webp)

Funciona nos dois sentidos e entre sistemas diferentes. Também funciona com um computador que não está ao lado do computador principal. Entre dois computadores controlados, o texto passa pelo computador principal.

O compartilhamento começa quando um computador se conecta. Você não precisa mover o cursor até ele primeiro. Um detalhe: o texto que você copiou antes de adicionar um computador não é enviado depois. Copie de novo.

## Copiar arquivos no macOS e no Windows

1. Copie arquivos ou pastas no Finder ou no Explorador de Arquivos.
2. Mova o cursor para o outro computador.
3. Pressione Command+V no macOS ou Ctrl+V no Windows.

Copiar apenas anuncia a lista de arquivos. Os arquivos em si são enviados, criptografados, quando você cola. Isso significa que o computador de onde você copiou precisa continuar conectado, e ainda ter os arquivos, nesse momento.

![Dois arquivos copiados em um Mac aparecem em uma pasta de outro Mac depois de colados](/media/files.en.webp)

- Em um Mac, cole uma vez em uma janela do Finder ou na mesa e continue com outra coisa. Os arquivos aparecem nessa pasta quando estão completos. Na primeira vez, o macOS pergunta se o RoamKey pode controlar o Finder.
- Em qualquer outro app em um Mac, o RoamKey não cola sozinho se o download levar mais de 15 segundos. Ele avisa quando os arquivos estão prontos, e você pressiona Command+V de novo.
- Em um Mac, uma pequena janela no canto superior direito mostra o que está chegando, com um botão para cancelar. No Windows, um download com mais de 50 MB mostra um aviso quando começa.
- Somente o atalho de colar simples é tratado assim. Colar por um menu se comporta como de costume.

![A pequena janela no canto de um Mac: uma transferência em andamento com a barra de progresso e uma já concluída](/media/window-transfer.en.webp)

Copiar arquivos de e para o Windows é novo e precisa de mais testes. O Linux ainda não oferece suporte à cópia de arquivos. Os detalhes estão em [Copiar arquivos](/docs/copying-files/).

## Os limites

- **Somente texto simples.** A formatação não é mantida. Imagens não são sincronizadas, nem texto formatado.
- **Até 100 MiB por cópia.** O limite conta bytes em UTF-8, não caracteres: uma letra do inglês ocupa um byte e a maioria dos caracteres chineses ocupa três. Um texto mais longo não é enviado, e uma notificação avisa isso. Ele permanece na área de transferência do computador em que você o copiou.
- **Textos longos exigem um pouco mais.** Copiar textos com mais de alguns quilobytes é novo e só foi testado no macOS, ainda não no Windows nem no Linux. Os dois computadores precisam de uma versão com suporte a textos longos, e a porta TCP do RoamKey precisa estar aberta. No Linux há alguns limites próprios. Veja [Textos longos](/docs/clipboard-sync/#long-text).
- **O outro computador precisa estar conectado.** Uma cópia feita em um computador controlado enquanto o computador principal não está conectado não é guardada para depois.
- **Cópias muito rápidas.** O RoamKey olha a área de transferência em intervalos curtos. Duas cópias feitas quase no mesmo instante podem chegar como uma só.

## Desativar em um computador

Cada conexão tem quatro chaves. Texto e arquivos são separados, e os dois sentidos também.

| Chave nas Configurações | O que ela permite |
| --- | --- |
| **Compartilhar a área de transferência com o outro computador** | O texto que você copia neste computador vai para aquele computador |
| **Aceitar a área de transferência do outro computador** | O texto copiado naquele computador é colocado na área de transferência deste computador |
| **Enviar arquivos** | Os arquivos que você copia ou arrasta neste computador podem ir para aquele computador |
| **Receber arquivos** | Os arquivos copiados ou arrastados naquele computador podem chegar a este computador |

Para alterá-las no computador principal:

1. Na janela do computador principal, abra o menu do bloco do computador e escolha **Detalhes…**. As Configurações abrem com a linha desse computador expandida.
2. Desative as chaves que você não quer.

![As quatro chaves de compartilhamento de uma conexão na janela “Configurações”: duas para a área de transferência e duas para arquivos, todas ativadas](/media/window-sharing.en.webp)

A alteração vale na hora e é mantida depois de reiniciar. Os dois computadores são verificados em cada sentido, então um sentido é fechado assim que um dos dois o desativa. Em um computador controlado, as chaves para o computador principal ficam nas **Configurações**, em Conexões de entrada.

Desativar as chaves de texto deixa a cópia de arquivos ativada, e vice-versa. Para um computador que não pode receber arquivos, como um computador Linux, **Enviar arquivos** e **Receber arquivos** ficam em cinza.

## Deixe as senhas de fora

Algumas cópias nunca devem sair do computador.

- Nas **Configurações**, em Privacidade da área de transferência, escolha **Gerenciar** e selecione os apps cujas cópias nunca são compartilhadas, por exemplo um gerenciador de senhas. O RoamKey olha qual app está em primeiro plano no momento da cópia.
- No macOS, as cópias que um app marca como ocultas ficam de fora automaticamente. A maioria dos gerenciadores de senhas marca as cópias dele assim.

![A janela “Privacidade da área de transferência” com dois apps excluídos e um seletor para adicionar outro](/media/window-clipboard-privacy.en.webp)

A lista é mantida para cada computador, então defina-a em todos os computadores em que você copia senhas.

## Onde ler mais

- [Sincronização da área de transferência](/docs/clipboard-sync/) descreve cada chave e as chaves correspondentes no arquivo de configuração.
- [Copiar arquivos](/docs/copying-files/) trata de arrastar arquivos pela borda da tela e dos limites no Windows.
- [Criptografia](/docs/encryption/) explica como a conexão entre os computadores é protegida.
