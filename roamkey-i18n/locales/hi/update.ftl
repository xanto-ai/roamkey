# Hindi: new versions of RoamKey.

## Card in the main window: titles

update-available = RoamKey { $version } उपलब्ध है
update-behind = कुछ कंप्यूटरों पर पुराना वर्शन है
update-preparing = RoamKey { $version } तैयार किया जा रहा है…
update-waiting-files = फ़ाइलें पहुँचने का इंतज़ार है
update-blocked-one = “{ $name }” तैयार नहीं है
update-blocked-here = यह कंप्यूटर तैयार नहीं है
update-blocked-some =
    { $n ->
        [one] { $n } कंप्यूटर तैयार नहीं है
       *[other] { $n } कंप्यूटर तैयार नहीं हैं
    }
update-countdown =
    { $n ->
        [one] { $n } सेकंड में इंस्टॉल होगा
       *[other] { $n } सेकंड में इंस्टॉल होगा
    }
update-installing = RoamKey { $version } इंस्टॉल हो रहा है…
update-done = RoamKey { $version } पर अपडेट हो गया
update-one-more-step = अपडेट हो गया, बस एक काम बाकी है
update-not-all = कुछ कंप्यूटर अपडेट नहीं हुए
update-not-done = अपडेट नहीं हो सका

## Card in the main window: explanations below the title

update-this-has = इस कंप्यूटर पर अभी { $version } है
update-this-is-new = इस कंप्यूटर पर { $version } पहले से है
update-count =
    { $n ->
        [one] { $m } में से { $n } कंप्यूटर अपडेट होगा
       *[other] { $m } में से { $n } कंप्यूटर अपडेट होंगे
    }
update-on-host = इसे मुख्य कंप्यूटर “{ $name }” से अपडेट करें
update-by-hand = जिन कंप्यूटरों को आप खुद अपडेट करेंगे, उनके लिए “डाउनलोड पेज” से इंस्टॉलर लें
update-keep-working = आप काम करते रह सकते हैं। तैयार होने पर नया वर्शन अपने आप इंस्टॉल हो जाएगा
update-keep-working-all = आप काम करते रह सकते हैं। जब तक सभी कंप्यूटर तैयार नहीं होते, कुछ भी इंस्टॉल नहीं होगा
update-files-moving = सभी फ़ाइलें पहुँच जाने पर अपडेट आगे बढ़ेगा
update-nothing-installed = अभी तक कुछ भी इंस्टॉल नहीं हुआ है
update-will-reopen = RoamKey अपने आप बंद होकर फिर से खुलेगा; कीबोर्ड और माउस थोड़ी देर के लिए रुकेंगे
update-started-by = मुख्य कंप्यूटर “{ $name }” से शुरू किया गया
update-all-done =
    { $n ->
        [one] { $n } कंप्यूटर पर नया वर्शन आ गया है
       *[other] सभी { $n } कंप्यूटरों पर नया वर्शन आ गया है
    }

## Card in the main window: list of computers

update-this-computer = यह कंप्यूटर
update-plan-update = अपडेट होगा
update-plan-current = नया वर्शन पहले से है
update-plan-offline = ऑफ़लाइन है, इस बार अपडेट नहीं होगा
update-plan-too-old = वर्शन बहुत पुराना है और अपने आप अपडेट नहीं हो सकता; इसे खुद अपडेट करें
update-plan-platform = इस सिस्टम पर RoamKey को खुद अपडेट करें; तरीका “डाउनलोड पेज” पर दिया है
update-plan-disk-image = पहले RoamKey को “ऐप्लिकेशन” फ़ोल्डर में ले जाएँ, फिर उसे वहीं से खोलें
update-plan-not-writable = RoamKey जिस जगह पर है, वहाँ उसे बदला नहीं जा सकता; उसे खुद अपडेट करें
update-plan-not-installed = इसे इंस्टॉलर से इंस्टॉल नहीं किया गया था; इसे खुद अपडेट करें
update-plan-there = उसी कंप्यूटर पर अपडेट करें
update-stage-idle = इंतज़ार है
update-stage-downloading = डाउनलोड हो रहा है, { $n }%
update-stage-checking = डाउनलोड की जाँच हो रही है
update-stage-ready = तैयार है
update-stage-installing = इंस्टॉल हो रहा है
update-stage-done = अपडेट हो गया
update-rolled-back = अपडेट नहीं हुआ; पुराना वर्शन वापस आ गया है
update-needs-permission = अपडेट हो गया, लेकिन कीबोर्ड और माउस अभी काम नहीं कर रहे हैं। उस कंप्यूटर पर RoamKey के बताए तरीके से फिर से अनुमति दें
update-needs-permission-here = अपडेट हो गया, लेकिन कीबोर्ड और माउस अभी काम नहीं कर रहे हैं। RoamKey के बताए तरीके से फिर से अनुमति दें

## Why something did not work

update-error-no-info = GitHub, Gitee और roamkey.ai, तीनों से जवाब नहीं मिला। इंटरनेट कनेक्शन देखें
update-error-bad-info = नए वर्शन के बारे में मिली जानकारी भरोसेमंद नहीं है, इसलिए उसका इस्तेमाल नहीं किया गया। बाद में फिर से कोशिश करें
update-error-not-offered = यह वर्शन वापस ले लिया गया है और अब इंस्टॉल नहीं हो सकता
update-error-download = डाउनलोड पूरा नहीं हुआ। इंटरनेट कनेक्शन देखें
update-error-corrupt = डाउनलोड हुई फ़ाइल सही नहीं है, इसलिए उसे इंस्टॉल नहीं किया गया
update-error-publisher = डाउनलोड हुआ ऐप RoamKey बनाने वालों का नहीं है, इसलिए उसे इंस्टॉल नहीं किया गया
update-error-no-space = पर्याप्त जगह नहीं है
update-error-not-writable = RoamKey को बदलने की अनुमति नहीं है; उसे खुद अपडेट करें
update-error-system-too-old = इस वर्शन के लिए ऑपरेटिंग सिस्टम बहुत पुराना है
update-error-install = इंस्टॉल नहीं हो सका; अभी भी पुराना वर्शन चल रहा है
update-error-did-not-start = नया वर्शन नहीं खुला, इसलिए पुराना वर्शन वापस लाया गया है
update-error-busy = अभी कोई दूसरा अपडेट चल रहा है
update-error-interrupted = अपडेट के बीच में RoamKey या कंप्यूटर बंद हो गया
update-error-offline = कंप्यूटर ऑफ़लाइन हो गया
update-error-missing = अपडेट के बाद से फिर कनेक्ट नहीं हुआ है। पक्का करें कि कंप्यूटर चालू है और RoamKey खुला है
update-error-other = कोई अनजान गड़बड़ी हुई। फिर से कोशिश करें

## Card in the main window: buttons

update-start = अपडेट करें
update-start-all = सभी को अपडेट करें
update-skip = यह वर्शन छोड़ें
update-whats-new = नया क्या है
update-details = विवरण
update-less = कम दिखाएँ
update-page = डाउनलोड पेज
update-retry = फिर से कोशिश करें
update-without-failed = पहले बाकी को अपडेट करें
update-cancel = रद्द करें
update-dismiss = ठीक है

## Settings window, "About" group

update-auto-title = नए वर्शन की जाँच अपने आप करें
update-auto-hint = दिन में एक बार GitHub, Gitee और roamkey.ai से जानकारी लेता है। आपके बारे में कुछ भी नहीं भेजा जाता।
update-check-title = नया वर्शन
update-check-button = अभी जाँचें
update-view = देखें
update-check-never = अभी तक जाँच नहीं हुई
update-checking = जाँच हो रही है…
update-up-to-date = आपके पास सबसे नया वर्शन है
update-check-failed = नए वर्शन की जाँच नहीं हो सकी

## System notifications, once per version while the window is closed

update-notify-available = RoamKey { $version } उपलब्ध है। अपडेट करने के लिए RoamKey खोलें।
update-notify-on-host = RoamKey { $version } उपलब्ध है। इसे मुख्य कंप्यूटर “{ $name }” से अपडेट करें।
