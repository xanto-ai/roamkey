# Hindi: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = RoamKey सेट अप करें
perm-accessibility-title = ऐक्सेसिबिलिटी
perm-accessibility-hint = जब आप इस Mac को किसी दूसरे कंप्यूटर से कंट्रोल करते हैं, तब RoamKey इसकी मदद से यहाँ पॉइंटर चलाता है और टाइप करता है।
perm-open-settings = सेटिंग खोलें
perm-input-monitoring-title = इनपुट मॉनिटरिंग
perm-input-monitoring-hint = इससे RoamKey इस Mac के कीबोर्ड और माउस का इनपुट पढ़ पाता है, ताकि आप इनसे अपने दूसरे कंप्यूटर भी चला सकें।
perm-restart-explain = “ऐक्सेसिबिलिटी” चालू है और RoamKey के काम करने के लिए इतना ही काफ़ी है। इस्तेमाल शुरू करने के लिए RoamKey रीस्टार्ट करें; “इनपुट मॉनिटरिंग” आप बाद में चालू कर सकते हैं।
perm-restart = RoamKey रीस्टार्ट करें
perm-headline-missing =
    { $n ->
        [one] RoamKey को { $n } और अनुमति चाहिए
       *[other] RoamKey को { $n } और अनुमतियाँ चाहिए
    }
perm-summary-waiting = macOS में इन्हें सिर्फ़ आप ही चालू कर सकते हैं। जिन आइटम की अनुमति अभी नहीं मिली है, उनमें से हर एक के लिए “सेटिंग खोलें” पर क्लिक करें और RoamKey को चालू करें।
perm-footer-waiting = यह विंडो अपने आप अपडेट होती है। सारी अनुमतियाँ मिल जाने पर RoamKey अपने आप रीस्टार्ट होता है।
perm-headline-all-allowed = सारी अनुमतियाँ मिल गई हैं
perm-summary-checking = फिर से जाँच हो रही है…
perm-headline-all-set = सब तैयार है
perm-summary-relaunching = सारी अनुमतियाँ मिल गई हैं। उन्हें लागू करने के लिए RoamKey रीस्टार्ट हो रहा है…
perm-headline-restarting = RoamKey रीस्टार्ट हो रहा है
perm-summary-relaunching-ax = “ऐक्सेसिबिलिटी” चालू है। इसे लागू करने के लिए RoamKey रीस्टार्ट हो रहा है…
perm-summary-reopen-all = सारी अनुमतियाँ मिल गई हैं। उन्हें लागू करने के लिए RoamKey को बंद करके फिर से खोलें।
perm-footer-cannot-restart = RoamKey की यह कॉपी अपने आप रीस्टार्ट नहीं हो सकती।
perm-headline-almost-done = लगभग हो गया
perm-summary-reopen-ax = “ऐक्सेसिबिलिटी” चालू है। इसे लागू करने के लिए RoamKey को बंद करके फिर से खोलें।
perm-allowed = अनुमति है
perm-not-allowed = अनुमति नहीं है

## Lock recovery window (macOS only)

lock-hide = छिपाएँ
lock-hide-tooltip = यह जानकारी छिपाएँ; इससे Mac के लॉक या अनलॉक होने पर कोई असर नहीं पड़ता
lock-locked-title = Mac लॉक है
lock-locked-instructions = RoamKey ने इनपुट भेजना रोक दिया है और कीबोर्ड का कंट्रोल Mac को लौटा दिया है। वही कीबोर्ड इस्तेमाल करें जो सीधे Mac से जुड़ा है: कोई अक्षर टाइप किए बिना Mac को जगाने के लिए Shift एक बार दबाएँ, फिर इंतज़ार करें। अगर यह विंडो तब भी Mac को लॉक दिखाए, तो उसी कीबोर्ड पर अपना Mac पासवर्ड टाइप करें और Return दबाएँ।
lock-locked-assurance = यहाँ कुछ भी दर्ज नहीं किया जाता। RoamKey आपका पासवर्ड कभी न पढ़ता है, न सेव करता है और न ही भेजता है।
lock-locked-status = अनलॉक होने की पुष्टि का इंतज़ार है…
lock-unavailable-title = Mac की स्थिति का पता नहीं
lock-unavailable-instructions = RoamKey अब यह पुष्टि नहीं कर पा रहा है कि Mac लॉक है या नहीं। जब तक यह संदेश दिख रहा है, अपना पासवर्ड टाइप न करें। मॉनिटर को Mac पर स्विच करें, Touch ID या Apple Watch इस्तेमाल करें, या अपना हार्डवेयर इनपुट स्विच इस्तेमाल करें।
lock-unavailable-assurance = RoamKey आपका Mac पासवर्ड न कभी माँगेगा और न ही कहीं भेजेगा।
lock-unavailable-status = Mac के फिर कनेक्ट होने का इंतज़ार है…
lock-unlocked-title = Mac अनलॉक है
lock-unlocked-instructions = इनपुट भेजने का नया सेशन शुरू करने के लिए पॉइंटर को स्क्रीन के सेट किए गए किनारे के पार ले जाएँ।
lock-unlocked-assurance = पिछला सेशन अपने आप फिर से शुरू नहीं किया गया।
lock-unlocked-status = अनलॉक होने की पुष्टि हो गई
lock-peer-source = { $addr } से मिली सत्यापित स्थिति

## Windows for adding and confirming a computer

authorize-title = अनधिकृत कंप्यूटर
authorize-explain = एक अनधिकृत कंप्यूटर कनेक्ट होने की कोशिश कर रहा है। क्या आप उसे अधिकृत करना चाहते हैं?
fingerprint-sha256 = SHA-256 फ़िंगरप्रिंट
fingerprint-title = सर्टिफ़िकेट फ़िंगरप्रिंट जोड़ें
fingerprint-explain = सर्टिफ़िकेट फ़िंगरप्रिंट किसी कंप्यूटर की अपनी अलग पहचान है।
fingerprint-where = यह आपको उस कंप्यूटर के `सामान्य` सेक्शन में मिलेगा जिसे आप कनेक्ट करना चाहते हैं।
fingerprint-description = विवरण
fingerprint-confirm = पुष्टि करें

## Clipboard privacy window

privacy-suppressed-hint = जब इस कंप्यूटर पर सबसे आगे खुला ऐप नीचे की सूची में हो, तब उसका क्लिपबोर्ड दूसरे कंप्यूटरों को नहीं भेजा जाएगा।
privacy-empty = सूची में अभी कोई ऐप नहीं है — नीचे से जोड़ें।
privacy-add-title = ऐप जोड़ें
privacy-add-button = सूची में जोड़ें
privacy-app-picker-title = ऐप
privacy-pick-hint = चल रहे ऐप में से वह चुनें जिसका क्लिपबोर्ड शेयर नहीं करना है।
privacy-remove-tooltip = सूची से हटाएँ
