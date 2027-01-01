---
title: Copiar e arrastar arquivos entre computadores Mac e Windows
description: Copie arquivos em um computador e cole em outro, ou arraste-os pela borda da tela. Como a transferência funciona, onde os arquivos vão parar e os limites.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título desta página sobre copiar arquivos, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Copie arquivos ou pastas no Finder, no macOS, ou no Explorador de Arquivos, no Windows, passe para outro computador e cole. Os arquivos só são enviados quando você cola. Você também pode arrastá-los pela borda da tela. Isso funciona entre Macs e computadores Windows. É novo no Windows e precisa de mais testes, e o Linux ainda não oferece suporte.

![Dois arquivos copiados em um Mac aparecem em uma pasta de outro Mac depois de colados](/media/files.en.webp)

## Copiar e colar

Arquivos e pastas, um ou vários e de qualquer tamanho, podem ser colados em outro computador. Copiar apenas anuncia a lista de arquivos. Os bytes se movem quando você pressiona **⌘V** (macOS) ou **Ctrl+V** (Windows) no computador que recebe.

No macOS, pressione ⌘V uma vez em uma janela do Finder ou na mesa e continue com outra coisa. O RoamKey pergunta ao Finder qual pasta está aberta naquele momento, baixa em segundo plano e coloca os arquivos ali, demore o que demorar. Na primeira vez, o macOS pergunta se o RoamKey pode controlar o Finder. Se você não permitir, colar no Finder funciona como nos outros apps, descritos abaixo, com a diferença de que nessa primeira vez você pressiona ⌘V mais uma vez. Você pode mudar isso depois em Ajustes do Sistema → Privacidade e Segurança → Automação. Uma janela do Finder que não mostra uma pasta real, como Recentes, resultados de busca ou uma etiqueta, não pode receber os arquivos diretamente: colar ali também funciona como nos outros apps.

Em qualquer outro app no macOS:

1. O RoamKey segura o ⌘V e baixa os arquivos para `~/Library/Caches/RoamKey/received/`.
2. Ele os coloca na área de transferência como URLs de arquivo comuns e depois envia o ⌘V ao app.
3. Se o download levar mais de 15 segundos, o RoamKey não cola automaticamente, porque a essa altura você pode estar fazendo outra coisa. Ele avisa quando os arquivos estão prontos; pressione ⌘V de novo para colar.

O Windows funciona do mesmo modo com Ctrl+V. Os arquivos são baixados para `%LOCALAPPDATA%\RoamKey\Cache\received\`, colocados na área de transferência como uma lista de arquivos, e depois o Ctrl+V é enviado ao programa.

No Windows, um download com mais de 50 MB mostra um aviso quando começa, e uma falha também. No macOS, uma pequena janela mostra as duas coisas; ela é descrita na próxima seção. As falhas também são gravadas no log.

## A janela de transferência em um Mac

Uma transferência que leva mais de um segundo aparece em uma pequena janela no canto superior direito da tela do Mac que recebe: o que está chegando, de qual computador, quanto já chegou e um botão para cancelar. Várias transferências podem ocorrer ao mesmo tempo, cada uma com a própria linha; são mostradas até cinco linhas, com as que estão em andamento primeiro. A janela diz para onde os arquivos foram e desaparece depois de alguns segundos; uma falha fica até você fechá-la. A janela é do próprio RoamKey, então não depende dos ajustes de notificações do Mac.

![A pequena janela no canto de um Mac: uma transferência em andamento com a barra de progresso e uma já concluída](/media/window-transfer.en.webp)

Nunca há meio arquivo na pasta. Os arquivos são reunidos primeiro no cache do próprio RoamKey e só depois movidos para a pasta, então uma transferência cancelada ou interrompida não deixa nada ali. Se nesse meio-tempo a pasta for excluída ou renomeada, ou se o disco dela estiver cheio ou for desconectado, os arquivos ficam em `~/Library/Caches/RoamKey/drops/` por um dia, e a janela avisa isso. Para uma pasta em outro disco, o disco de inicialização também precisa de espaço livre suficiente, e os arquivos são copiados mais uma vez no final.

## As chaves dos arquivos

Copiar arquivos e arrastá-los pela borda da tela são controlados por duas chaves para cada par de computadores: **Enviar arquivos** (`file_send`) e **Receber arquivos** (`file_receive`). Elas são independentes das chaves do texto da área de transferência; veja [Uma chave para cada sentido](/docs/clipboard-sync/#one-switch-for-each-direction).

![As quatro chaves de compartilhamento de uma conexão na janela “Configurações”: duas para a área de transferência e duas para arquivos, todas ativadas](/media/window-sharing.en.webp)

Os arquivos seguem o mesmo caminho que o texto. Isso inclui um computador principal que faz a ponte entre dois computadores controlados.

## Como a transferência funciona

- **Atalho.** Somente ⌘V simples (macOS) ou Ctrl+V (Windows) é segurado. ⌘⇧V, Ctrl+Shift+V e Editar → Colar em um menu se comportam como de costume.
- **Transporte.** Os arquivos vão por TLS sobre TCP, no mesmo número de porta do tráfego de entrada em UDP (`4252` por padrão). O computador que disca a conexão de entrada também abre a conexão TCP, então nenhum pareamento extra é necessário. A conexão é autenticada com os mesmos certificados; o certificado do servidor precisa ser igual ao visto na sessão de entrada ativa.
- **Repasse.** Um computador no meio passa os arquivos direto adiante e não os grava no disco dele.
- **Tamanho.** Os arquivos são transmitidos em partes, então o tamanho deles não afeta o uso de memória. As transferências rodam em threads próprias, de modo que a entrada continua responsiva durante uma cópia grande.
- **Arquivos recebidos.** Os dois últimos downloads ficam no cache até uma reinicialização, então colar os mesmos arquivos de novo funciona sem um segundo download. Colar no Finder no macOS não deixa nada no cache, e da próxima vez os arquivos são baixados de novo.
- **Disponibilidade.** O computador de origem precisa continuar conectado e ainda ter os arquivos copiados quando você cola.

## Quais computadores podem participar

O macOS e o Windows têm transferência de arquivos, em todas as combinações. O outro computador anuncia isso quando se conecta. O Linux não participa de ofertas nem de arrastos de arquivos, e um computador Windows que executa uma versão anterior a este recurso também não. Teclado, mouse e área de transferência de texto funcionam como de costume com eles.

Para um computador assim, a janela de configurações deixa **Enviar arquivos** e **Receber arquivos** em cinza e diz “O outro computador ainda não oferece suporte à transferência de arquivos” ou, quando é este computador que não pode, “Este computador ainda não oferece suporte à transferência de arquivos”. Os valores das chaves não mudam.

Se você arrastar arquivos para um computador que não pode recebê-los, você recebe uma notificação (uma notificação do macOS ou um balão na bandeja do Windows). Se um computador anuncia uma cópia de arquivos a um computador que não pode receber arquivos, aparece um aviso na janela de configurações.

## Arrastar arquivos pela borda da tela

Copiar e arrastar arquivos no Windows é novo. A transferência em si foi testada entre um Mac e um computador Windows, mas copiar, arrastar e colar ainda não foi testado do início ao fim em uma área de trabalho real do Windows. Espere arestas por aparar e [conte o que encontrar](https://github.com/xanto-ai/roamkey/issues).

No Windows, selecione arquivos ou pastas no Explorador de Arquivos ou na área de trabalho, mantenha o botão esquerdo pressionado e atravesse a borda de tela configurada. Um pequeno ícone com o nome e a quantidade acompanha o cursor no outro computador. Solte sobre uma janela do Explorador de Arquivos ou sobre a área de trabalho e os arquivos são copiados ali. Pressione Esc antes de soltar para cancelar. Os arquivos de origem continuam onde estão, e a área de transferência não é tocada.

Em um Mac, arrastar funciona do mesmo modo. Solte sobre uma janela do Finder, um ícone de pasta ou a mesa e siga em frente. Clicar, digitar, rolar, trocar de app ou fechar a janela não faz diferença: os arquivos aparecem ali assim que estão completos. Um nome que já existe ganha um número. Uma janela do Finder que não mostra uma pasta real, como Recentes, resultados de busca ou uma etiqueta, não pode receber itens soltos: nesse caso, os arquivos ficam na pasta de recebidos (`~/Library/Caches/RoamKey/drops/`) por um dia.

![Arquivos são soltos em uma pasta, o trabalho continua em outro lugar e os arquivos aparecem na pasta assim que estão completos](/media/files-background.webp)

O arrastar funciona nos dois sentidos, entre Windows e macOS e entre dois computadores Windows.

![Entre dois Macs: um arquivo é arrastado de uma pasta, atravessa a borda da tela e é solto em uma pasta do outro computador; o original continua onde está](/media/drag-file.webp)

## Soltar na janela de um programa

Soltar na janela de um programa, como uma área de envio de um navegador ou uma janela de bate-papo, é **experimental**, no macOS e no Windows. O programa precisa dos arquivos completos, então o RoamKey os entrega quando todos já chegaram. Um novo clique, uma tecla pressionada ou uma rolagem antes disso cancela a entrega. No Windows, outra janela em primeiro plano ou um cursor que se afastou mais que alguns pixels também a cancela, então mantenha a janela e o cursor onde você soltou. No macOS, o cursor pode ser afastado depois de soltar, mas o lugar onde você soltou precisa continuar visível: se outra janela o cobrir quando os arquivos chegarem, a entrega também é cancelada.

Depois de uma entrega cancelada, os arquivos são guardados por um dia. No macOS, eles ficam em `~/Library/Caches/RoamKey/drops/`, e a janela de transferência oferece mostrá-los no Finder. No Windows, eles ficam em `%LOCALAPPDATA%\RoamKey\Cache\drops\` e são mostrados no Explorador de Arquivos. No Windows, o mesmo acontece quando você solta sobre a barra de tarefas ou outro lugar que não pode receber arquivos. Também não é possível soltar em programas executados como administrador.

## Nomes de arquivo e links no Windows

- **Nomes de arquivo.** Os nomes que o Windows não permite são alterados na chegada: os caracteres proibidos viram `_`, os nomes reservados, como `CON`, ganham um `_`, os espaços e pontos no final são removidos e os nomes longos demais são encurtados. Um nome que já existe ganha um número (`report (1).txt`). Um aviso lista o que foi renomeado. Se o caminho final fosse mais longo que 259 caracteres, a transferência falha e informa isso.
- **Links simbólicos** e junções não são transferidos. Uma pasta arrastada que contém um link não é transferida de modo algum, e um aviso diz o motivo. Ao colar, os links ficam de fora e o restante chega com um aviso.

## Limites no Windows

- **Os avisos dependem da janela ou do ícone na bandeja.** Os avisos do Windows são balões da bandeja mostrados pelo app RoamKey. Com apenas o serviço em segundo plano em execução (`roamkey daemon`), eles não aparecem; o log apenas informa que um aviso não foi mostrado, sem o texto dele.
- **Acesso controlado a pastas.** Se o *Acesso controlado a pastas* da Segurança do Windows estiver ativado (ele vem desativado por padrão), o Windows pode impedir o RoamKey de gravar na Área de Trabalho ou em Documentos e mostrar o próprio aviso. Isso não foi testado.
- **Guias do Explorador de Arquivos e lugares especiais.** Soltar em uma janela do Explorador de Arquivos com guias (Windows 11) só funciona quando o RoamKey consegue saber qual guia está sob o cursor. Se não consegue, ou se a janela mostra Página Inicial, Este Computador, uma biblioteca, a Lixeira, resultados de pesquisa ou o interior de um zip, os arquivos vão para a pasta de recebimento (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) e são mostrados no Explorador de Arquivos. Se você soltar sobre o ícone de uma subpasta, os arquivos vão para a pasta que a janela está mostrando, não para a subpasta. Os ícones soltos na área de trabalho são posicionados pelo Windows, não no cursor.
- **Soltar volumes grandes** mostra o aviso de “recebendo” quando 50 MB já chegaram, sem o tamanho total.

## Limites em todos os sistemas

- **Fora do lado do computador principal.** Arrastar arquivos de um computador controlado que não está ao lado do computador principal em direção a ele não é suportado, porque o cursor teria de passar por outro computador controlado. Use copiar e colar. Dois outros limites do arrastar estão em [Organizar os computadores](/docs/arranging-computers/#limits).
- **Primeiros dados lentos.** Uma transferência que não recebe nada por 30 segundos é tratada como conexão perdida; isso vale também entre Macs. Os primeiros dados de uma transferência podem levar até 2 minutos, para dar tempo de o sistema pedir acesso. Arquivos que existem apenas na nuvem (OneDrive, iCloud) e que o sistema leva mais tempo que isso para baixar podem ser informados como conexão perdida.
- **Texto.** Os limites do texto da área de transferência estão em [Como funciona a sincronização da área de transferência](/docs/clipboard-sync/#limits).
