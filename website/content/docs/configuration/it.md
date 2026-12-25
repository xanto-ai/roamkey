---
title: "Il file di configurazione di RoamKey: config.toml spiegato"
description: Dove si trova config.toml, un esempio da copiare, i quattro interruttori di condivisione, Comando come Control, il passaggio con un tasto modificatore e gli indirizzi di connessione.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Il titolo di questa pagina sul file di configurazione, accanto al logo di RoamKey su sfondo scuro
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey legge il file `$XDG_CONFIG_HOME/roamkey/config.toml` all’avvio e carica i computer elencati. `$XDG_CONFIG_HOME` è per impostazione predefinita `~/.config/`; su Windows le impostazioni sono in `%LOCALAPPDATA%\RoamKey\`. Per creare il file, copia l’esempio qui sotto. Le opzioni di una connessione si possono impostare anche nella finestra delle impostazioni.

## Configurazione di esempio

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` può essere `left`, `right`, `top` o `bottom`.

![In config.toml, position indica da quale lato del computer principale si trova un computer: con left al posto di right, il suo riquadro è dall’altra parte](/media/config-file.webp)

I simboli dei tasti in `release_bind` hanno i nomi usati in [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Questi nomi sono destinati a cambiare.

## Chiavi che RoamKey scrive da solo

La disposizione creata nell’area di disposizione viene salvata in una tabella `[arrangement]` con un `[[arrangement.cell]]` per computer (`fp`, `x`, `y`, `name`, `os`). Il computer principale è in `x = 0, y = 0`. RoamKey riscrive la tabella ogni volta che la disposizione cambia, e ogni computer ne conserva la propria versione, che il computer principale aggiorna. Non modificarla mentre RoamKey è in esecuzione: una modifica del genere non ha effetto e viene sovrascritta.

RoamKey scrive da solo anche alcune chiavi quando usi le funzioni del computer principale e dell’unione:

- al livello superiore: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` e la tabella `[arrangement]`;
- sulle connessioni che ha creato: `fingerprint`, `managed`, `entered` e `cell`.

Di norma non le scrivi a mano. Sono descritte in [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys).

## Impostazioni di condivisione predefinite

Ogni connessione ha quattro interruttori di condivisione. Il testo degli appunti e i file sono separati: ogni direzione ha il proprio interruttore, per ogni computer.

| Chiave | Dove | Significato |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | il testo che copi qui va a questo computer |
| `clipboard_receive` | `[[clients]]` | il testo copiato su questo computer viene applicato qui |
| `file_send` | `[[clients]]` | i file che copi o trascini qui possono andare a questo computer |
| `file_receive` | `[[clients]]` | i file copiati o trascinati su questo computer possono arrivare qui |

Le stesse quattro chiavi esistono in ogni voce `[authorized_fingerprints."<fingerprint>"]`. Lì, `*_send` significa “a quell’altro computer tramite la sua connessione in entrata” e `*_receive` significa “da quell’altro computer”. Come collaborano le due estremità è descritto in [Come funziona la sincronizzazione degli appunti](/docs/clipboard-sync/).

- **Nuove connessioni.** Una connessione che aggiungi, e un computer che autorizzi, iniziano con tutti e quattro gli interruttori attivi. La finestra delle impostazioni li mostra come **Condividi gli appunti con l’altro computer**, **Accetta gli appunti dall’altro computer**, **Invia file** e **Ricevi file**. Autorizzare un computer già autorizzato ne aggiorna solo il nome; i suoi interruttori mantengono i loro valori.
- **Voci esistenti.** Una voce mantiene i valori che ha in `config.toml`.
- **File scritti a mano.** Una chiave degli appunti mancante conta come disattivata. Una chiave dei file mancante segue la chiave degli appunti della stessa voce: `file_send` segue `clipboard_send` e `file_receive` segue `clipboard_receive`. La prima volta che RoamKey salva il file scrive esplicitamente entrambe le chiavi dei file, true o false, quindi da quel momento le chiavi dei file sono indipendenti. La forma breve `"<fingerprint>" = "name"` di `authorized_fingerprints` ha ogni interruttore disattivato.

Disattivare un interruttore ha effetto subito e viene mantenuto dopo i riavvii.

![I quattro interruttori di condivisione di una connessione nella finestra “Impostazioni”: due per gli appunti e due per i file, tutti attivati](/media/window-sharing.en.webp)

## Comando come Control su un Mac

Su un Mac, ogni client in uscita ha un interruttore facoltativo **Usa Comando come Control**. È disattivato per impostazione predefinita. È utile quando l’altro computer usa Windows o Linux: Comando+C, V, A e Z arrivano lì come Ctrl+C, V, A e Z.

È un alias a senso unico, non uno scambio. Il tasto Control fisico continua ad agire come Control, mentre Comando non agisce più come tasto Super o Windows dell’altro computer per quel client. Nel file, imposta `command_as_ctrl = true` nella voce `[[clients]]`. La chiave viene ignorata quando il computer che invia non usa macOS.

## Richiedere un tasto modificatore per passare

Ogni client in uscita ha un interruttore facoltativo **Richiedi un tasto modificatore per passare**. Quando è attivo, spostarsi verso il bordo di quel client non fa nulla a meno che il tasto modificatore scelto non sia premuto. Con il tasto premuto, il passaggio si comporta esattamente come il passaggio automatico. Funziona sia il tasto sinistro sia quello destro.

Scegli Control, Alt/Opzione, Maiusc o Super/Comando/Windows nella finestra delle impostazioni. Nel file, le impostazioni nella voce `[[clients]]` sono `require_crossing_modifier = true` e `crossing_modifier = "control"`, `"alt"`, `"shift"` o `"super"`. Il valore predefinito è disattivato, quindi i client esistenti mantengono il passaggio automatico.

Sui backend che segnalano quali tasti modificatori sono premuti al bordo, RoamKey controlla questo prima di bloccare o nascondere il puntatore. Un passaggio bloccato resta quindi sul bordo dello schermo locale senza una breve cattura e un rilascio. Questo controllo viene saltato del tutto finché l’interruttore è disattivato.

## Computer con più di un indirizzo

Un computer con più di un indirizzo, per esempio un portatile collegato via cavo e al Wi-Fi nello stesso momento, annuncia tramite mDNS l’indirizzo di ogni interfaccia. RoamKey li rileva tutti senza nessuna impostazione. Metterli in gara e usare quello che si connette per primo può portare su un percorso Wi-Fi lento, quindi puoi scegliere.

Il menu a discesa **Indirizzo di connessione** nella finestra delle impostazioni elenca ogni candidato con il suo indirizzo IP, il tipo di interfaccia (Via cavo o Wi-Fi) e la sua latenza. Il tipo di interfaccia è annunciato dall’altro computer; la latenza deriva da una leggera misurazione in background. Il menu offre:

- **Automatico**: mette in gara tutti i candidati, con preferenza per l’interfaccia primaria annunciata tramite mDNS. Non cambia mai da solo.
- **Più veloce** (il valore predefinito): preferisce il candidato raggiungibile con la latenza più bassa e vi resta. Cambia solo quando il percorso attivo cade o un altro è molto più veloce per un tempo prolungato. Cambiare significa riconnettersi, e una riconnessione riporta il puntatore su questo computer. RoamKey quindi attende un’ora dall’ultima volta in cui il puntatore è entrato in quell’altro computer (finché la connessione non viene comunque sostituita) e cambia al massimo una volta ogni cinque minuti per computer. Questa modalità funziona su qualsiasi rete senza configurazione.
- **Un indirizzo specifico**: fissa la connessione a quell’indirizzo IP solo sulla rete attuale. Il vincolo resta (non c’è un passaggio silenzioso a un altro indirizzo). È legato a un’impronta della rete (l’indirizzo MAC del gateway predefinito), quindi un vincolo impostato a casa non rompe la connessione su un’altra rete. Lì RoamKey ripiega sul `mode` di base.

`mode` è memorizzato nella voce `[[clients]]`. I vincoli per rete sono memorizzati in una tabella `network_locks`, indicizzata dall’impronta della rete, con soli indirizzi IP numerici. Gli indirizzi rilevati, la latenza e le etichette delle interfacce sono stato in tempo reale e non vengono memorizzati.
