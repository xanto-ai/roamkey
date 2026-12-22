# Hindi: settings window, release shortcut and language setting.

language-save-failed = भाषा की सेटिंग सेव नहीं हो सकी
language-title = भाषा
language-follow-system = सिस्टम जैसी

## Settings window, warnings at the top

settings-capture-status-title = इनपुट पढ़ने / लागू करने की स्थिति
settings-capture-disabled-title = इस कंप्यूटर का इनपुट पढ़ना बंद है
settings-capture-disabled-hint = दूसरे कंप्यूटरों को कंट्रोल करने वाले और इस कंप्यूटर को कंट्रोल करने वाले, दोनों तरह के कनेक्शन के लिए ज़रूरी है।
settings-emulation-disabled-title = मिला हुआ इनपुट लागू करना बंद है
settings-emulation-disabled-hint = इस कंप्यूटर को कंट्रोल करने वाले कनेक्शन के लिए ज़रूरी है।
settings-reenable = फिर चालू करें
settings-relaunch-required-title = RoamKey रीस्टार्ट करना ज़रूरी है
settings-relaunch-required-hint = “ऐक्सेसिबिलिटी” की अनुमति मिल गई — इनपुट पढ़ना और लागू करना चालू करने के लिए RoamKey रीस्टार्ट करें।
settings-relaunch = रीस्टार्ट करें
settings-grant-hint = चालू करने के लिए “ऐक्सेसिबिलिटी” की अनुमति दें।
settings-grant = अनुमति दें
settings-relaunch-manually = RoamKey को बंद करके फिर से खोलें।

## Settings window, "General" group

settings-general-title = सामान्य
settings-hostname-port-title = होस्टनेम और पोर्ट
settings-hostname-unknown = होस्टनेम का पता नहीं चला
settings-fingerprint-title = सर्टिफ़िकेट फ़िंगरप्रिंट
settings-launch-at-login = लॉगिन करने पर खोलें
settings-launch-at-login-hint = आपके लॉगिन करने पर RoamKey को बैकग्राउंड में शुरू करें
settings-port-failed = पोर्ट नहीं बदला गया: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = दूसरे कंप्यूटर से ऑटोमैटिक रिलीज़
settings-auto-release-hint = यह तब काम आता है जब दूसरा कंप्यूटर यह नहीं बता पाता कि कर्सर उसकी स्क्रीन के किनारे पर पहुँच गया है — आम तौर पर इसलिए कि उसकी स्क्रीन लॉक है। जो कंप्यूटर कर्सर को अपने आप रिलीज़ कर देते हैं, उन पर इसका असर नहीं होता; कर्सर रिलीज़ करने का शॉर्टकट दोनों हाल में काम करता है।
settings-release-threshold-title = रिलीज़ की सीमा
settings-release-threshold-hint = पॉइंटर जिस किनारे से अंदर आया था, उस पर उसे और कितने पिक्सेल धकेलने पर वह अपने आप रिलीज़ होगा।
settings-threshold-disabled = बंद
settings-threshold-px = { $n } px
settings-threshold-off = बंद

## Settings window, "Outgoing Connections" group

settings-outgoing-title = दूसरे कंप्यूटरों को कंट्रोल करने वाले कनेक्शन
settings-add = जोड़ें
settings-no-connections-title = कोई कनेक्शन नहीं
settings-no-connections-hint = + बटन से नया कंप्यूटर जोड़ें।

## Settings window, "Incoming Connections" group

settings-incoming-title = इस कंप्यूटर को कंट्रोल करने वाले कनेक्शन
settings-authorize = अधिकृत करें
settings-no-devices-title = कोई कंप्यूटर रजिस्टर नहीं है
settings-no-devices-hint = “अधिकृत करें” बटन से नए कंप्यूटर को अधिकृत करें।

## Settings window, "Network Discovery" group

settings-discovery-title = नेटवर्क पर खोज
settings-discovery-hint = Bonjour रिकॉर्ड भेजें (और पढ़ें), ताकि जिन कंप्यूटरों में एक से ज़्यादा नेटवर्क कनेक्शन हैं, उनके लिए दूसरे कंप्यूटर वही इंटरफ़ेस चुन सकें जो ऑपरेटिंग सिस्टम की पसंद है। जिन नेटवर्क पर फ़ायरवॉल mDNS मल्टीकास्ट को रोकता है, वहाँ इसे बंद कर दें।
settings-mdns-title = mDNS से खोज
settings-mdns-hint = सर्विस के क्रम के संकेत पाने के लिए _roamkey._udp.local. का इस्तेमाल करें।

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = क्लिपबोर्ड की प्राइवेसी
settings-clipboard-privacy-hint = इस सूची के ऐप का क्लिपबोर्ड दूसरे कंप्यूटरों के साथ कभी शेयर नहीं होता — पासवर्ड मैनेजर और ऐसे दूसरे टूल के लिए काम का है जिनका क्लिपबोर्ड आप सिंक नहीं करना चाहते।
settings-suppressed-apps = क्लिपबोर्ड शेयर न करने वाले ऐप
settings-apps-count =
    { $n ->
        [one] { $n } ऐप
       *[other] { $n } ऐप
    }
settings-manage = मैनेज करें

## Settings window, "Release Shortcut" group

shortcut-title = रिलीज़ शॉर्टकट
shortcut-hint = जब कर्सर किसी दूसरे कंप्यूटर पर हो, तब उसे रिलीज़ करके इस कंप्यूटर पर वापस लाने के लिए यह शॉर्टकट दबाए रखें। इसे बदलने के लिए शॉर्टकट वाले बटन पर क्लिक करें और नया कॉम्बिनेशन दबाएँ।
shortcut-release-title = माउस रिलीज़ करें
shortcut-release-hint = डिफ़ॉल्ट: Ctrl + Shift + Alt + Super।
shortcut-button-tooltip = रिलीज़ का शॉर्टकट सेट करने के लिए क्लिक करें और बटनों का कॉम्बिनेशन दबाएँ। Esc दबाने से यह रद्द हो जाता है।
shortcut-click-to-set = सेट करने के लिए क्लिक करें
shortcut-press = शॉर्टकट दबाएँ…

## Settings window, "About" group

settings-about-title = परिचय
settings-version-title = वर्शन
settings-version-value = { $version } · बिल्ड { $commit }
settings-copy-version-tooltip = वर्शन की पूरी जानकारी कॉपी करें
settings-built-title = बिल्ड की तारीख
settings-source-title = सोर्स कोड

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac अनलॉक हो गया। इनपुट भेजना फिर शुरू करने के लिए पॉइंटर को स्क्रीन के सेट किए गए किनारे के पार ले जाएँ।
settings-local-unsupported = “{ $name }” पर फ़ाइलें कॉपी की गईं, लेकिन इस कंप्यूटर पर अभी फ़ाइल ट्रांसफ़र की सुविधा नहीं है।
settings-local-unsupported-no-name = किसी दूसरे कंप्यूटर पर फ़ाइलें कॉपी की गईं, लेकिन इस कंप्यूटर पर अभी फ़ाइल ट्रांसफ़र की सुविधा नहीं है।
