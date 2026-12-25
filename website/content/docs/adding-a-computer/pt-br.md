---
title: Adicionar um computador com Permitir, Procurar ou o endereço IP
description: Como um computador novo entra no computador principal. O que Permitir e Ignorar fazem, quando clicar em Procurar e como adicionar um computador pelo endereço IP.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre adicionar um computador, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Um computador novo aparece no computador principal em **Novos computadores encontrados**. Clique em **Permitir** para conectá-lo ou em **Ignorar** para deixá-lo de fora. Se um computador não aparecer, clique em **Procurar** para buscar de novo. Se a descoberta não o encontrar, adicione-o pelo endereço IP nas **Configurações**.

![Clicar em “Usar como computador principal” e depois em “Permitir” em dois computadores encontrados, que então aparecem como blocos conectados](/media/setup.en.webp)

## Permitir ou ignorar um computador novo

Um computador que nunca foi permitido neste computador principal e anuncia “Eu pertenço a você” não é conectado. Ele aparece na seção **Novos computadores encontrados** da janela do computador principal. A seção explica: “Depois de permitido, o novo computador recebe tudo o que você faz no teclado e no mouse e compartilha a área de transferência e os arquivos com este computador. Permita apenas computadores que você reconheça.” Cada linha mostra o nome e o endereço do computador, e dois botões.

- **Permitir** conecta ao computador na hora, coloca-o na área de disposição e o memoriza. O registro é a própria conexão na configuração do computador principal. Quando esse computador reinicia ou muda de endereço, ou quando você deixa de ser o computador principal e volta a ser, ele se reconecta sem perguntar. A área de transferência e os arquivos são compartilhados conforme as chaves habituais desde o momento em que ele se conecta (veja [Padrões de compartilhamento](/docs/configuration/#sharing-defaults)); você não precisa mover o cursor até ele primeiro. O que você copiou antes de clicar em **Permitir** não é enviado depois; copie de novo. Onde o bloco vai parar é descrito em [Organizar os computadores](/docs/arranging-computers/).
- **Ignorar** não conecta e remove o aviso. Um computador que você ignorou fica em silêncio, mesmo que fique off-line e volte ou mude de endereço, até que você clique em **Procurar** ou torne este computador o principal de novo. A escolha é salva na configuração, por isso também vale depois que o RoamKey reinicia.

Vários computadores podem aguardar ao mesmo tempo, e cada um é permitido ou ignorado separadamente. Não há equivalente de **Permitir** e **Ignorar** na linha de comando.

![A janela do computador principal com um computador conectado e dois novos na lista abaixo, cada um com um botão “Ignorar” e um botão “Permitir”](/media/window-allow.en.webp)

## Antes de clicar em Permitir

Enquanto você não clicar em **Permitir**, o computador principal não se conecta a esse computador e não lhe dá lugar na área de disposição. Ele não envia entrada de teclado nem de mouse, texto da área de transferência nem avisos de arquivos, e ignora qualquer alteração na área de transferência que esse computador tente fazer.

O aviso permanece até você agir; ele não expira. Ele desaparece quando o computador sai da rede (cerca de dez segundos depois que os anúncios dele cessam) e volta se o computador ainda estiver aguardando. Uma janela do computador principal que não está visível não aparece de repente e não envia notificação; o aviso está lá quando você abre a janela. Deixar de ser o computador principal apaga todos os avisos. Os computadores que você ignorou continuam ignorados até o próximo **Procurar**.

No computador que está sendo permitido, que já entrou neste computador principal, a janela diz “Aguardando o computador principal se conectar”. Abaixo há uma linha com o nome do computador principal entre aspas: “Se “…” mostrar um aviso, clique em “Permitir” lá”. O mesmo texto também aparece quando o computador principal ainda não discou, então ele nem sempre significa que há um aviso à espera.

![A janela de um computador que escolheu um computador principal e espera até que “Permitir” seja clicado lá](/media/window-member-waiting.en.webp)

## Computadores sobre os quais não se pergunta

Os computadores aos quais este computador principal se conectou em uma versão anterior à existência de **Permitir**, e os computadores que você adicionou pelo endereço IP, não são objeto de pergunta. Veja [Como o RoamKey criptografa a conexão](/docs/encryption/#known-risks).

**Permitir** protege contra computadores em que o computador principal nunca confiou. Ele não retira a confiança que este computador deu antes. Um computador no qual este entrou uma vez como seu computador principal continua na lista de computadores autorizados deste computador (**Configurações**, Conexões de entrada) até que você se desconecte dele ou entre em outro computador principal. Tornar este computador o principal não o remove, então aquele computador principal mais antigo ainda pode se conectar sem um **Permitir**. Remova-o dessa lista se ele não deve mais poder fazer isso.

## Desfazer um Permitir

Escolha **Remover** no bloco do computador, ou exclua o computador nas **Configurações**, em Conexões de saída. Ele pergunta de novo depois do próximo **Procurar**, ou na próxima vez que este computador se tornar o principal.

## Buscar de novo com Procurar

**Procurar** busca de novo e mostra “Procurando computadores por perto…”. A busca termina após 15 segundos, ou antes, quando foram encontrados computadores novos e nada de novo apareceu por 4 segundos. Em seguida ela informa um destes resultados:

- “N computadores encontrados” ou “Nenhum computador novo por perto”. A segunda mensagem não aparece enquanto há computadores aguardando o seu **Permitir**, então nunca fica ao lado dos avisos deles.
- “N novos computadores encontrados, aguardando que você os permita” quando os computadores novos aguardam o seu **Permitir**, ou “N novos computadores encontrados, M aguardando que você os permita” quando apenas alguns deles aguardam. Quando você tiver permitido ou ignorado todos, a linha muda para “N computadores encontrados”.

Os computadores que já estão na janela mantêm a posição e a conexão. Um computador que você removeu da área de disposição ou excluiu nas **Configurações** não é criado de novo sozinho. Ele volta na próxima vez que você clicar em **Procurar** ou tornar o computador o principal, e precisa ser permitido de novo. Clicar em **Procurar** também traz de volta os avisos dos computadores que você ignorou.

Se você clicar em um botão e nada acontecer em cinco segundos, os botões voltam a ficar clicáveis para que você possa repetir a escolha.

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
