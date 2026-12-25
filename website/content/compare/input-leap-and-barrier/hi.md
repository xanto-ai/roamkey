---
title: RoamKey की Input Leap और Barrier से तुलना
description: Input Leap आर्काइव हो चुका है और Barrier का रखरखाव बंद है। दोनों प्रोग्राम क्या करते हैं, हर बात के स्रोत के साथ, और RoamKey क्या अलग करता है।
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: इस तुलना का शीर्षक, RoamKey के लोगो के बगल में
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier और Input Leap एक ही परिवार के मुफ़्त, ओपन सोर्स प्रोग्राम हैं: Barrier को Synergy 1.9 के कोड से फ़ोर्क किया गया था[^breadme], और Input Leap, Barrier का वह फ़ोर्क है जिसे Barrier सँभालने वालों ने ही बनाया[^ilreadme]। आज RoamKey से मुख्य फ़र्क रखरखाव का है। Input Leap की रिपॉज़िटरी 26 जुलाई 2026 को आर्काइव की गई और अब सिर्फ़ पढ़ी जा सकती है[^ilreadme], और Barrier v2.4.0 के नोट्स कहते हैं कि Barrier का रखरखाव बंद हो चुका है[^b240]। जो लोग इन्हें पहले से चला रहे हैं, या जिनके सिस्टम नए प्रोग्रामों में नहीं आते, उनके लिए दोनों अब भी एक विकल्प हैं। RoamKey उनके लिए है जो आज के Mac, Windows PC और Wayland वाले Linux डेस्कटॉप पर कुछ नया सेट अप कर रहे हैं।

![RoamKey: तीन कंप्यूटर, तीन कीबोर्ड और तीन माउस; दो सेट डेस्क से हट जाते हैं, और तीनों कंप्यूटरों के लिए एक ही काफ़ी है](/media/one-desk.webp)

## आमने-सामने

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| कीमत और लाइसेंस | मुफ़्त। GPL-3.0-or-later। | मुफ़्त और ओपन सोर्स। लाइसेंस फ़ाइल GNU GPL वर्शन 2 है, जिसमें OpenSSL की छूट देने वाला अपवाद है[^illicense]। | मुफ़्त और ओपन सोर्स। लाइसेंस फ़ाइल GNU GPL वर्शन 2 है, OpenSSL अपवाद के साथ[^blicense]। |
| ऑपरेटिंग सिस्टम | Apple silicon पर macOS 15 या उसके बाद के लिए और 64-बिट Windows 10 या उसके बाद के लिए इंस्टॉलर। Linux सोर्स से बनाया जाता है, Wayland डेस्कटॉप के लिए; X11 पर Linux कंप्यूटर को कंट्रोल किया जा सकता है, पर वह दूसरे कंप्यूटरों को कंट्रोल नहीं कर सकता। | Windows 10 और 11; macOS 10.12 और उसके बाद के; Linux; FreeBSD; OpenBSD। 32-बिट Windows नहीं[^ilreadme]। Wayland सपोर्ट v3.0.0 के साथ आया, इस टिप्पणी के साथ कि XWayland ठीक से काम नहीं करेगा[^il300]। | Windows 7, 8, 8.1, 10 और 11; macOS, जहाँ इंटरफ़ेस को 10.12 Sierra या उसके बाद का चाहिए; Linux; FreeBSD; OpenBSD। 32-बिट Windows नहीं। Wayland समर्थित नहीं है: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]। |
| अकाउंट या खास हार्डवेयर | कोई अकाउंट नहीं। मुख्य कंप्यूटर वह है जिससे कीबोर्ड और माउस जुड़े हैं। | सत्यापित नहीं। हमारे पढ़े पन्ने दोनों में से किसी का ज़िक्र नहीं करते। | सत्यापित नहीं। हमारे पढ़े पन्ने दोनों में से किसी का ज़िक्र नहीं करते। |
| क्लिपबोर्ड और फ़ाइलें | सादा टेक्स्ट, हर कॉपी में 100 MiB तक। macOS और Windows पर फ़ाइलें और फ़ोल्डर (Windows पर नया, ज़्यादा परीक्षण चाहिए; Linux पर अभी नहीं)। इमेज और रिच टेक्स्ट सिंक नहीं होते। | क्लिपबोर्ड शेयरिंग समर्थित है, पर अभी Wayland वाले Linux पर नहीं। Linux पर ड्रैग और ड्रॉप काम नहीं करता[^ilreadme]। v3.0.0 ने क्लिपबोर्ड आकार की सीमा जोड़ी और, X11 पर, png, tiff, jpg और webp तस्वीरें कॉपी और पेस्ट करते समय रूपांतरण जोड़ा[^il300]। | क्लिपबोर्ड शेयरिंग समर्थित है। Linux पर ड्रैग और ड्रॉप काम नहीं करता[^breadme]। v2.4.0 ने `--drop-target` जोड़ा, जो "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]। |
| एन्क्रिप्शन | हमेशा चालू: कीबोर्ड और माउस इनपुट के लिए DTLS, फ़ाइलों के लिए TLS। | सत्यापित नहीं। हमारे पढ़े README और रिलीज़ नोट्स यह नहीं बताते कि एन्क्रिप्शन डिफ़ॉल्ट रूप से चालू है या नहीं। | v2.4.0 से कमांड लाइन पर एन्क्रिप्शन डिफ़ॉल्ट है: `--enable-crypto` डिफ़ॉल्ट बन गया और `--disable-crypto` इसे बंद करता है। SSL कनेक्शन SHA256 फ़िंगरप्रिंट से पुष्ट किए जाते हैं। क्लाइंटों की पहचान जाँचना डिफ़ॉल्ट रूप से बंद है[^b240]। |
| सेटअप | हर कंप्यूटर पर RoamKey खोलें और जिस पर कीबोर्ड और माउस हैं उस पर **इसे मुख्य कंप्यूटर बनाएँ** पर क्लिक करें। बाकी अपने आप मिल जाते हैं; हर एक को व्यवस्था में वहाँ खींचें जहाँ वह आपकी डेस्क पर रखा है। | सर्वर पर नई स्क्रीन को ग्रिड पर खींचें; स्क्रीन के नाम ठीक-ठीक मेल खाने चाहिए, बड़े और छोटे अक्षरों समेत। क्लाइंट पर सर्वर का IP पता डालें, या पूछे जाने पर Bonjour या ऑटो कॉन्फ़िगरेशन इस्तेमाल करें। `--config` कॉन्फ़िगरेशन फ़ाइल लोड करता है[^ilreadme]। | वही कदम: सर्वर पर स्क्रीनों को ग्रिड पर खींचना, क्लाइंट पर सर्वर का IP पता या Bonjour ऑटो कॉन्फ़िगरेशन, और कॉन्फ़िगरेशन फ़ाइल के लिए `--config`[^breadme]। |
| रखरखाव | वर्शन 0.19.2, 2026-12-25 को जारी। पहली सार्वजनिक रिलीज़ 0.19.0 थी, जो 2026-12-22 को आई। | रिपॉज़िटरी का पन्ना कहता है: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] नवीनतम रिलीज़ v3.0.3, 2025-06-13 को प्रकाशित[^illatest]। डिफ़ॉल्ट ब्रांच पर आख़िरी कमिट: 2025-11-27[^ilcommits]। | v2.4.0 के नोट्स कहते हैं: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] नवीनतम रिलीज़ v2.4.0, 2021-11-01 को प्रकाशित[^blatest]। डिफ़ॉल्ट ब्रांच पर आख़िरी कमिट: 2022-02-04[^bcommits]। रिपॉज़िटरी खुद आर्काइव नहीं की गई है[^brepo]। |

## जब Input Leap या Barrier बेहतर चुनाव है

- **वे आपके लिए पहले से काम कर रहे हैं।** अगर आपका सेटअप आज चल रहा है, तो बदलने की कोई मजबूरी नहीं। आने वाले सालों के लिए किसी एक पर निर्भर होने से पहले, तालिका में उद्धृत Input Leap की आर्काइव सूचना[^ilreadme] और Barrier का रखरखाव वाला नोट[^b240] पढ़ लें।
- **आपके पास पुराना सिस्टम है।** Barrier में Windows 7, 8 और 8.1 की सूची है[^breadme], और Input Leap में macOS 10.12 और उसके बाद के की[^ilreadme]। RoamKey के इंस्टॉलर के लिए 64-बिट Windows 10 या उसके बाद का, या Apple silicon पर macOS 15 या उसके बाद का चाहिए।
- **आप FreeBSD या OpenBSD इस्तेमाल करते हैं।** दोनों प्रोग्राम इनकी सूची देते हैं[^ilreadme][^breadme]। RoamKey macOS, Windows और Linux को कवर करता है।
- **आप अपनी डिस्ट्रीब्यूशन से पैकेज चाहते हैं।** Barrier का README कई डिस्ट्रीब्यूशन के पैकेजों की सूची की ओर इशारा करता है[^breadme]। RoamKey का अभी Linux के लिए कोई पैकेज नहीं है और इसे सोर्स से बनाया जाता है।
- **आप X11 पर तस्वीरें कॉपी करते हैं।** Input Leap v3.0.0 ने X11 पर क्लिपबोर्ड में png, tiff, jpg और webp तस्वीरों का रूपांतरण जोड़ा[^il300]। RoamKey सादा टेक्स्ट और फ़ाइलें सिंक करता है, इमेज नहीं।

## जब RoamKey बेहतर चुनाव है

- **आप ऐसा प्रोग्राम चाहते हैं जिसकी हाल की रिलीज़ हो।** RoamKey 0.19.2 2026-12-25 को जारी हुआ। Input Leap और Barrier की स्थिति के लिए ऊपर रखरखाव की पंक्ति देखें[^ilreadme][^b240]।
- **आपका Linux डेस्कटॉप Wayland चलाता है।** RoamKey GNOME 45 या उसके बाद के, KDE Plasma 6.1 या उसके बाद के और ज़्यादातर wlroots-आधारित कंपोज़िटर पर Wayland में कंट्रोल कर भी सकता है और हो भी सकता है, और Linux पर क्लिपबोर्ड टेक्स्ट चलता है। Barrier Wayland को सपोर्ट नहीं करता[^breadme], और Input Leap अभी Wayland वाले Linux पर क्लिपबोर्ड शेयर नहीं करता[^ilreadme]।
- **आप स्क्रीन के नाम और पते टाइप नहीं करना चाहते।** RoamKey में मुख्य कंप्यूटर बाकी कंप्यूटरों को लोकल नेटवर्क पर खुद ढूँढ लेता है। नए कंप्यूटर को तब तक कुछ नहीं मिलता जब तक आप उसे व्यवस्था में न खींचें।
- **आप Mac और Windows PC के बीच फ़ाइलें कॉपी करते हैं।** RoamKey macOS और Windows के बीच फ़ाइलें और फ़ोल्डर कॉपी करता है; Windows पर यह नया है और इसे ज़्यादा परीक्षण चाहिए। देखें [फ़ाइलें कॉपी करना](/docs/copying-files/)।
- **आप बिना स्विच के एन्क्रिप्शन चाहते हैं।** RoamKey कीबोर्ड और माउस इनपुट को हमेशा DTLS से और फ़ाइलों को TLS से एन्क्रिप्ट करता है। यह किससे बचाता है, यह [एन्क्रिप्शन](/docs/encryption/) में बताया गया है।

## कैसे बदलें

अगर आप अपने मौजूदा सेटअप के पास रहना चाहते हैं, तो पहले Deskflow देखें: उसका README कहता है कि v1.17.0.96 से Deskflow, Input Leap और Barrier के साथ नेटवर्क पर संगत है[^dreadme]। देखें [RoamKey और Deskflow की तुलना](/compare/deskflow/)।

RoamKey के साथ हर कंप्यूटर पर RoamKey ही चलना चाहिए, इसलिए सारे कंप्यूटर एक साथ बदलते हैं:

1. [डाउनलोड पन्ने](/download/) से हर कंप्यूटर पर RoamKey इंस्टॉल करें।
2. जिस कंप्यूटर पर कीबोर्ड और माउस हैं उस पर **इसे मुख्य कंप्यूटर बनाएँ** पर क्लिक करें, फिर बाकी हर एक को व्यवस्था में खींचें। [शुरू करना](/docs/getting-started/) में ब्योरा है।

स्क्रीन के नामों की ज़रूरत नहीं है: हर कंप्यूटर अपने ही नाम से दिखता है। सारे प्रोग्राम [ओवरव्यू](/compare/software-kvm-overview/) में हैं।

![RoamKey: कैनवास पर अगल-बगल तीन कंप्यूटर, हर एक अपने नाम के साथ, और बीच में मुख्य कंप्यूटर](/media/window-three.en.webp)

[^ilreadme]: Input Leap रिपॉज़िटरी, README और आर्काइव सूचना, <https://github.com/input-leap/input-leap>।
[^illicense]: Input Leap रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/input-leap/input-leap/blob/master/LICENSE>।
[^il300]: Input Leap, v3.0.0 के रिलीज़ नोट्स, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>।
[^illatest]: GitHub इंटरफ़ेस, Input Leap की नवीनतम रिलीज़, <https://api.github.com/repos/input-leap/input-leap/releases/latest>।
[^ilcommits]: GitHub इंटरफ़ेस, Input Leap के कमिट, <https://api.github.com/repos/input-leap/input-leap/commits>।
[^breadme]: Barrier रिपॉज़िटरी, README, <https://github.com/debauchee/barrier>।
[^blicense]: Barrier रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/debauchee/barrier/blob/master/LICENSE>।
[^b240]: Barrier, v2.4.0 के रिलीज़ नोट्स, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>।
[^blatest]: GitHub इंटरफ़ेस, Barrier की नवीनतम रिलीज़, <https://api.github.com/repos/debauchee/barrier/releases/latest>।
[^bcommits]: GitHub इंटरफ़ेस, Barrier के कमिट, <https://api.github.com/repos/debauchee/barrier/commits>।
[^brepo]: GitHub इंटरफ़ेस, Barrier रिपॉज़िटरी, <https://api.github.com/repos/debauchee/barrier>।
[^dreadme]: Deskflow रिपॉज़िटरी, README, <https://github.com/deskflow/deskflow>।
