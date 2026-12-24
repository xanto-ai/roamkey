# Hindi: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = इसे मुख्य कंप्यूटर बनाएँ
home-hint = मुख्य कंप्यूटर वह है जिससे कीबोर्ड और माउस जुड़े हैं
home-status-waiting = मुख्य कंप्यूटर का इंतज़ार है…
home-no-network = किसी नेटवर्क से कनेक्ट नहीं है
home-discovering = आस-पास के कंप्यूटर खोजे जा रहे हैं…
home-found-count =
    { $n ->
        [one] { $n } कंप्यूटर मिला
       *[other] { $n } कंप्यूटर मिले
    }
home-found-awaiting =
    { $n ->
        [one] { $n } नया कंप्यूटर मिला; उसे जोड़ने के लिए व्यवस्था में खींचें
       *[other] { $n } नए कंप्यूटर मिले; उन्हें जोड़ने के लिए व्यवस्था में खींचें
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } नए कंप्यूटर मिले, जिनमें से { $m } को जोड़े जाने का इंतज़ार है
       *[other] { $n } नए कंप्यूटर मिले, जिनमें से { $m } को जोड़े जाने का इंतज़ार है
    }
home-none-new = आस-पास कोई नया कंप्यूटर नहीं है
home-troubleshoot-title = कोई दूसरा कंप्यूटर नहीं मिला
home-troubleshoot-1 = पक्का करें कि वे उसी नेटवर्क पर हैं जिस पर यह कंप्यूटर है
home-troubleshoot-2 = पक्का करें कि उन पर RoamKey खुला है
home-troubleshoot-3 = आप IP पते से भी कंप्यूटर जोड़ सकते हैं
home-discover-button = खोजें

## Host screen

host-pending-title = जोड़े जाने की प्रतीक्षा वाले कंप्यूटर
host-pending-admit = जोड़ें
host-pending-dismiss = न जोड़ें
host-pending-card-label = { $name }, जोड़े जाने का इंतज़ार। जोड़ने के लिए इसे व्यवस्था में खींचें, या मेन्यू के लिए एंटर दबाएँ
host-pending-drag-hint = जोड़ने के लिए इसे ऊपर की व्यवस्था पर छोड़ें; कहीं और छोड़ने पर रद्द हो जाएगा
host-pending-drop-hint = छोड़ें, और यह बिंदीदार रेखा वाली जगह पर जुड़ जाएगा
host-connected-count =
    { $n ->
        [one] { $n } कंप्यूटर कनेक्ट है
       *[other] { $n } कंप्यूटर कनेक्ट हैं
    }
host-stop = इसे मुख्य कंप्यूटर न रखें
host-badge = मुख्य कंप्यूटर
host-owner-line = { $name } · { $addr }
host-details = विवरण…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = मुख्य कंप्यूटर से कनेक्ट है
controlled-hint = कीबोर्ड, माउस, क्लिपबोर्ड और फ़ाइलें शेयर हो रही हैं
controlled-host-offline = मुख्य कंप्यूटर ऑफ़लाइन है
controlled-disconnect = डिस्कनेक्ट करें

## Choosing and joining a host

choose-host-prompt = आस-पास कई मुख्य कंप्यूटर हैं। कोई एक चुनें
choose-join = जुड़ें
stranger-host-prompt = कंप्यूटर “{ $name }” इस कंप्यूटर को कंट्रोल करना चाहता है। क्या अब आप उससे जुड़ना चाहते हैं?
stranger-host-decline = न जुड़ें
reconnect-host = “{ $name }” से फिर कनेक्ट करें

## Settings

settings-open = सेटिंग्स
settings-ask-before-join = मुख्य कंप्यूटर से जुड़ने से पहले पूछें
settings-ask-before-join-hint = यह चालू हो, तो किसी मुख्य कंप्यूटर के इस कंप्यूटर को कंट्रोल करने से पहले यहाँ आपसे पूछा जाएगा

## Main window and computer status

app-title = RoamKey
device-status-connected = कनेक्ट किया गया
device-status-connecting = कनेक्ट हो रहा है…
device-status-offline = ऑफ़लाइन
device-status-disconnected = डिस्कनेक्ट किया गया
device-status-waiting-confirm = वहाँ से मंज़ूरी का इंतज़ार
controlled-connecting = मुख्य कंप्यूटर के कनेक्ट होने का इंतज़ार है
controlled-approve-hint = “{ $name }” पर इस कंप्यूटर को व्यवस्था में खींचें
device-status-waiting-approval = जोड़े जाने का इंतज़ार
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = कंप्यूटरों को खींचकर वैसे ही रखें जैसे वे आपकी डेस्क पर रखे हैं
arrange-step-left = बाएँ ले जाएँ
arrange-step-right = दाएँ ले जाएँ
arrange-step-up = ऊपर ले जाएँ
arrange-step-down = नीचे ले जाएँ
arrange-identify = पहचानें
arrange-remove = हटाएँ
arrange-no-room = उस तरफ़ जगह नहीं है
arrange-fit = विंडो में फ़िट करें
arrange-remove-title = “{ $name }” को हटाएँ?
arrange-remove-explain = वह कंप्यूटर अपनी होम स्क्रीन पर लौट जाएगा। “खोजें” पर क्लिक करने के बाद वह फिर दिखेगा और आप उसे व्यवस्था में खींचकर वापस जोड़ सकेंगे।
arrange-remove-cancel = रद्द करें
device-unreachable = बीच का एक कंप्यूटर ऑफ़लाइन है, इसलिए अभी यहाँ नहीं पहुँच सकते

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, मुख्य कंप्यूटर
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान नीचे
           *[other] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान नीचे
        }
       *[other] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान नीचे
           *[other] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान नीचे
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान ऊपर
           *[other] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान ऊपर
        }
       *[other] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान ऊपर
           *[other] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर और { $m } स्थान ऊपर
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान नीचे
           *[other] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान नीचे
        }
       *[other] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान नीचे
           *[other] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान नीचे
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान ऊपर
           *[other] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान ऊपर
        }
       *[other] { $m ->
            [one] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान ऊपर
           *[other] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर और { $m } स्थान ऊपर
        }
    }
tile-position-right =
    { $n ->
        [1] मुख्य कंप्यूटर के दाईं ओर
        [one] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर
       *[other] मुख्य कंप्यूटर से { $n } स्थान दाईं ओर
    }
tile-position-left =
    { $n ->
        [1] मुख्य कंप्यूटर के बाईं ओर
        [one] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर
       *[other] मुख्य कंप्यूटर से { $n } स्थान बाईं ओर
    }
tile-position-below =
    { $n ->
        [1] मुख्य कंप्यूटर के नीचे
        [one] मुख्य कंप्यूटर से { $n } स्थान नीचे
       *[other] मुख्य कंप्यूटर से { $n } स्थान नीचे
    }
tile-position-above =
    { $n ->
        [1] मुख्य कंप्यूटर के ऊपर
        [one] मुख्य कंप्यूटर से { $n } स्थान ऊपर
       *[other] मुख्य कंप्यूटर से { $n } स्थान ऊपर
    }

## Taking over as host

takeover-button = अब इसे मुख्य कंप्यूटर बनाएँ
takeover-in-progress = इसे मुख्य कंप्यूटर बनाया जा रहा है…
takeover-failed-no-answer = यह मुख्य कंप्यूटर नहीं बन सका: मौजूदा मुख्य कंप्यूटर ने जवाब नहीं दिया
takeover-failed-denied = यह मुख्य कंप्यूटर नहीं बन सका: मौजूदा मुख्य कंप्यूटर ने मना कर दिया
takeover-host-offline = मुख्य कंप्यूटर ऑफ़लाइन है। पहले डिस्कनेक्ट करें, फिर इसे मुख्य कंप्यूटर बनाएँ
takeover-host-too-old = मुख्य कंप्यूटर पर RoamKey का पुराना वर्शन है, जो अपनी भूमिका किसी और को नहीं सौंप सकता
takeover-busy = मुख्य कंप्यूटर अपनी भूमिका किसी दूसरे कंप्यूटर को सौंप रहा है
follow-host-prompt = मुख्य कंप्यूटर ने अपनी भूमिका “{ $name }” को सौंप दी है। क्या आप उससे जुड़ना चाहते हैं?
