---
title: Wayland पर कौन से सॉफ़्टवेयर KVM काम करते हैं?
description: Wayland पर RoamKey, Deskflow, Lan Mouse, Input Leap और Barrier की वर्तमान तुलना, जिसमें कंपोज़िटर की ज़रूरतें और सीमाएँ शामिल हैं।
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey में Linux, macOS और Windows कंप्यूटर एक होस्ट के आसपास व्यवस्थित दिख रहे हैं
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland कंपोज़िटर सेशन का एक परिवार है, इसलिए “Wayland को सपोर्ट करता है” कहने से हर डेस्कटॉप पर एक जैसा नतीजा मिलने की गारंटी नहीं होती। RoamKey की सार्वजनिक 0.19.2 गाइड में GNOME 45 या उसके बाद, KDE Plasma 6.1 या उसके बाद और ज़्यादातर wlroots कंपोज़िटर शामिल हैं, जिनमें Sway 1.8 या उसके बाद, Hyprland और Wayfire भी हैं। इसमें X11, Sway और Wayfire की सीमाएँ भी दर्ज हैं[^rk]।

![RoamKey में Linux Desk, Studio Mac होस्ट के ऊपर, Windows कंप्यूटर बाएँ और दाएँ तथा नीचे Mac mini दिख रहा है](/media/window-cross.en.webp)

## वर्तमान तुलना

तालिका में 2027-01-01 को हर प्रोजेक्ट के आधिकारिक पन्ने पर लिखी बात दर्ज है। “सत्यापित नहीं” का मतलब है कि हमने जिस पन्ने को देखा उसने उस कॉलम के बारे में साफ़ दावा नहीं किया। इसका यह मतलब नहीं कि सुविधा काम नहीं कर सकती।

| प्रोग्राम | Wayland इनपुट | शर्तें या सीमाएँ | Wayland पर क्लिपबोर्ड |
| --- | --- | --- | --- |
| RoamKey[^rk] | हाँ | GNOME 45+, KDE Plasma 6.1+ और ज़्यादातर wlroots कंपोज़िटर, जिनमें Sway 1.8+, Hyprland और Wayfire शामिल हैं। X11 केवल इनपुट पाने के लिए है। Sway और कुछ wlroots सेशन में मॉडिफ़ायर इवेंट छूट सकते हैं; Wayfire को नया वर्शन और `shortcuts-inhibit` चाहिए। | सत्यापित नहीं |
| Deskflow[^deskflow] | हाँ | README कहता है कि `libei` और `libportal` Wayland चालू करते हैं। Linux पैकेज को `libei` 1.3+ और `libportal` 0.8+ चाहिए; कुछ सुविधाएँ उपलब्ध नहीं हो सकतीं या ठीक से काम नहीं कर सकतीं। | सत्यापित नहीं |
| Lan Mouse[^lan] | हाँ | इसके मैट्रिक्स में wlroots, KDE और GNOME बैकएंड दिए हैं। X11 केवल इनपुट पाने के लिए है। Wayfire को नया वर्शन और `shortcuts-inhibit` चाहिए; ज़रूरी बैकएंड के बिना wlroots सेशन में मॉडिफ़ायर इवेंट छूट सकते हैं। | सत्यापित नहीं |
| Input Leap[^input] | v3.0.0 में जोड़ा गया | रिलीज़ नोट में कहा गया है कि Wayland सपोर्ट जोड़ा गया और चेतावनी दी गई है कि XWayland ठीक से काम नहीं करेगा। इसका रिपॉज़िटरी आर्काइव हो चुका है[^inputarchive]। | सत्यापित नहीं |
| Barrier[^barrier] | सत्यापित नहीं | README Wayland को भविष्य की रुचि बताता है और कहता है कि 2021 के अंत तक पूरा होने की कोई अनुमानित तारीख नहीं थी। | सत्यापित नहीं |

## RoamKey का Wayland सपोर्ट क्या बताता है

RoamKey X11 पर इनपुट पा सकता है, लेकिन सार्वजनिक गाइड X11 को इनपुट भेजने वाले सेशन के रूप में नहीं बताती। Wayland डेस्कटॉप के लिए गाइड GNOME 45+, KDE Plasma 6.1+ और ज़्यादातर wlroots कंपोज़िटर को समर्थित बताती है। अगर Sway या किसी दूसरे wlroots सेशन के पाने वाले सिरे पर ज़रूरी `libei` सपोर्ट नहीं है और भेजने वाला उपकरण `layer-shell` बैकएंड इस्तेमाल नहीं कर रहा है, तो Control, Shift, Alt या Super इवेंट छूट सकते हैं। Wayfire को नया वर्शन और उसके कॉन्फ़िगरेशन में `shortcuts-inhibit` प्लगइन चाहिए[^rk]।

उसी गाइड में कहा गया है कि Linux पर कैनवस, कई कंप्यूटरों के बीच पार करना और वॉलपेपर टाइलों का परीक्षण अभी नहीं हुआ है। पॉइंटर और कीबोर्ड फ़ॉरवर्डिंग काम करने पर भी इन हिस्सों को अपने डेस्कटॉप पर जाँचने वाला सवाल समझें। इस तुलना में Wayland पर क्लिपबोर्ड का व्यवहार भी **सत्यापित नहीं** है।

![एक Mac लैपटॉप, एक Windows डिस्प्ले और एक Linux टर्मिनल को एक ही कीबोर्ड और माउस से नियंत्रित किया जा रहा है](/media/three-systems.webp)

## दूसरे विकल्पों में क्या फर्क है

- **Deskflow** `libei` और `libportal` के ज़रिए Wayland सपोर्ट दर्ज करता है और Linux लाइब्रेरी के ये वर्शन बताता है। इसका README यह भी चेतावनी देता है कि Wayland की कुछ सुविधाएँ उपलब्ध नहीं हो सकतीं या खराब काम कर सकती हैं[^deskflow]।
- **Lan Mouse** बैकएंड मैट्रिक्स प्रकाशित करता है। इसमें wlroots इनपुट कैप्चर, GNOME और KDE के लिए `libei` और इनपुट एम्यूलेशन के लिए रिमोट-डेस्कटॉप पोर्टल शामिल हैं। इसका X11 बैकएंड केवल इनपुट पाने के लिए है और Wayfire के निर्देशों में `shortcuts-inhibit` शामिल है[^lan]।
- **Input Leap** ने v3.0.0 में Wayland सपोर्ट की घोषणा की और XWayland की चेतावनी दी। रिपॉज़िटरी अब आर्काइव हो चुकी है, इसलिए जिस रिलीज़ को इंस्टॉल करना है उसे जाँचें और यह न मानें कि बाद में सुधार आते रहेंगे[^input][^inputarchive]।
- **Barrier** अपने README में Wayland को अब भी भविष्य का काम बताता है। पन्ना समर्थित कंपोज़िटर की वर्तमान सूची नहीं देता, इसलिए यह तुलना उसके Wayland इनपुट को **सत्यापित नहीं** मानती है[^barrier]।

## पहले किसे आज़माएँ?

- अगर आपका डेस्कटॉप GNOME 45+, KDE Plasma 6.1+ या सूची में दिया wlroots कंपोज़िटर है, तो RoamKey की सीमाओं की तुलना Lan Mouse के बैकएंड मैट्रिक्स से करें। दोनों प्रोजेक्ट Wayland के रास्ते और कंपोज़िटर-विशिष्ट शर्तें दर्ज करते हैं[^rk][^lan]।
- अगर आप `libei` और `libportal` पर आधारित सेटअप चाहते हैं, तो Deskflow इन निर्भरताओं और अपनी ज्ञात Wayland समस्याओं का दस्तावेज़ देता है[^deskflow]।
- अगर आपके पास पहले से Input Leap v3.0.0 बिल्ड है, तो उसके रिलीज़ नोट Wayland और XWayland चेतावनी बताते हैं। आर्काइव हुई रिपॉज़िटरी का मतलब है कि लगातार रखरखाव मानने के बजाय सटीक बिल्ड जाँचें[^input][^inputarchive]।
- अगर Wayland ज़रूरी है, तो Barrier का अपना README आज भरोसा करने लायक समर्थित रास्ता नहीं देता[^barrier]।

इस तालिका का कोई प्रोग्राम दूसरे कंप्यूटर की स्क्रीन नहीं भेजता। वे नेटवर्क पर इनपुट साझा करते हैं, इसलिए हर कंप्यूटर का कंपोज़िटर और इनपुट-कैप्चर अनुमतियाँ अब भी तय करती हैं कि क्या काम करेगा। RoamKey के लिए हर कंप्यूटर पर वही सार्वजनिक वर्शन इंस्टॉल करें और [Linux गाइड](/guides/roamkey-on-linux/) से शुरू करें। [Mac और Windows तुलना](/compare/free-software-kvm-for-mac-and-windows/) अलग कंप्यूटर जोड़ी को कवर करती है।

[^rk]: RoamKey की 0.19.2 वर्शन के लिए सार्वजनिक गाइड, OS सपोर्ट और सीमाएँ, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>।
[^deskflow]: Deskflow README, Wayland FAQ और Linux ज़रूरतें, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>।
[^lan]: Lan Mouse README, OS सपोर्ट और विस्तृत बैकएंड मैट्रिक्स, <https://github.com/feschber/lan-mouse#detailed-os-support>।
[^input]: Input Leap v3.0.0 रिलीज़ नोट, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>।
[^inputarchive]: Input Leap रिपॉज़िटरी आर्काइव सूचना, <https://github.com/input-leap/input-leap>।
[^barrier]: Barrier README, Wayland FAQ, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>।
