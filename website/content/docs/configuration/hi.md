---
title: "RoamKey की कॉन्फ़िगरेशन फ़ाइल: config.toml की व्याख्या"
description: config.toml कहाँ है, कॉपी करने लायक उदाहरण, शेयरिंग के चार स्विच, Command को Control बनाना, मॉडिफ़ायर कुंजी से पार जाना, और कनेक्शन के पते।
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: कॉन्फ़िगरेशन फ़ाइल वाले इस पन्ने का शीर्षक, गहरी पृष्ठभूमि पर RoamKey के लोगो के बगल में
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey शुरू होते समय फ़ाइल `$XDG_CONFIG_HOME/roamkey/config.toml` पढ़ता है और उसमें दिए कंप्यूटर लोड करता है। `$XDG_CONFIG_HOME` का डिफ़ॉल्ट `~/.config/` है; Windows पर सेटिंग्स `%LOCALAPPDATA%\RoamKey\` में रहती हैं। फ़ाइल बनाने के लिए नीचे का उदाहरण कॉपी करें। कनेक्शन के विकल्प सेटिंग्स विंडो में भी तय किए जा सकते हैं।

## उदाहरण कॉन्फ़िगरेशन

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

`position` का मान `left`, `right`, `top` या `bottom` हो सकता है।

![config.toml में position बताता है कि कंप्यूटर मुख्य कंप्यूटर के किस तरफ़ है: right की जगह left होने पर उसकी टाइल दूसरी तरफ़ होती है](/media/config-file.webp)

`release_bind` में कुंजियों के नाम वैसे ही हैं जैसे [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs) में दिए गए हैं। ये नाम बदल सकते हैं।

## वे कुंजियाँ जो RoamKey खुद लिखता है

कैनवास पर बनाई गई व्यवस्था `[arrangement]` तालिका में सहेजी जाती है, जिसमें हर कंप्यूटर के लिए एक `[[arrangement.cell]]` होता है (`fp`, `x`, `y`, `name`, `os`)। मुख्य कंप्यूटर `x = 0, y = 0` पर होता है। व्यवस्था बदलने पर RoamKey हर बार यह तालिका दोबारा लिखता है, और हर कंप्यूटर इसका अपना संस्करण रखता है, जिसे मुख्य कंप्यूटर ताज़ा करता रहता है। RoamKey चलते समय इसे न बदलें: ऐसा बदलाव लागू नहीं होता और मिटा दिया जाता है।

मुख्य कंप्यूटर और जुड़ने की सुविधाएँ इस्तेमाल करने पर RoamKey कुछ कुंजियाँ भी अपने आप लिखता है:

- सबसे ऊपरी स्तर पर: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` और `[arrangement]` तालिका;
- उसके बनाए कनेक्शनों पर: `fingerprint`, `managed`, `entered` और `cell`।

इन्हें आम तौर पर हाथ से नहीं लिखना पड़ता। इनका ब्योरा [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys) में है।

## शेयरिंग के डिफ़ॉल्ट

हर कनेक्शन में शेयरिंग के चार स्विच होते हैं। क्लिपबोर्ड टेक्स्ट और फ़ाइलें अलग-अलग हैं: हर दिशा का, हर कंप्यूटर के लिए, अपना स्विच है।

| कुंजी | कहाँ | मतलब |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | आप यहाँ जो टेक्स्ट कॉपी करते हैं वह उस कंप्यूटर तक जाता है |
| `clipboard_receive` | `[[clients]]` | उस कंप्यूटर पर कॉपी किया टेक्स्ट यहाँ लागू होता है |
| `file_send` | `[[clients]]` | आप यहाँ जो फ़ाइलें कॉपी करते या खींचते हैं वे उस कंप्यूटर तक जा सकती हैं |
| `file_receive` | `[[clients]]` | उस कंप्यूटर पर कॉपी की या खींची गई फ़ाइलें यहाँ आ सकती हैं |

यही चार कुंजियाँ हर `[authorized_fingerprints."<fingerprint>"]` एंट्री पर भी होती हैं। वहाँ `*_send` का मतलब है "उस कंप्यूटर को, उसके अंदर आते कनेक्शन से" और `*_receive` का मतलब है "उस कंप्यूटर से"। दोनों सिरे मिलकर कैसे काम करते हैं, यह [क्लिपबोर्ड सिंक कैसे काम करता है](/docs/clipboard-sync/) में बताया गया है।

- **नए कनेक्शन।** जो कनेक्शन आप जोड़ते हैं और जिस कंप्यूटर को अधिकृत करते हैं, वह चारों स्विच चालू लेकर शुरू होता है। सेटिंग्स विंडो में ये **उस कंप्यूटर के साथ क्लिपबोर्ड शेयर करें**, **उस कंप्यूटर का क्लिपबोर्ड स्वीकार करें**, **फ़ाइलें भेजें** और **फ़ाइलें रिसीव करें** के रूप में दिखते हैं। जो कंप्यूटर पहले से अधिकृत है, उसे फिर अधिकृत करने से सिर्फ़ उसका नाम अपडेट होता है; उसके स्विच अपने मान रखते हैं।
- **मौजूदा एंट्री।** एंट्री के जो मान `config.toml` में हैं, वे वैसे ही रहते हैं।
- **हाथ से लिखी फ़ाइलें।** क्लिपबोर्ड की कोई कुंजी न हो तो उसे बंद माना जाता है। फ़ाइल की कोई कुंजी न हो तो वह उसी एंट्री की क्लिपबोर्ड कुंजी का अनुसरण करती है: `file_send` का `clipboard_send` और `file_receive` का `clipboard_receive`। RoamKey जब पहली बार फ़ाइल सहेजता है तो दोनों फ़ाइल कुंजियाँ साफ़-साफ़ लिख देता है, true या false, इसलिए उसके बाद फ़ाइल की कुंजियाँ स्वतंत्र हो जाती हैं। `authorized_fingerprints` के छोटे रूप `"<fingerprint>" = "name"` में हर स्विच बंद होता है।

स्विच बंद करना तुरंत लागू होता है और रीस्टार्ट के बाद भी बना रहता है।

![सेटिंग्स विंडो में किसी कनेक्शन के चार शेयरिंग स्विच: दो क्लिपबोर्ड के लिए और दो फ़ाइलों के लिए, सभी चालू](/media/window-sharing.en.webp)

## Mac पर Command को Control बनाना

Mac पर, बाहर जाने वाले हर क्लाइंट के लिए एक वैकल्पिक स्विच **Command को Control की तरह इस्तेमाल करें** होता है। यह डिफ़ॉल्ट रूप से बंद है। यह तब काम का है जब दूसरा कंप्यूटर Windows या Linux चलाता हो: Command+C, V, A और Z वहाँ Ctrl+C, V, A और Z बनकर पहुँचते हैं।

यह एकतरफ़ा उपनाम है, अदला-बदली नहीं। असली Control कुंजी पहले की तरह Control ही रहती है, जबकि उस क्लाइंट के लिए Command अब दूसरे कंप्यूटर की Super या Windows कुंजी का काम नहीं करती। फ़ाइल में `[[clients]]` एंट्री पर `command_as_ctrl = true` सेट करें। भेजने वाला कंप्यूटर macOS न चलाता हो, तो यह कुंजी अनदेखी कर दी जाती है।

## पार जाने के लिए मॉडिफ़ायर ज़रूरी करें

बाहर जाने वाले हर क्लाइंट के लिए एक वैकल्पिक स्विच **पार जाने के लिए मॉडिफ़ायर बटन ज़रूरी** होता है। यह चालू हो तो उस क्लाइंट के किनारे की ओर जाने पर तब तक कुछ नहीं होता जब तक चुनी हुई मॉडिफ़ायर कुंजी दबी न हो। कुंजी दबी हो तो पार जाना ठीक अपने आप पार जाने जैसा ही होता है। बाईं या दाईं, दोनों में से कोई भी कुंजी चलती है।

सेटिंग्स विंडो में Control, Alt / Option, Shift या Super / Command / Windows चुनें। फ़ाइल में `[[clients]]` एंट्री की सेटिंग्स `require_crossing_modifier = true` और `crossing_modifier = "control"`, `"alt"`, `"shift"` या `"super"` हैं। डिफ़ॉल्ट बंद है, इसलिए मौजूदा क्लाइंट अपने आप पार जाना ही रखते हैं।

जिन बैकएंड में किनारे पर दबी मॉडिफ़ायर कुंजियाँ पता चलती हैं, उनमें RoamKey पॉइंटर को लॉक या छिपाने से पहले यह जाँचता है। तब रोका गया पार जाना बिना छोटे-से ग्रैब और रिलीज़ के लोकल स्क्रीन के किनारे पर ही रुक जाता है। स्विच बंद होने पर यह जाँच पूरी तरह छोड़ दी जाती है।

## एक से ज़्यादा पते वाले कंप्यूटर

एक से ज़्यादा पते वाला कंप्यूटर, उदाहरण के लिए ऐसा लैपटॉप जो एक साथ तार से और Wi-Fi पर जुड़ा हो, हर इंटरफ़ेस का पता mDNS पर बताता है। RoamKey बिना किसी सेटिंग्स के उन सबको खोज लेता है। उनकी दौड़ कराकर जो पहले कनेक्ट हो उसे इस्तेमाल करना धीमे Wi-Fi रास्ते पर पहुँचा सकता है, इसलिए आप चुन सकते हैं।

सेटिंग्स विंडो का **कनेक्शन का पता** ड्रॉपडाउन हर उम्मीदवार को उसके IP पते, इंटरफ़ेस के प्रकार (वायर्ड या Wi-Fi) और देरी के साथ दिखाता है। इंटरफ़ेस का प्रकार वह कंप्यूटर खुद बताता है; देरी बैकग्राउंड की हल्की जाँच से आती है। ड्रॉपडाउन में ये विकल्प हैं:

- **ऑटोमैटिक**: सभी उम्मीदवारों की दौड़ कराता है, और mDNS पर बताए गए मुख्य इंटरफ़ेस को तरजीह देता है। यह अपने आप कभी नहीं बदलता।
- **सबसे तेज़** (डिफ़ॉल्ट): पहुँच में आने वाले सबसे कम देरी वाले उम्मीदवार को चुनता है और उसी पर टिका रहता है। यह तभी बदलता है जब चालू रास्ता टूट जाए या कोई दूसरा काफ़ी देर तक बहुत तेज़ रहे। बदलने का मतलब दोबारा कनेक्ट होना है, और दोबारा कनेक्ट होने पर पॉइंटर इस कंप्यूटर पर वापस आ जाता है। इसलिए RoamKey पॉइंटर के उस कंप्यूटर में आख़िरी बार जाने के बाद एक घंटे तक रुका रहता है (जब तक कनेक्शन वैसे भी बदल न जाए), और हर कंप्यूटर के लिए पाँच मिनट में ज़्यादा से ज़्यादा एक बार बदलता है। यह मोड बिना किसी कॉन्फ़िगरेशन के किसी भी नेटवर्क पर काम करता है।
- **कोई खास पता**: कनेक्शन को सिर्फ़ मौजूदा नेटवर्क पर उसी IP पते से बाँध देता है। यह बँधा रहता है (चुपचाप कोई दूसरा रास्ता नहीं लिया जाता)। यह नेटवर्क के फ़िंगरप्रिंट (डिफ़ॉल्ट गेटवे के MAC पते) से जुड़ा होता है, इसलिए घर पर तय किया गया पता किसी दूसरे नेटवर्क पर कनेक्शन नहीं तोड़ता। वहाँ RoamKey बुनियादी `mode` पर लौट आता है।

`mode` `[[clients]]` एंट्री में रखा जाता है। हर नेटवर्क के बँधे पते `network_locks` तालिका में रखे जाते हैं, जिसकी कुंजी नेटवर्क का फ़िंगरप्रिंट होता है, और उसमें सिर्फ़ संख्या वाले IP पते होते हैं। खोजे गए पते, देरी और इंटरफ़ेस के लेबल चालू हालत हैं और रखे नहीं जाते।
