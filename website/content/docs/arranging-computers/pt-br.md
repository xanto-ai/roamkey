---
title: Organize os computadores como eles estão na sua mesa
description: Arraste os blocos na área de disposição do computador principal para definir qual borda de tela leva a qual computador. Como os blocos se movem, como o cursor atravessa e os limites.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre organizar computadores, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

No computador principal, a janela principal mostra uma área de disposição com um bloco por computador. Arraste os blocos até que correspondam a onde os computadores estão na sua mesa. Dois blocos que compartilham uma borda são vizinhos: empurre o cursor além dessa borda e ele passa para o outro computador. A disposição é salva automaticamente.

![Arrastar o bloco de um computador para outro lado da área de disposição; um contorno tracejado mostra onde ele vai ficar](/media/arrange.en.webp)

## Os blocos

O bloco do próprio computador principal é marcado com **Computador principal**. Cada bloco mostra o nome do computador sobre o papel de parede da área de trabalho desse computador, nítido por padrão. Mova o cursor sobre um bloco e o papel de parede vira vidro fosco em cerca de 0,2 segundo; afaste-se e ele volta a ficar nítido. O bloco deste computador na primeira tela e na janela de um computador controlado se comporta do mesmo modo. Um bloco que não está conectado fica em cinza e diz “Off-line”.

## Onde um computador novo fica

Os blocos ficam em uma grade de células iguais, uma por computador. Não há limite para quantos computadores você pode organizar.

Um computador que você arrasta fica onde você solta o cartão dele. Um computador que você adiciona com **Adicionar** no menu do cartão ocupa a célula livre mais próxima do computador principal que encosta em um computador já presente na área de disposição. Por isso, os computadores adicionados assim um após o outro ficam na ordem em que você os adiciona. Os quatro primeiros ficam à direita, depois à esquerda, depois abaixo e depois acima do computador principal. Os seguintes preenchem os cantos e o anel seguinte, mais afastado.

![Uma disposição cresce de três computadores em fila para cinco e depois para nove ao redor do computador principal, e o cursor os visita cruzando as bordas que eles compartilham](/media/grid-nine.webp)

## Mover um bloco

- Arraste um bloco (inclusive o do próprio computador principal) e solte. Um contorno tracejado mostra onde ele vai ficar. Solte-o no meio de outro bloco e os dois trocam de lugar. Solte-o entre dois blocos vizinhos, lado a lado ou um acima do outro, perto da borda que eles compartilham, e ele entra entre os dois: os blocos de um dos lados se afastam uma célula, e tudo mantém a ordem. Solte-o em um espaço vazio e ele vai para o ponto mais próximo que encosta em outro computador.
- Ou selecione um bloco e pressione uma tecla de seta, ou abra o menu do bloco e escolha **Mover para a esquerda**, **Mover para a direita**, **Mover para cima** ou **Mover para baixo**. O bloco se move uma célula ou troca de lugar com o computador que está nessa célula. Se essa célula não puder ser usada, o bloco vai para o lugar utilizável mais próximo nessa direção. Quando não há nenhum, você vê “Não há espaço nesse lado”.
- Os computadores sempre permanecem em um único bloco conectado. Quando um movimento deixaria um computador isolado, ele é puxado de volta para junto dos outros. O contorno tracejado mostra o lugar final.
- A nova disposição vale para o cursor de imediato e é salva automaticamente. Ela continua igual depois de reiniciar e quando um computador fica off-line e volta.

![Um bloco é arrastado para o meio de dois computadores, e os blocos de um dos lados abrem espaço para ele](/media/window-insert.en.webp)

## Mover o cursor entre computadores

Empurre o cursor além da borda que dois blocos têm em comum e ele passa para o vizinho, na altura ou largura correspondente. Os cantos não se conectam, e uma borda sem vizinho mantém o cursor dentro da tela.

O cursor pode atravessar vários computadores em sequência (o computador principal, depois B, depois C) e voltar pelo mesmo caminho. O teclado e o mouse continuam sendo os do computador principal. Um computador com vários monitores conta como um bloco; o cursor atravessa na borda externa de toda a área de trabalho dele.

O texto da área de transferência também é compartilhado com computadores que não estão ao lado do computador principal, conforme as chaves habituais. Copiar e arrastar arquivos funciona entre Macs e computadores Windows; veja [Copiar e arrastar arquivos](/docs/copying-files/).

Se um computador no caminho estiver off-line, o cursor passa por cima dele em linha reta até o próximo computador on-line. Um computador que só pode ser alcançado contornando o que está off-line não pode ser alcançado por enquanto. O bloco dele diz “Há um computador off-line no caminho; não dá para alcançar este agora”.

![Um computador está off-line, e o bloco atrás dele diz que não dá para alcançá-lo agora](/media/window-unreachable.en.webp)

## O menu de um bloco

- **Identificar** faz esse computador mostrar o nome dele na própria tela por alguns segundos. Ele só é oferecido para computadores que executam uma versão com essa função.
- **Detalhes…** abre as **Configurações** com a linha desse computador expandida.
- **Remover** pede a sua confirmação e depois tira o computador da área de disposição e ele deixa de estar adicionado neste computador principal. O computador volta à tela inicial dele, e os outros fecham o espaço. Ele não volta sozinho: depois do próximo **Procurar** ele aparece de novo em **Computadores aguardando para serem adicionados**, e você precisa adicioná-lo outra vez. Ele é então colocado de novo, não na célula antiga. O computador principal não pode ser removido, nem um computador que você adicionou pelo endereço IP (exclua esse nas **Configurações**).

![O menu aberto de um bloco com os quatro movimentos, “Identificar”, “Detalhes” e “Remover”](/media/window-menu.en.webp)

**Ajustar à janela**, um botão na área de disposição, redimensiona a área. Com muitos blocos você pode ampliar e rolar.

A opção **Posição** de uma conexão (nas **Configurações** e na linha de comando) continua funcionando. Agora ela significa “a célula bem ao lado do computador principal nesse lado”. Se já houver um computador ali, os dois trocam de lugar.

## Papel de parede nos blocos

Um bloco pode mostrar duas coisas, e elas viajam de maneiras diferentes.

- **O papel de parede nítido.** Cada computador gera uma versão reduzida do papel de parede, com no máximo 640 pixels no lado maior. O computador principal a busca pela conexão criptografada, e somente em um computador ao qual está conectado naquele momento. Ela nunca é colocada no anúncio da rede local e nunca é oferecida a um computador que ainda aguarda para ser adicionado nem a qualquer outro computador. Ela fica apenas na memória, não no disco nem no log. O arquivo do papel de parede em si nunca sai do computador. O computador principal a busca quando um computador se conecta e quando as cores dele mudam, e pergunta de novo a cada 30 segundos; sem nenhuma janela aberta, ele não busca nada. Os dois computadores precisam desta versão: com uma mais antiga, o bloco mantém os blocos de cor.
- **Os blocos de cor.** Cada computador também calcula 40 blocos de cor (8 na horizontal, 5 na vertical; cada um é a cor média da sua parte do papel de parede) e os coloca no anúncio dele na rede local. Somente essas 40 cores são públicas. Nada em 40 blocos pode ser lido como texto ou como um rosto, mas qualquer outro dispositivo na mesma rede pode vê-los.

Até que a versão nítida chegue, o bloco mostra uma versão desfocada feita com os 40 blocos de cor. Quando não há nenhum papel de parede disponível, o bloco recebe uma cor própria que nunca muda para esse computador.

Quando um papel de parede vem em uma versão clara e uma escura, o bloco mostra a que está na área de trabalho desse computador: a versão que você fixou nos ajustes do sistema ou, caso contrário, a que acompanha o modo claro ou escuro. Uma mudança de papel de parede, ou do modo claro e escuro, chega ao computador principal em cerca de 20 segundos, ou em até cerca de 50 segundos para a versão nítida se um anúncio se perder.

Um papel de parede não pode ser lido quando é uma cor lisa, um papel de parede em vídeo ou de alguns formatos de arquivo. Ele também não é lido quando o arquivo está em um lugar que faria o macOS pedir permissão: discos externos ou de rede, as pastas Mesa, Documentos ou Downloads e o iCloud. O RoamKey não lê de lá, para que nenhum pedido de permissão apareça. O bloco mostra a cor própria até que você mova o arquivo para outro lugar.

Não há chave para isso na interface. A variável de ambiente `ROAMKEY_NO_WALLPAPER`, destinada a testes, faz um computador se comportar como se não tivesse papel de parede legível: ele não envia nenhuma das duas formas.

## Digitar com uma conexão ruim

Enquanto você controla outro computador, cada tecla pressionada e cada clique são numerados e repetidos até que esse computador os confirme. Por isso, uma queda curta da rede não perde nem duplica teclas: o que você digitou é executado em ordem, assim que a conexão se recupera.

- Se a conexão ficar interrompida por mais de 5 segundos, o mouse e o teclado voltam ao computador principal. Uma notificação diz quantas teclas pressionadas não chegaram e a qual computador, nunca quais teclas. Elas não são digitadas sozinhas mais tarde, porque a essa altura você pode estar trabalhando em outro lugar. Veja o que está nesse computador e digite de novo o que falta.
- O atalho que traz o mouse de volta sempre funciona, também enquanto a conexão está interrompida.
- Os dois computadores precisam de uma versão com esse recurso. Com uma versão mais antiga em qualquer um dos lados, as teclas se comportam como antes.
- Isso foi testado entre Macs, ainda não em um computador Windows ou Linux real.

## Limites

- Arrastar arquivos de um computador controlado para outro computador controlado não é suportado; use copiar e colar. Arrastar arquivos do computador principal, passando por um computador, para outro mais distante não foi verificado.
- Enquanto um botão do mouse está pressionado, por exemplo ao selecionar texto ou arrastar uma janela, o cursor não passa de um computador controlado para o seguinte. Ele fica dentro da borda da tela do primeiro. Solte o botão e empurre de novo. Um arrastar de arquivos que começa no computador principal é a exceção.
- Um computador que executa uma versão anterior à área de disposição funciona como antes. Só é possível entrar nele quando ele está bem ao lado do computador principal, e ele não pode servir de passagem para outro computador. Ele não tem **Identificar** e não pode assumir nem ser assumido como computador principal.
- Organizar vários computadores ainda não foi testado no Linux. A área de disposição, a travessia de vários computadores e os blocos com papel de parede podem não funcionar ali como descrito.
- Edite a tabela `[arrangement]` do arquivo de configuração manualmente somente enquanto o RoamKey não estiver em execução. Uma alteração feita enquanto ele executa não tem efeito e é sobrescrita na próxima vez que o RoamKey salvar a disposição. Veja [O arquivo de configuração](/docs/configuration/).
