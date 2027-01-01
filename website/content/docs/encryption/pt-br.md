---
title: Como o RoamKey criptografa a conexão
description: O que o RoamKey criptografa, o que o computador principal verifica antes de se conectar, por que você mesmo adiciona cada computador novo e os riscos que restam em uma rede não confiável.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título desta página sobre criptografia, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

O RoamKey criptografa a entrada do teclado e do mouse com DTLS e os arquivos com TLS, e cada computador tem o seu próprio certificado. Toda conexão é criptografada. Um computador recém-encontrado não recebe nada até que você o adicione no computador principal. Os anúncios na rede local não são autenticados, então use o RoamKey apenas em uma rede em que você confia.

## O que é criptografado

O RoamKey usa a implementação de DTLS do [WebRTC.rs](https://github.com/webrtc-rs/webrtc). No momento, não há mitigações contra ataques de canal lateral baseados em tempo.

Um computador que entrou em um computador principal automaticamente é protegido exatamente como um que você autorizou manualmente: a mesma criptografia DTLS para teclado, mouse e textos curtos da área de transferência e o mesmo TLS para arquivos e textos mais longos. Entrar só decide qual impressão digital é gravada na lista de autorizados. As configurações de criptografia são as mesmas.

![Teclas digitadas e conteúdo da área de transferência trafegam entre o computador principal e os outros computadores por conexões criptografadas dentro da rede local; nenhuma linha leva à nuvem lá fora](/media/local-only.webp)

Quando o computador principal se conecta a um computador que entrou nele, ele verifica se a impressão digital do certificado desse computador é a que ele anunciou. Uma diferença encerra a conexão, o bloco mostra Off-line e um aviso é registrado no log. As conexões sem impressão digital registrada, que são as adicionadas pelo endereço IP, não são verificadas.

## Por que você mesmo adiciona cada computador novo

O computador principal não se conecta sozinho a um computador novo. Um computador que anuncia “Eu pertenço a você” só aparece como um cartão em **Computadores aguardando para serem adicionados** até que você o arraste para a disposição ou escolha **Adicionar** no menu dele. Antes disso, o computador principal não se conecta a ele, não lhe dá lado, não lhe envia entrada de teclado ou de mouse, texto da área de transferência nem avisos de arquivos e não deixa que ele altere a área de transferência do computador principal. Essa é a principal proteção contra um dispositivo que apenas alega pertencer ao computador principal.

Adicionar um computador significa consentir em compartilhar. Um computador que você adiciona é conectado na hora e compartilha texto da área de transferência e arquivos conforme as chaves habituais desde o primeiro momento; o computador principal não espera o cursor entrar nele. Isso é memorizado na configuração do computador principal (`entered = true`). O encaminhamento de teclado e mouse, e o arrastar de arquivos entre Macs, não são afetados.

**Não adicionar**, como **Remover**, é salvo na configuração, então o cartão também fica ausente depois de uma reinicialização. **Procurar** ou voltar a ser o computador principal o traz de volta. A janela do computador principal não dá nenhuma notificação quando não está visível, então um cartão em espera pode passar despercebido. Os passos estão em [Adicionar um computador](/docs/adding-a-computer/).

![A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

## Como um computador decide entrar

- Um computador que já pertence a um computador principal nunca deixa outro computador principal controlá-lo sem a sua resposta nesse computador.
- Um computador que não pertence a nenhum computador principal entra por conta própria somente quando viu exatamente um computador principal desde que o RoamKey iniciou. Ele se lembra de todo computador principal que vê durante uma execução (até 32; acima disso conta como se tivesse visto vários). Depois de ver dois ou mais, ele pergunta, mesmo que só reste um: uma pergunta com **Conectar** e **Não conectar** quando há um computador principal na rede, uma lista para escolher quando há vários.
- Essa memória é apagada quando o RoamKey reinicia. Clicar você mesmo em **Conectar** ou **Reconectar** nunca é bloqueado por ela.

Todas as situações estão listadas em [Quem pode controlar um computador](/docs/who-may-control/).

## Os anúncios não são autenticados

Os anúncios na rede local não são autenticados, então o RoamKey não confia neles às cegas. Se vários anúncios alegam a mesma impressão digital de certificado e discordam entre si, o computador principal trata esse computador como contestado. Enquanto eles não voltarem a concordar, ele não cria uma conexão para esse computador, não o desativa, não muda o endereço dele nem assume uma conexão mais antiga com base nesses anúncios. Um computador só é mostrado como off-line depois que todos os anúncios que alegam a impressão digital dele desaparecem.

Isso protege apenas contra interferências desajeitadas. Um dispositivo que copia exatamente o anúncio de outro computador, ou o retira em nome dele, ainda pode fazê-lo aparecer como off-line, desativado ou inalcançável no computador principal. Ele não consegue tomar o controle de nada assim, porque o computador principal ainda verifica a impressão digital do certificado quando se conecta.

## Conexões de versões anteriores

As conexões que o computador principal criou automaticamente em uma versão que ainda não perguntava sobre computadores novos são tratadas como já permitidas e não perguntam. Elas mantêm a regra mais antiga: esse computador não recebe texto da área de transferência nem arquivos até que você tenha movido o cursor para ele uma vez, com a conexão ativa e o handshake de versão concluído. A primeira passagem para ele abre os dois sentidos, e o computador principal lhe envia uma vez o texto da área de transferência que registrou por último.

Os computadores que você adicionou pelo endereço IP, e as conexões mais antigas que o computador principal assumiu quando o computador se anunciou, não são retidos. O computador principal impõe essa regra; o computador controlado não a verifica.

## Trocar o computador principal

A passagem do papel de computador principal é anunciada pelo antigo computador principal pela conexão criptografada dele, e somente aos computadores que pertencem a ele. Um computador controlado segue apenas um novo computador principal que está na disposição que ele salvou, e não depois que você clicou em **Desconectar**. Os computadores que estavam na disposição transferida contam como adicionados no novo computador principal. Os computadores que aparecem depois ainda precisam ser adicionados, e também todo computador depois de um **Desconectar** seguido de **Usar como computador principal**. Veja [Tornar outro computador o principal](/docs/changing-the-host/).

## Papel de parede e a lista de autorizados

O papel de parede de um computador sai dele em duas formas. As 40 cores médias do anúncio na rede podem ser lidas por qualquer dispositivo da rede local. A versão reduzida nítida (lado maior com 640 pixels) vai apenas pela conexão criptografada ao computador principal ao qual este computador está conectado, e fica na memória. Os detalhes estão em [Organizar os computadores](/docs/arranging-computers/#wallpaper-on-the-tiles).

Remover um computador da lista de autorizados, nas **Configurações** (Conexões de entrada) ou editando o arquivo de configuração, encerra de imediato a conexão aberta desse computador com este e interrompe as transferências de arquivos dele em andamento.

## Riscos conhecidos

A entrada é automática do lado controlado, e a descoberta depende de anúncios que qualquer dispositivo da rede local pode enviar. O RoamKey limita o que um dispositivo assim pode fazer, mas não elimina o risco.

- **Em um computador principal.** Um computador principal ainda acredita em um anúncio que diz “Eu pertenço a você”, então um dispositivo não confiável pode aparecer na seção **Computadores aguardando para serem adicionados**. Enquanto você não o adicionar, ele não recebe nada. O risco que resta é você adicionar um impostor. O nome e o endereço no cartão podem ser forjados: um impostor pode usar o mesmo nome de um dos seus computadores. A impressão digital do certificado não pode ser forjada, mas o cartão não a mostra. Depois de adicionado, o dispositivo é tratado como qualquer computador controlado: ele recebe a entrada do seu teclado e do seu mouse e compartilha a área de transferência e os arquivos na hora, e pode deixar o seu cursor preso nele até que você pressione a combinação de teclas de liberação ou empurre de volta. Adicione apenas computadores que você reconhece.
- **Conexões que pulam esta etapa.** As conexões adicionadas pelo endereço IP em uma versão anterior não aguardam para ser adicionadas. Tampouco uma conexão manual anterior que a descoberta assume na primeira vez que o computador se anuncia, nem uma conexão que o computador principal criou em uma versão que ainda não perguntava sobre computadores novos. Um computador em que este entrou antes como seu computador principal é um caso à parte; veja [Computadores sobre os quais não se pergunta](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Em um computador que não pertence a nenhum computador principal.** Um computador que nunca entrou em um computador principal entra no único que enxerga depois de iniciar. Se o computador principal de um invasor aparecer primeiro, ou se o verdadeiro for impedido de aparecer, esse computador entra no do invasor. Ver dois ou mais computadores principais o faz perguntar, mas isso só protege quando você nota a pergunta. Ative **Perguntar antes de se conectar a um computador principal** (**Configurações**, Conexões de entrada) nesse computador para fechar essa brecha.
- **Em uma rede não confiável**, como uma rede Wi-Fi de convidados ou uma rede pública. As verificações acima reduzem o dano; elas não tornam essas redes seguras. Um dispositivo ainda pode interferir na descoberta, por exemplo fazendo um computador parecer off-line ou inundando a seção **Computadores aguardando para serem adicionados** de cartões. Isso é negação de serviço, não controle. Use o RoamKey apenas em uma rede em que você confia. Onde isso não for possível, ative **Perguntar antes de se conectar a um computador principal**, feche os cartões dos computadores que você não reconhece (**Não adicionar**) e exclua um computador nas **Configurações** (Conexões de saída) se ele foi adicionado por engano.

Excluir não é permanente. Significa que o computador deixa de estar adicionado. O computador principal esquece que você excluiu um computador quando você clica em **Procurar** ou torna este computador o principal de novo; uma reinicialização não o traz de volta. Se até lá esse dispositivo ainda anunciar que pertence a você, ele aparece de novo em **Computadores aguardando para serem adicionados** e precisa ser adicionado outra vez.
