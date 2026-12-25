---
title: "Apresentamos o RoamKey: um teclado e um mouse para todos os seus computadores"
description: O que o RoamKey faz, de onde ele vem, o que contém hoje e o que ainda não existe. A primeira versão pública, a 0.19.0, saiu em dezembro de 2026.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título deste post ao lado do logotipo do RoamKey
topic: t007
related: [changelog/0-19-2, docs/getting-started, compare/software-kvm-overview]
---

O RoamKey 0.19.0 foi lançado em 22/12/2026. É a primeira versão pública. Este post diz o que é o RoamKey, de onde ele vem, o que contém e o que ainda falta. As listas são mantidas em dia: elas descrevem o RoamKey como ele é hoje, não apenas a primeira versão.

## O que é o RoamKey

O RoamKey é um KVM por software. Ele compartilha um teclado e um mouse entre os computadores da sua mesa pela rede local. Você empurra o cursor além da borda de uma tela, e ele continua no computador seguinte. O teclado o acompanha, e o texto da área de transferência e os arquivos também.

Ele é para quem trabalha em uma mesa com dois ou mais computadores, por exemplo um Mac e um PC com Windows. Se o termo é novo para você, leia [O que é um KVM por software?](/guides/what-is-a-software-kvm/).

![Um cursor sai do Mac do meio, entra no computador Windows à direita, onde um texto é digitado, e depois segue até o MacBook à esquerda, tudo com um só teclado e um só mouse](/media/hero.en.webp)

## Grátis, e tudo incluído

O RoamKey é software livre sob a Licença Pública Geral GNU, versão 3 ou posterior (GPL-3.0-or-later). Há uma única edição. Ela não tem nível pago, nem limite de computadores, nem conta, nem chave de licença. A criptografia, a sincronização da área de transferência e a cópia de arquivos fazem parte dela.

## De onde ele vem

O RoamKey é uma versão modificada do [Mousehop](https://github.com/jondkinney/mousehop), de Jon Kinney e colaboradores, que é um fork do [lan-mouse](https://github.com/feschber/lan-mouse), de Ferdinand Schober e colaboradores. O RoamKey existe graças ao trabalho deles. Ele é modificado desde dezembro de 2026, e o histórico de commits preserva todos os commits e autores originais. O RoamKey não é afiliado a nenhum dos dois projetos nem endossado por eles, e não consegue se conectar a eles.

Se você já usou o Mousehop, o RoamKey copia as configurações e o certificado dele na primeira vez que inicia, então as suas conexões continuam funcionando.

## O que o RoamKey contém

- **Uma configuração sem endereços.** Clique em **Usar como computador principal** no computador com o teclado e o mouse. Ele encontra os outros na rede local, e você arrasta cada um que reconhecer para a disposição. Veja [Primeiros passos](/docs/getting-started/).
- **Uma disposição como a sua mesa.** Cada computador é um bloco em uma área de disposição. Arraste os blocos para qualquer lado ou para o meio de dois outros; o cursor pode atravessar vários computadores em sequência. Cada bloco mostra o papel de parede real do computador dele.
- **Um computador principal que você pode trocar.** Clique em **Tornar este computador o principal** em outro computador, e ele assume com a mesma disposição.
- **Texto da área de transferência.** Copie em um computador e cole em outro, como texto simples de até 100 MiB por cópia. Copiar textos longos é novo e, até agora, só foi testado no macOS.
- **Arquivos no macOS e no Windows.** Copie arquivos ou pastas, passe para o outro computador e cole. Eles são enviados quando você cola. Um Mac os recebe em segundo plano, e uma pequena janela mostra o andamento.
- **Criptografia.** A entrada do teclado e do mouse trafega por DTLS e os arquivos por TLS. Veja [Criptografia por padrão](/blog/encryption-by-default/).
- **18 idiomas.** A interface inteira. Veja [O RoamKey em 18 idiomas](/blog/eighteen-languages/).
- **Instaladores assinados.** Para macOS em Apple silicon, macOS 15 ou posterior, e para Windows 10 ou posterior de 64 bits. O app do macOS é notarizado pela Apple. No Linux, o RoamKey é compilado a partir do código-fonte.

![Clicar em “Usar como computador principal” e depois arrastar os cartões de dois computadores para a disposição, onde eles viram blocos conectados](/media/setup.en.webp)

O que mudou desde a primeira versão está nas [páginas do registro de alterações](/changelog/).

## O que ainda não existe

- **Pacotes para Linux.** Não há pacote para Linux nem instalador para Macs Intel. Os dois são compilados a partir do código-fonte.
- **Arquivos no Linux.** Copiar e arrastar arquivos ainda não é suportado no Linux, e copiar arquivos de e para o Windows é novo e precisa de mais testes.
- **Um computador principal Linux sob X11.** Sob X11, um computador Linux pode ser controlado, mas não pode controlar outros computadores. Organizar vários computadores não foi testado no Linux.
- **Mais que texto simples na área de transferência.** Imagens e texto formatado não são sincronizados.
- **Atualizações automáticas.** O RoamKey não se atualiza sozinho. As versões novas são instaladas à mão.
- **Celulares e tablets.** Não há versão para celulares nem tablets.
- **Uso fora da rede local.** O RoamKey funciona apenas na rede local.

Um problema conhecido: no Windows, um comando enviado com `roamkey cli` pode se perder.

## Experimente

[Baixe o RoamKey](/download/), instale-o em dois computadores e empurre o cursor para o outro lado. Use-o apenas em uma rede em que você confia e adicione apenas computadores que você reconhece. Se algo não funcionar, [abra uma issue no GitHub](https://github.com/xanto-ai/roamkey/issues). Os relatos de desktops Windows e Linux são os que mais ajudam agora.
