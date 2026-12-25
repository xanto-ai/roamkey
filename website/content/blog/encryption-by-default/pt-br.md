---
title: "Criptografia por padrão: o que o RoamKey protege e o que não protege"
description: O RoamKey criptografa toda conexão entre os seus computadores. O que isso cobre, o que a entrada automática permite e não permite e quais riscos permanecem.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: O título deste post ao lado do logotipo do RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Um programa que compartilha um teclado leva tudo o que você digita de um computador a outro, inclusive senhas. O RoamKey criptografa todo esse tráfego. A criptografia faz parte da única edição grátis; não é um extra e não custa nada. Este post descreve o que é protegido, como os computadores entram uns nos outros e quais riscos permanecem.

## O que é criptografado

- **A entrada do teclado e do mouse** trafega por DTLS. O RoamKey usa a implementação de DTLS do [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Os arquivos** trafegam por TLS. O texto da área de transferência usa a mesma conexão do teclado e do mouse ou, quando é longo, a mesma dos arquivos.
- **O papel de parede em um bloco.** O computador principal busca uma cópia reduzida do papel de parede de cada computador pela conexão criptografada, e somente de um computador ao qual está conectado.

Cada computador tem o seu próprio certificado, e a impressão digital do certificado é como os computadores se reconhecem.

Um computador que entrou em um computador principal automaticamente é protegido exatamente como um que você configurou à mão. Entrar só decide qual impressão digital é gravada na lista de computadores autorizados. A criptografia é a mesma.

![Teclas digitadas e conteúdo da área de transferência trafegam entre o computador principal e os outros computadores por conexões criptografadas dentro da rede local; nenhuma linha leva à nuvem lá fora](/media/local-only.webp)

## O que é público na sua rede

Antes de dois computadores se conectarem, eles precisam se encontrar. Cada computador se anuncia na rede local, e esses anúncios são públicos e não autenticados. Qualquer dispositivo da mesma rede pode vê-los, e qualquer dispositivo pode enviar um.

Um anúncio contém o nome e os endereços do computador, o sistema e o papel dele, a impressão digital do certificado e 40 cores médias do papel de parede dele, que o computador principal usa para um bloco desfocado. Nada em 40 blocos de cor pode ser lido como texto ou como um rosto, mas outros dispositivos da rede podem vê-los.

## O que a entrada automática permite

O RoamKey se configura sem endereços digitados. Duas regras limitam o que isso permite.

**O computador principal não se conecta sozinho a um computador novo.** Um computador que anuncia pertencer ao seu computador principal só aparece como um cartão em **Computadores aguardando para serem adicionados**. Enquanto você não o arrastar para a disposição, o computador principal não se conecta a ele, não lhe envia entrada de teclado nem de mouse, texto da área de transferência nem avisos de arquivos e não deixa que ele altere a área de transferência do computador principal.

![A janela do computador principal com um computador conectado na área de disposição e, abaixo dela, os cartões de dois novos aguardando para serem adicionados](/media/window-allow.en.webp)

**Um computador controlado entra sozinho em um único caso.** Ele nunca entrou em um computador principal e viu exatamente um computador principal desde que o RoamKey iniciou. Em todos os outros casos, ele pergunta a você ou não faz nada. Um computador que já pertence a um computador principal nunca deixa outro computador principal controlá-lo sem a sua resposta nesse computador. Uma troca de computador principal é tratada à parte: o antigo computador principal a anuncia pela conexão criptografada dele, somente aos computadores que pertencem a ele, e um computador controlado segue apenas um novo computador principal que está na disposição que ele salvou.

Quando o computador principal se conecta a um computador que entrou nele, ele verifica se a impressão digital do certificado é a que esse computador anunciou. Se não for, o computador principal encerra a conexão, o bloco mostra Off-line e um aviso é gravado no log.

## Contra o que ele não protege

- **Adicionar o computador errado.** O nome e o endereço no cartão podem ser forjados. A impressão digital não pode ser forjada, mas o cartão não a mostra. Depois que você o adiciona, esse computador recebe a entrada do seu teclado e do seu mouse e compartilha a área de transferência e os arquivos na hora, e pode deixar o seu cursor preso nele até que você pressione o atalho de liberação ou empurre de volta.
- **Um computador principal falso que aparece primeiro.** Um computador que nunca entrou em um computador principal entra no único que enxerga. Se o computador principal de um invasor aparecer antes do seu, ou o seu for impedido de aparecer, o computador entra no do invasor. Ver dois ou mais computadores principais o faz perguntar, mas isso só protege quando você nota a pergunta.
- **Interferência em uma rede não confiável.** Um dispositivo pode fazer um computador parecer off-line ou encher a seção **Computadores aguardando para serem adicionados** de cartões. Isso é negação de serviço, não controle. As verificações do RoamKey reduzem o dano; elas não tornam essa rede segura.
- **Computadores adicionados pelo endereço IP.** Uma conexão assim não tem impressão digital registrada, então o computador principal não verifica qual computador responde, e ela é estabelecida sem esperar que você adicione o computador.
- **Ataques de tempo.** No momento, não há mitigações contra ataques de canal lateral baseados em tempo.

## O que você pode fazer

- Use o RoamKey apenas em uma rede em que você confia.
- Adicione apenas computadores que você reconhece. Se não tiver certeza, feche o cartão (**Não adicionar**).
- Em um computador que nunca deve entrar sozinho em um computador principal, ative **Perguntar antes de se conectar a um computador principal** nas Configurações, em Conexões de entrada. Todo computador principal novo gera então uma pergunta primeiro.
- Se você adicionou um computador por engano, exclua-o nas Configurações, em Conexões de saída. Excluir não é permanente: se esse dispositivo ainda anuncia que pertence a você, ele aparece de novo em **Computadores aguardando para serem adicionados** quando você clica em **Procurar** ou torna este computador o principal de novo, e precisa ser adicionado outra vez. Uma reinicialização não o traz de volta. Em um computador controlado, remover um computador principal da lista de computadores autorizados encerra a conexão dele na hora.

As regras completas estão na documentação: [Criptografia](/docs/encryption/) e [Quem pode controlar um computador](/docs/who-may-control/). Respostas curtas às dúvidas comuns estão nas [perguntas frequentes](/faq/).
