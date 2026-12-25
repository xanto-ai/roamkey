---
title: Como compartilhar um teclado e um mouse entre um Mac e um PC com Windows
description: Passo a passo, do download à primeira travessia. Instale o RoamKey no Mac e no PC com Windows, escolha o computador principal, clique em Permitir e atravesse.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t003
product: 0.19.0
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Instale o RoamKey nos dois computadores e abra-o nos dois. No que tem o teclado e o mouse, clique em **Usar como computador principal**. Quando o outro computador aparecer, clique em **Permitir**. Depois empurre o cursor além da borda da tela: ele continua no outro computador, e o teclado o acompanha. O RoamKey é grátis.

![O cursor vai de um Mac para um computador Windows, o texto é digitado lá com o mesmo teclado, e o cursor volta](/media/mac-windows.webp)

## O que você precisa

- Um Mac com Apple silicon e macOS 15 ou posterior. Em um Mac Intel, o RoamKey precisa ser compilado a partir do código-fonte; veja [Compilar a partir do código-fonte](/docs/building-from-source/).
- Um PC com Windows 10 ou posterior de 64 bits.
- Os dois computadores na mesma rede local, por cabo ou por Wi-Fi. Use uma rede em que você confia.
- Uma tela para cada computador. O RoamKey compartilha o teclado e o mouse, não a imagem.
- A mesma versão do RoamKey nos dois.

## Passo 1: instale o RoamKey no Mac

1. Baixe o arquivo `.dmg` na [página de download](/download/).
2. Abra-o e arraste o RoamKey para Applications.
3. Inicie o RoamKey. O app é assinado com um Developer ID e notarizado pela Apple.
4. Uma janela **Configurar RoamKey** lista duas permissões, Acessibilidade e Monitoração de Entrada, cada uma com um botão **Abrir Ajustes**. Permita-as nos Ajustes do Sistema. O RoamKey reinicia sozinho quando elas são permitidas. A Acessibilidade sozinha basta para o RoamKey funcionar.

![A janela de configuração em um Mac com as duas permissões que o RoamKey pede, “Acessibilidade” e “Monitoração de Entrada”, ambas ainda não permitidas](/media/window-permissions.en.webp)

O RoamKey roda na barra de menus e não tem ícone no Dock. Use o item da barra de menus para abrir a janela dele.

## Passo 2: instale o RoamKey no PC com Windows

1. Baixe o arquivo `-setup.exe` na [página de download](/download/) e execute-o. Ele instala para o usuário atual e não precisa de direitos de administrador.
2. Inicie o RoamKey pela última página do instalador ou pelo menu Iniciar.
3. Na primeira inicialização, o RoamKey pede uma vez a confirmação de administrador para poder adicionar uma regra ao Firewall do Windows. Confirme. Sem a regra, os dois computadores podem não se alcançar.

Fechar a janela não encerra o RoamKey. Ele fica na área de notificação. O Windows 11 coloca os ícones novos na área de estouro, atrás da setinha; você pode arrastar o ícone do RoamKey para a barra de tarefas.

## Passo 3: escolha o computador principal

Os dois computadores agora mostram a mesma janela pequena: o nome do computador, o endereço dele na rede local e um botão **Usar como computador principal**.

O computador principal é o que tem o teclado e o mouse. Tanto o Mac quanto o PC com Windows podem ser o computador principal. Clique em **Usar como computador principal** nesse. A janela dele cresce e começa a procurar computadores por perto.

## Passo 4: permita o outro computador

O outro computador aparece na janela do computador principal em **Novos computadores encontrados**. Você não digita nenhum endereço. Clique em **Permitir**. O computador principal se conecta a ele e coloca o bloco dele na área de disposição ao lado do bloco do computador principal. A partir daí ele se conecta sozinho e você não é perguntado de novo.

![Clicar em “Usar como computador principal” e depois em “Permitir” em dois computadores encontrados, que então aparecem como blocos conectados](/media/setup.en.webp)

Permita apenas computadores que você reconhece. Um computador que você permite recebe a entrada do seu teclado e do seu mouse e compartilha a área de transferência e os arquivos com o computador principal.

## Passo 5: coloque o bloco no lado certo

O primeiro computador que você permite fica à direita do computador principal. Se o outro computador está à esquerda na sua mesa, arraste o bloco dele para a esquerda do bloco do computador principal e solte. Um contorno tracejado mostra onde ele vai ficar. A mudança vale na hora e é salva.

![Arrastar o bloco de um computador para outro lado da área de disposição; um contorno tracejado mostra onde ele vai ficar](/media/arrange.en.webp)

## Passo 6: atravesse

Empurre o cursor além da borda da tela em que os dois blocos se tocam. Ele continua no outro computador, e o que você digita agora vai para lá. Empurre de volta pela mesma borda para retornar.

Se o cursor ficar preso no outro computador, pressione o atalho de liberação. Por padrão é Ctrl + Shift + Alt + Super, e ele traz o teclado e o mouse de volta ao computador principal.

## Mac e Windows: o que saber

- **Command e Control.** Se o Mac é o computador principal, você pode ativar **Usar Command como Control** para o PC com Windows. Command+C, V, A e Z chegam então ao Windows como Ctrl+C, V, A e Z. A tecla Control continua funcionando como Control. No bloco do PC com Windows, abra o menu e escolha **Detalhes…** para encontrar a chave. Ela vem desativada.
- **Um cursor invisível no Windows.** Se nenhum mouse real estiver conectado ao PC com Windows, o cursor fica invisível ali enquanto outro computador o controla. Este é um problema conhecido.
- **Copiar e colar.** O texto que você copia em um computador pode ser colado no outro, até 4 KiB por cópia. Veja [Copiar e colar entre computadores](/guides/copy-and-paste-between-computers/).
- **Arquivos.** Copie arquivos no Finder e cole-os no Explorador de Arquivos com Ctrl+V, ou ao contrário, com Command+V. Copiar arquivos de e para o Windows é novo e precisa de mais testes. Veja [Copiar arquivos](/docs/copying-files/).

## Se o outro computador não aparecer

Clique em **Procurar** no computador principal. Se nada for encontrado, siga [Os computadores não se encontram ou não se conectam](/guides/computers-cannot-connect/).

## Mais de dois computadores

Os mesmos passos valem para um terceiro e um quarto computador. Veja [Três ou mais computadores](/guides/three-or-more-computers/).
