---
title: Cos’è un KVM software e in cosa si differenzia da uno switch KVM?
description: Un KVM software condivide una tastiera e un mouse tra i computer sulla rete locale. In cosa si differenzia da uno switch KVM hardware e cosa non può fare.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa guida accanto al logo di RoamKey
topic: t001
product: 0.19.2
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Un KVM software è un programma che permette a una tastiera e a un mouse di funzionare su più computer sulla rete locale. Ogni computer mantiene il proprio schermo, e il puntatore passa dall’uno all’altro al bordo dello schermo. Uno switch KVM hardware è una scatola con dei cavi che commuta insieme tastiera, mouse e monitor.

## Cosa significano le lettere

KVM sta per keyboard, video and mouse (tastiera, video e mouse). Uno switch KVM hardware è di solito una scatola sulla scrivania. Vi si collegano una tastiera, un mouse e un monitor, e dei cavi vanno dalla scatola a ogni computer. Un pulsante sulla scatola, o una combinazione di tasti, sceglie il computer a cui tutti e tre sono collegati in quel momento. I computer non sanno l’uno dell’altro e di solito non occorre installare nessun programma su di essi.

![Con uno switch KVM, la pressione di un pulsante porta l’altro computer sullo schermo condiviso; con un KVM software entrambi i computer mantengono il proprio schermo e il puntatore attraversa il bordo tra i due](/media/switch-box.webp)

Un KVM software prende in prestito il nome ma gestisce solo due delle tre lettere. Condivide la tastiera e il mouse. Non trasporta il segnale video.

## Come funziona un KVM software

RoamKey è un KVM software, quindi qui serve da esempio.

1. RoamKey è installato e aperto su ogni computer.
2. Un computer è il computer principale: quello a cui sono collegati la tastiera e il mouse.
3. Il computer principale legge ciò che digiti e come muovi il mouse. Mentre il puntatore è su un altro computer, il computer principale invia questi input a quel computer sulla rete locale, e RoamKey lì li riproduce.
4. Dici al computer principale dove si trovano i computer sulla tua scrivania disponendo dei riquadri nella sua finestra. Dove due riquadri condividono un bordo, il puntatore passa da uno schermo all’altro.

![Un puntatore esce dal Mac al centro, entra nel computer Windows a destra dove viene digitato del testo, poi prosegue fino al MacBook a sinistra, tutto con una sola tastiera e un solo mouse](/media/hero.en.webp)

Non si commuta nulla. Tutti gli schermi restano accesi, e la tastiera segue il puntatore. I passi sono in [Per iniziare](/docs/getting-started/).

## Le differenze a confronto

| | Switch KVM hardware | KVM software come RoamKey |
| --- | --- | --- |
| Cosa serve | Una scatola e un set di cavi per ogni computer | Il programma su ogni computer e una rete locale |
| Schermi | Di solito un monitor mostra un computer alla volta | Ogni computer ha il proprio schermo e tutti sono visibili insieme |
| Cambiare computer | Premere un pulsante o una combinazione di tasti | Spostare il puntatore oltre il bordo dello schermo |
| Testo e file | Di solito non vengono passati tra i computer | Il testo degli appunti è condiviso; i file si possono copiare tra macOS e Windows |
| Prima che il sistema sia avviato | Di solito funziona, perché il computer vede una normale tastiera | Non funziona, perché il programma non è ancora in esecuzione |
| Rete | Di solito non serve | Tutti i computer devono essere sulla stessa rete locale |

## Cosa non può fare un KVM software

- **Non commuta il video.** Ogni computer ha bisogno del proprio schermo. Se vuoi un monitor per due computer, deve pensarci uno switch hardware, o il pulsante di ingresso del monitor.
- **Ogni computer deve essere in funzione.** RoamKey si avvia quando accedi al computer. Mentre un computer si avvia, nella configurazione del firmware o prima che qualcuno abbia effettuato l’accesso dopo un riavvio, RoamKey non è in esecuzione lì. Per questi momenti serve una tastiera collegata a quel computer.
- **Ha bisogno della rete.** I computer devono essere sulla stessa rete locale. RoamKey non funziona attraverso internet e non c’è nessun server in mezzo. Quanto sia reattivo il puntatore dipende dalla tua rete.
- **Dipende dal computer principale.** Se il computer principale viene chiuso o va in stop, gli altri computer mostrano **Il computer principale è offline** e si riprendono da soli quando torna. La tastiera e il mouse di ogni computer continuano a funzionare su quel computer.
- **Supporta alcuni sistemi, non tutti.** RoamKey funziona su macOS, Windows e Linux, con dei limiti su Linux. La tabella è in [Supporto dei sistemi operativi](/docs/os-support/). Uno switch hardware di solito non dipende dal sistema che usa un computer.

## Cosa aggiunge un KVM software

Poiché i computer comunicano tra loro, un KVM software può fare cose che una scatola con dei cavi di solito non può.

- Il testo che copi su un computer si può incollare su un altro. In RoamKey è testo semplice, fino a 100 MiB per copia. Vedi [Sincronizzazione degli appunti](/docs/clipboard-sync/).
- File e cartelle si possono copiare su un computer e incollare su un altro. In RoamKey funziona su macOS e Windows; Linux non lo supporta ancora. Vedi [Copiare i file](/docs/copying-files/).
- La disposizione segue la tua scrivania: un numero qualsiasi di computer, su qualsiasi lato. Vedi [Disporre i computer](/docs/arranging-computers/).
- RoamKey è gratuito e open source, e la connessione tra i computer è cifrata.

## Quale scegliere

Scegli uno switch KVM hardware quando i computer condividono un solo monitor, quando ti serve la tastiera prima che il sistema sia avviato, oppure quando i computer potrebbero non essere sulla stessa rete o potrebbero non poter avere programmi aggiuntivi installati.

Scegli un KVM software quando ogni computer ha il proprio schermo, per esempio un computer fisso accanto a un portatile, e vuoi una sola tastiera e un solo mouse, appunti condivisi e nessun cavo in più.

## Prossimi passi

- [Scarica RoamKey](/download/) e segui [Per iniziare](/docs/getting-started/).
- Per un Mac e un computer Windows, vedi [la guida passo dopo passo](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Esistono diversi KVM software. [La panoramica](/compare/software-kvm-overview/) li mette a confronto, con una fonte per ogni fatto.
