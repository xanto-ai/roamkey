---
title: "Os computadores não se encontram ou não se conectam: o que verificar"
description: "O que verificar, em ordem, quando o RoamKey não encontra um computador ou não se conecta a ele: o cartão no computador principal, a rede, o firewall e o endereço IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste tutorial ao lado do logotipo do RoamKey
topic: t002
product: 0.19.5
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Verifique estas coisas em ordem: o RoamKey está aberto em todos os computadores e exatamente um deles é o computador principal; você arrastou o computador novo para a disposição; todos os computadores estão na mesma rede local; o firewall deixa o RoamKey passar pela porta 4252. Se a rede impede os dispositivos de se enxergarem, adicione o computador pelo endereço IP.

![Quatro itens para verificar em sequência: o RoamKey está aberto, o computador foi adicionado, os dois estão na mesma rede e o firewall deixa o RoamKey passar](/media/check-connection.webp)

## Leia o que a janela diz

O texto na janela do RoamKey costuma indicar qual passo está faltando.

| O que você vê | O que significa |
| --- | --- |
| “Aguardando o computador principal…” | Nenhum computador principal se conectou a este computador ainda. Muitas vezes nenhum computador é o principal, ou este computador não o enxerga. Passos 1 e 3. |
| “Nenhum outro computador encontrado”, no computador principal | A descoberta não encontrou nada. Passos 1 e 3. |
| “Aguardando adição”, no computador principal | O computador foi encontrado. Passo 2. |
| “Aguardando o computador principal se conectar” | Muitas vezes há um cartão à espera no computador principal. Passo 2. |
| Um bloco cinza que diz “Off-line” | O computador é conhecido, mas não pode ser alcançado agora. Passos 3 e 4. |
| “O computador principal está off-line” | O computador principal foi encerrado, entrou em repouso ou saiu da rede. Veja a última seção. |

## Passo 1: o RoamKey está aberto e um computador é o principal

1. Abra o RoamKey em todos os computadores. Fechar a janela não o encerra: no macOS ele fica na barra de menus e, no Windows, na área de notificação.
2. No computador ao qual o teclado e o mouse estão ligados, clique em **Usar como computador principal**.
3. Verifique se nenhum outro computador é um computador principal, porque um computador principal nunca entra em outro. Em um computador que virou o principal por engano, clique em **Deixar de ser o computador principal**.
4. No computador principal, clique em **Procurar**. A busca termina após 15 segundos no máximo e depois diz o que encontrou.
5. Use a mesma versão do RoamKey em todos os computadores.

![A janela do RoamKey antes de conectar qualquer coisa: o nome e o endereço do computador e o botão “Usar como computador principal”](/media/window-home.en.webp)

## Passo 2: adicione o computador no computador principal

O computador principal não se conecta sozinho a um computador novo. O computador aguarda como um cartão em **Computadores aguardando para serem adicionados**. Arraste o cartão para a disposição acima dessa seção. Enquanto você não fizer isso, o computador não está conectado.

![A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

- O cartão não gera notificação. Se a janela do computador principal estiver fechada, abra-a e olhe.
- Se você fechou o cartão (**Não adicionar**), ou escolheu **Remover** em um bloco, o computador não volta sozinho. Clique em **Procurar**; o cartão volta e você pode arrastá-lo para a disposição.

O outro lado também pode perguntar. Um computador que já pertence a outro computador principal, ou que tem **Perguntar antes de se conectar a um computador principal** ativado, mostra uma pergunta com **Conectar** e **Não conectar**. Responda nesse computador; até lá, ele não tem cartão no computador principal. Um computador em que você clicou em **Desconectar** espera até que você clique em “Reconectar a” e o nome do computador principal na tela inicial dele. As regras estão em [Quem pode controlar um computador](/docs/who-may-control/).

## Passo 3: todos os computadores estão na mesma rede

A descoberta automática funciona dentro de uma única rede local.

- Verifique se todos os computadores estão na mesma rede.
- Algumas redes impedem os dispositivos de se enxergarem, por exemplo algumas redes Wi-Fi para convidados. A descoberta não funciona ali. Vá para o passo 5.
- A descoberta usa mDNS, que é uma forma de multicast. Nas **Configurações**, em Descoberta de rede, **Descoberta mDNS** precisa estar ativada, em todos os computadores. Se algo na rede bloqueia o multicast, vá para o passo 5.

![A janela do computador principal quando a busca não encontrou nenhum outro computador, com itens para verificar e um link para adicionar um pelo endereço IP](/media/window-not-found.en.webp)

## Passo 4: o firewall deixa o RoamKey passar

O RoamKey usa a porta UDP 4252 para teclado e mouse, a menos que você tenha escolhido outra porta nas Configurações. Copiar arquivos e textos longos usa o mesmo número de porta em TCP.

- **Windows.** Quando o RoamKey inicia e o Firewall do Windows ainda não tem uma regra para ele, o RoamKey pede uma vez a confirmação de administrador e adiciona a regra. Se você recusou, ele não pergunta de novo. Abra um prompt de comando como administrador e execute `roamkey firewall`.
- **Linux.** Execute `sudo roamkey firewall`. Com ufw ou firewalld, ele adiciona a regra sozinho; com nftables ou iptables, ele só mostra o comando, e você mesmo o executa. Ele abre apenas UDP. Para textos longos, libere você mesmo também o mesmo número de porta em TCP.
- **Qualquer outro firewall.** Verifique se a porta UDP 4252, ou a que você escolheu, está aberta nele, e o mesmo número de porta em TCP para copiar arquivos e textos longos.

## Passo 5: adicione o computador pelo endereço IP

Quando a descoberta não consegue encontrar um computador, você pode indicá-lo você mesmo. Cada computador mostra o nome e o endereço dele na rede local na primeira janela do RoamKey.

1. No computador principal, abra as **Configurações**. Em Conexões de saída, clique em **Adicionar**. Digite o nome do host ou o endereço IP do outro computador, por exemplo `192.168.1.20` ou `office-pc.local`, e a porta e o lado, quando forem pedidos.
2. No outro computador, abra as **Configurações**. Em Conexões de entrada, clique em **Autorizar**. Digite a impressão digital do certificado do computador principal, que ele mostra nas Configurações, em Geral.

Um computador adicionado assim aparece na janela do computador principal como os outros. Duas coisas diferem: ele se conecta sem esperar como um cartão, e o computador principal não verifica qual computador responde nesse endereço. Use isso apenas em uma rede em que você confia. Há mais detalhes em [Adicionar um computador](/docs/adding-a-computer/).

## Depois do repouso, de uma reinicialização ou de uma mudança de rede

- Um computador que você adicionou se reconecta sozinho depois de reiniciar ou de despertar. O RoamKey inicia em segundo plano quando você faz login, a menos que você tenha desativado **Abrir ao fazer login**.
- Quando o computador principal entra em repouso ou é encerrado, os outros computadores mostram “O computador principal está off-line” e se recuperam sozinhos quando ele volta.
- Um computador que mudou para outra rede volta a se conectar sozinho quando está de novo na mesma rede local do computador principal. Na versão 0.19.0, às vezes era preciso reiniciar o RoamKey para isso; o problema foi corrigido desde então. Se ainda acontecer, encerre o RoamKey nesse computador e abra-o de novo.

## Quando a conexão cai enquanto você digita

Uma queda curta não perde nem duplica teclas: o RoamKey repete cada tecla pressionada e cada clique até que o outro computador os confirme. Se a conexão ficar interrompida por mais de 5 segundos, o teclado e o mouse voltam ao computador principal, e uma notificação diz quantas teclas pressionadas não chegaram. Veja o que está no outro computador e digite de novo o que falta. Os dois computadores precisam de uma versão com esse recurso; veja [Digitar com uma conexão ruim](/docs/arranging-computers/#typing-over-a-poor-connection).

## Se ainda não funcionar

O RoamKey grava um log em cada computador; [Linha de comando](/docs/command-line/) diz onde. [Abra uma issue no GitHub](https://github.com/xanto-ai/roamkey/issues) e informe quais sistemas você usa e o que cada janela mostra.
