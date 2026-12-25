---
title: "Adicionar um computador: arraste-o, use Procurar ou digite o endereço IP"
description: Como arrastar um computador novo para a disposição no computador principal ou deixá-lo de fora, quando clicar em Procurar e como adicionar um computador pelo endereço IP se ele não for encontrado.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre adicionar um computador, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.2
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Um computador novo aparece no computador principal como um cartão em **Computadores aguardando para serem adicionados**. Arraste o cartão para a disposição para conectá-lo ou feche-o (**Não adicionar**) para deixá-lo de fora. Se um computador não aparecer, clique em **Procurar** para buscar de novo. Se a descoberta não o encontrar, adicione-o pelo endereço IP nas **Configurações**.

![Clicar em “Usar como computador principal” e depois arrastar os cartões de dois computadores para a disposição, onde eles viram blocos conectados](/media/setup.en.webp)

## Arrastar um computador novo para a disposição

Um computador que nunca foi adicionado neste computador principal e anuncia “Eu pertenço a você” não é conectado. Ele aparece como um cartão na seção **Computadores aguardando para serem adicionados** da janela do computador principal, abaixo da área de disposição. Um cartão se parece com um bloco: ele tem o papel de parede do computador, desfocado até que o computador seja adicionado, o nome, o sistema e o endereço dele, e o estado “Aguardando adição”. Enquanto você não tiver arrastado um primeiro computador, uma animação curta mostra como fazer isso.

![A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

Arraste o cartão para a disposição e solte. Um contorno tracejado mostra onde o computador vai ficar; pode ser também entre dois computadores. Se você o soltar sobre um computador que já está lá, ele vai para o lugar livre mais próximo e não move mais nada. Se você soltar fora da disposição ou pressionar Esc, nada é adicionado e o cartão permanece.

![Um cartão é arrastado para um lugar livre na área de disposição; um contorno tracejado mostra onde o computador vai ficar](/media/window-drag-card.en.webp)

O computador principal se conecta ao computador na hora, coloca-o onde você soltou e o memoriza. O registro é a própria conexão na configuração do computador principal. Quando esse computador reinicia ou muda de endereço, ou quando você deixa de ser o computador principal e volta a ser, ele se reconecta sem perguntar. A área de transferência e os arquivos são compartilhados conforme as chaves habituais desde o momento em que ele se conecta (veja [Padrões de compartilhamento](/docs/configuration/#sharing-defaults)); você não precisa mover o cursor até ele primeiro. O que você copiou antes de adicioná-lo não é enviado depois; copie de novo.

Adicionar um computador significa que ele recebe o que você faz no teclado e no mouse e compartilha a área de transferência e os arquivos com este computador. Adicione apenas computadores que você reconhece.

## Adicioná-lo pelo menu ou deixá-lo de fora

O menu de um cartão abre com um clique com o botão direito, ou com Enter quando o cartão está selecionado pelo teclado.

- **Adicionar** faz o mesmo sem arrastar. O computador vai para o lugar automático descrito em [Organizar os computadores](/docs/arranging-computers/#where-a-new-computer-lands).
- **Não adicionar** não conecta e remove o cartão. O botão de fechar que aparece no canto do cartão enquanto o cursor está sobre ele faz o mesmo. Um computador que você dispensou fica em silêncio, mesmo que fique off-line e volte ou mude de endereço, até que você clique em **Procurar** ou torne este computador o principal de novo. A escolha é salva na configuração, por isso também vale depois que o RoamKey reinicia.

![O menu aberto de um cartão com os itens “Adicionar” e “Não adicionar”](/media/window-card-menu.en.webp)

Vários computadores podem aguardar ao mesmo tempo, e cada um é adicionado ou dispensado separadamente. Não há equivalente na linha de comando para adicionar ou dispensar.

## Antes de adicioná-lo

Enquanto você não o adicionar, o computador principal não se conecta a esse computador e não lhe dá lugar na área de disposição. Ele não lhe envia entrada de teclado nem de mouse, texto da área de transferência nem avisos de arquivos, e ignora qualquer alteração na área de transferência que esse computador tente fazer.

O cartão permanece até você agir; ele não expira. Ele desaparece quando o computador sai da rede (cerca de dez segundos depois que os anúncios dele cessam) e volta se o computador ainda estiver aguardando. Uma janela do computador principal que não está visível não aparece de repente e não envia notificação; o cartão está lá quando você abre a janela. Deixar de ser o computador principal apaga todos os cartões. Os computadores que você dispensou continuam dispensados até o próximo **Procurar**.

No computador que aguarda para ser adicionado, que já entrou neste computador principal, a janela diz “Aguardando o computador principal se conectar”. Abaixo há uma linha com o nome do computador principal entre aspas: “Em “…”, arraste este computador para a disposição”. O mesmo texto também aparece quando o computador principal ainda não discou, então ele nem sempre significa que há um cartão à espera.

![A janela de um computador que entrou em um computador principal e espera ser arrastado para a disposição lá](/media/window-member-waiting.en.webp)

Um computador que ainda não aceitou entrar neste computador principal, porque a pergunta dele sobre isso continua aberta, não é mostrado na janela do computador principal. O cartão dele aparece assim que ele aceita.

## Computadores sobre os quais não se pergunta

Os computadores aos quais este computador principal se conectou em uma versão que ainda não perguntava sobre computadores novos, e os computadores que você adicionou pelo endereço IP, se conectam sem esse cartão. Veja [Como o RoamKey criptografa a conexão](/docs/encryption/#known-risks).

Precisar adicionar um computador protege contra computadores em que o computador principal nunca confiou. Ele não retira a confiança que este computador deu antes. Um computador no qual este entrou uma vez como seu computador principal continua na lista de computadores autorizados deste computador (**Configurações**, Conexões de entrada) até que você se desconecte dele ou entre em outro computador principal. Tornar este computador o principal não o remove, então aquele computador principal mais antigo ainda pode se conectar sem ser adicionado de novo. Remova-o dessa lista se ele não deve mais poder fazer isso.

## Desfazer a adição de um computador

Escolha **Remover** no bloco do computador, ou exclua o computador nas **Configurações**, em Conexões de saída. Ele pergunta de novo depois do próximo **Procurar**, ou na próxima vez que este computador se tornar o principal.

## Buscar de novo com Procurar

**Procurar** busca de novo e mostra “Procurando computadores por perto…”. A busca termina após 15 segundos, ou antes, quando foram encontrados computadores novos e nada de novo apareceu por 4 segundos. Em seguida ela informa um destes resultados:

- “N computadores encontrados” ou “Nenhum computador novo por perto”. A segunda mensagem não aparece enquanto ainda há computadores aguardando para serem adicionados, então nunca fica ao lado dos cartões deles.
- “N novos computadores encontrados; arraste-os para a disposição para adicioná-los” quando todos os computadores novos aguardam para ser adicionados, ou “N novos computadores encontrados; M aguardando para serem adicionados” quando apenas alguns deles aguardam. Quando você tiver adicionado ou dispensado todos, a linha muda para “N computadores encontrados”.

Os computadores que já estão na janela mantêm a posição e a conexão. Um computador que você removeu da área de disposição ou excluiu nas **Configurações** não é criado de novo sozinho. Ele volta na próxima vez que você clicar em **Procurar** ou tornar o computador o principal, e precisa ser adicionado de novo. Clicar em **Procurar** também traz de volta os cartões dos computadores que você dispensou.

Um cartão fica acinzentado logo depois que você o solta. Se o computador não tiver sido adicionado, o cartão pode ser usado de novo depois de cinco segundos.

## Se nenhum computador for encontrado

O RoamKey mostra “Nenhum outro computador encontrado” com três coisas para verificar:

- Verifique se eles estão na mesma rede que este computador.
- Verifique se o RoamKey está aberto neles.
- Você também pode adicionar um pelo endereço IP.

![A janela do computador principal quando a busca não encontrou nenhum outro computador, com itens para verificar e um link para adicionar um pelo endereço IP](/media/window-not-found.en.webp)

Verifique também se **Descoberta mDNS** está ativada nas **Configurações** (Descoberta de rede) em todos os computadores e se nada bloqueia o multicast na rede local. O firewall de cada computador também precisa deixar o RoamKey passar; veja [Firewall e portas](/docs/command-line/#firewall-and-ports).

## Adicionar um computador pelo endereço IP

Este é o recurso de reserva para quando a descoberta não encontra um computador. É o procedimento manual das versões anteriores.

1. No computador principal, abra as **Configurações** e, em Conexões de saída, clique em **Adicionar**. Digite o nome do host ou o endereço IP do outro computador (e a porta e o lado, quando forem pedidos).
2. No outro computador, abra as **Configurações** e, em Conexões de entrada, clique em **Autorizar**. Digite a impressão digital do certificado do computador principal, que ele mostra em Geral.

Uma conexão adicionada assim não tem impressão digital registrada, então o computador principal não verifica qual computador responde; ele se comporta como nas versões anteriores. O computador aparece na janela do computador principal como qualquer outro.
