---
title: Mac और Windows PC के बीच चलने वाले मुफ़्त सॉफ़्टवेयर KVM
description: कौन-से मुफ़्त प्रोग्राम एक कीबोर्ड और माउस को Mac और Windows PC के बीच साझा करते हैं, हर एक क्या कॉपी करता और एन्क्रिप्ट करता है, और कौन-से नाम सूची से बाहर हो जाते हैं; स्रोतों के साथ।
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: इस तुलना का शीर्षक, RoamKey लोगो के बगल में
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] और Lan Mouse[^lmreadme] मुफ़्त और ओपन सोर्स हैं, और macOS तथा Windows दोनों पर चलते हैं। ShareMouse का भी इस जोड़ी के लिए एक Free एडिशन है, निजी इस्तेमाल के लिए, बिना साझा क्लिपबोर्ड के[^smshop]। RoamKey दोनों कंप्यूटरों के बीच सादा टेक्स्ट और फ़ाइलें कॉपी करता है; उसके Mac इंस्टॉलर को Apple silicon और macOS 15 या उसके बाद का चाहिए। Deskflow क्लिपबोर्ड भी साझा करता है और Intel वाले Mac भी सपोर्ट करता है[^dreadme]। Lan Mouse क्लिपबोर्ड अभी साझा नहीं करता[^lmreadme]।

![RoamKey: पॉइंटर Mac से Windows कंप्यूटर पर जाता है, वहाँ उसी कीबोर्ड से टेक्स्ट टाइप किया जाता है, और पॉइंटर वापस आ जाता है](/media/mac-windows.webp)

## इस जोड़ी के लिए मुफ़्त प्रोग्राम

तालिका सिर्फ़ वही देखती है जो एक ही मेज़ पर एक Mac और एक Windows PC के साथ मायने रखता है। “सत्यापित नहीं” का मतलब है कि 2026-12-24 को हमने जो पन्ने पढ़े, उनमें इस सवाल का जवाब नहीं था।

| प्रोग्राम | मुफ़्त का मतलब | Mac पर | PC पर | कॉपी और पेस्ट | एन्क्रिप्शन |
| --- | --- | --- | --- | --- | --- |
| RoamKey | सब कुछ, GPL-3.0-or-later के तहत, घर पर और काम पर | Apple silicon पर macOS 15 या नया; साइन किया हुआ और नोटराइज़ इंस्टॉलर | 64-बिट Windows 10 या नया; साइन किया हुआ इंस्टॉलर | हर कॉपी में 100 MiB तक सादा टेक्स्ट, और फ़ाइलें; इमेज नहीं | हमेशा चालू[^rk] |
| [Deskflow](/compare/deskflow/) | सब कुछ, OpenSSL अपवाद के साथ GPL-2.0 के तहत[^dreadme] | Apple silicon पर macOS 13 या ऊपर, Intel पर macOS 12 या ऊपर; ऐप नोटराइज़ नहीं है[^dreadme] | Windows 10 v1809 या ऊपर, साथ में Visual C++ Redistributable[^dreadme] | क्लिपबोर्ड शेयरिंग[^dreadme]; फ़ाइलें: सत्यापित नहीं | TLS, डिफ़ॉल्ट रूप से चालू[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | सब कुछ, GNU GPL version 3 के तहत[^lmlicense] | Intel और ARM के लिए पैकेज; ऐप नोटराइज़ नहीं है[^lmreadme]; macOS का सबसे पुराना वर्शन: सत्यापित नहीं | इंस्टॉलर, या `winget install lan-mouse`[^lmreadme]; Windows का सबसे पुराना वर्शन: सत्यापित नहीं | अभी नहीं[^lmreadme] | पूरा ट्रैफ़िक, DTLS के साथ[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), Free एडिशन | निजी इस्तेमाल, 2 कंप्यूटर, हर एक में एक स्क्रीन[^smshop] | macOS 14-15 और 26-27[^smdl] | Windows 10 और 11[^smdl] | Free एडिशन में नहीं[^smshop] | Free एडिशन में नहीं: पासवर्ड सेट करने पर एन्क्रिप्शन चालू होता है[^smnet], और पासवर्ड सुरक्षा सिर्फ़ पेड एडिशनों में है[^smshop] |

Input Leap और Barrier मुफ़्त हैं[^illicense][^blicense] और दोनों के नाम में भी दोनों सिस्टम हैं[^ilreadme][^breadme], पर दोनों में से किसी का विकास आगे नहीं चल रहा: Input Leap रिपॉज़िटरी 26 जुलाई 2026 को आर्काइव कर दी गई[^ilreadme], और Barrier के आख़िरी रिलीज़ नोट उसे अब मेंटेन न होने वाला बताते हैं[^b240]। हम इनके साथ नया सेटअप शुरू नहीं करेंगे। यदि आप पहले से इनमें से कोई इस्तेमाल करते हैं, तो क्या करना है यह [उनके पन्ने](/compare/input-leap-and-barrier/) पर है।

## जो नाम सामने आते हैं, पर फ़िट नहीं बैठते

एक ही खोज में आपको ये चार नाम मिल सकते हैं। हर एक का अपना काम है, पर इनमें से कोई भी ऐसा मुफ़्त प्रोग्राम नहीं है जो आपके पास जो भी माउस हो उसके साथ एक Mac और एक Windows PC को जोड़े।

- **Mouse Without Borders** मुफ़्त है[^ptlicense], पर उसकी सिस्टम ज़रूरतों में सिर्फ़ Windows है[^ptinstall]। दो Windows PC के लिए वह [एक अच्छा विकल्प](/compare/mouse-without-borders/) है।
- **Universal Control** Mac और iPad को जोड़ता है[^uc]। Windows PC इसमें शामिल नहीं हो सकता।
- **Synergy** दोनों सिस्टम पर चलता है और 30 दिन मुफ़्त आज़माया जा सकता है; उसके बाद यह पेड प्रोडक्ट है। उदाहरण के लिए Synergy 3 Lite की कीमत $49 है, एक बार का भुगतान[^spurchase]।
- **Logitech Flow** Windows और macOS के बीच चलता है, पर उसे Flow सपोर्ट करने वाला माउस चाहिए[^flow]। अगर आपके पास पहले से ऐसा माउस है, तो पहले उसे देखें।

## आपके दोनों कंप्यूटरों के लिए कौन-सा

- **Apple silicon वाला Mac, और आप दोनों के बीच फ़ाइलें कॉपी करते हैं:** RoamKey। यह फ़ाइलें और फ़ोल्डर दोनों दिशाओं में सामान्य कॉपी और पेस्ट से कॉपी करता है। Windows पर यह नया है और इसे और टेस्ट करने की ज़रूरत है।
- **Intel वाला Mac, या macOS 15 से पुराना:** Deskflow, Intel पर macOS 12 से और Apple silicon पर macOS 13 से[^dreadme]। इन Mac के लिए RoamKey का इंस्टॉलर नहीं है। Lan Mouse का भी Intel वाले Mac के लिए एक पैकेज है[^lmreadme]।
- **आप अक्सर टेक्स्ट के लंबे अंश कॉपी करते हैं:** Deskflow। उसकी क्लिपबोर्ड सीमा मेगाबाइट में गिनी जाने वाली एक सेटिंग है[^dconfig]। RoamKey हर कॉपी में 100 MiB तक सादा टेक्स्ट लेता है, पर उसमें लंबा टेक्स्ट कॉपी करना नया है और Windows पर अभी टेस्ट नहीं हुआ है।
- **सिर्फ़ पॉइंटर और कुंजियाँ मायने रखती हैं:** Lan Mouse यह बिना क्लिपबोर्ड के करता है[^lmreadme], और ShareMouse का Free एडिशन भी, निजी इस्तेमाल के लिए[^smshop]।
- **दफ़्तर का कंप्यूटर:** RoamKey, Deskflow या Lan Mouse। मुफ़्त ShareMouse किसी कंपनी में इस्तेमाल के लिए, या ऐसे काम के लिए नहीं है जिससे आपको कमाई होती हो[^smfreeware]।

## यहाँ RoamKey से क्या उम्मीद रखें

RoamKey हमारा अपना प्रोग्राम है। यह Mousehop का बदला हुआ संस्करण है, जो ख़ुद lan-mouse का फ़ोर्क है[^rk]। इस जोड़ी के लिए इसकी सीमाएँ ये हैं। इमेज और रिच टेक्स्ट सिंक नहीं होते। यह अपने आप अपडेट नहीं होता: हर नया वर्शन आप डाउनलोड करते हैं। 2026-12-22 का वर्शन 0.19.0 इसकी पहली सार्वजनिक रिलीज़ है, इसलिए इसका इतिहास Deskflow से बहुत छोटा है, जो 2001 तक जाता है[^dreadme]।

बदले में सेट करने को बहुत कम है। आप इसे दोनों कंप्यूटरों पर खोलते हैं, कीबोर्ड और माउस वाले कंप्यूटर को होस्ट चुनते हैं, और दूसरे को व्यवस्था में खींचते हैं। सामान्यतः कोई पता नहीं लिखना पड़ता, कोई अकाउंट नहीं है और कोई पेड टियर नहीं है।

![RoamKey: “इसे मुख्य कंप्यूटर बनाएँ” पर क्लिक करना, फिर दो कंप्यूटरों के कार्ड व्यवस्था में खींचना, जहाँ वे कनेक्ट हुई टाइलें बन जाते हैं](/media/setup.en.webp)

[Mac और Windows PC के बीच कीबोर्ड और माउस साझा करना](/guides/share-keyboard-and-mouse-between-mac-and-windows/) पन्ना सारे कदम बताता है, उन अनुमतियों समेत जो macOS माँगता है। इंस्टॉलर [डाउनलोड पेज](/download/) पर हैं।

[^rk]: संस्करण 0.19.2 के लिए RoamKey README, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; एन्क्रिप्शन का वर्णन गाइड में है, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#encryption>।
[^dreadme]: Deskflow रिपॉज़िटरी, README, <https://github.com/deskflow/deskflow>।
[^dconfig]: Deskflow रिपॉज़िटरी, कॉन्फ़िगरेशन दस्तावेज़, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>।
[^lmreadme]: Lan Mouse रिपॉज़िटरी, README, <https://github.com/feschber/lan-mouse>।
[^lmlicense]: Lan Mouse रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>।
[^smshop]: ShareMouse वेबसाइट, एडिशन तालिका वाला शॉप पेज, <https://www.sharemouse.com/shop/>।
[^smdl]: ShareMouse वेबसाइट, डाउनलोड पेज, <https://www.sharemouse.com/download/>।
[^smnet]: ShareMouse दस्तावेज़, नेटवर्क सेटिंग्स, <https://www.sharemouse.com/doc/settings/network/>।
[^smfreeware]: ShareMouse वेबसाइट, फ़्रीवेयर नीति, <https://www.sharemouse.com/shop/freeware/>।
[^ilreadme]: Input Leap रिपॉज़िटरी, README और आर्काइव सूचना, <https://github.com/input-leap/input-leap>।
[^illicense]: Input Leap रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/input-leap/input-leap/blob/master/LICENSE>।
[^breadme]: Barrier रिपॉज़िटरी, README, <https://github.com/debauchee/barrier>।
[^blicense]: Barrier रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/debauchee/barrier/blob/master/LICENSE>।
[^b240]: Barrier, v2.4.0 के रिलीज़ नोट, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>।
[^ptinstall]: Microsoft Learn, PowerToys इंस्टॉल करना, <https://learn.microsoft.com/en-us/windows/powertoys/install>।
[^ptlicense]: PowerToys रिपॉज़िटरी, लाइसेंस फ़ाइल, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>।
[^uc]: Apple Support, Universal Control के बारे में लेख 102459, <https://support.apple.com/en-us/102459>।
[^spurchase]: Synergy वेबसाइट, ख़रीद पेज, <https://symless.com/synergy/purchase>।
[^flow]: Logitech, Flow प्रोडक्ट पेज, <https://www.logitech.com/en-us/software/flow.html>।
