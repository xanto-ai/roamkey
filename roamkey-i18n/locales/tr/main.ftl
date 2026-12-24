# Turkish: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Bunu ana bilgisayar yap
home-hint = Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır
home-status-waiting = Ana bilgisayar bekleniyor…
home-no-network = Bir ağa bağlı değil
home-discovering = Yakındaki bilgisayarlar aranıyor…
home-found-count =
    { $n ->
        [one] { $n } bilgisayar bulundu
       *[other] { $n } bilgisayar bulundu
    }
home-found-awaiting =
    { $n ->
        [one] { $n } yeni bilgisayar bulundu; eklemek için yerleşime sürükleyin
       *[other] { $n } yeni bilgisayar bulundu; eklemek için yerleşime sürükleyin
    }
home-found-some-awaiting =
    { $m ->
        [one] { $n } yeni bilgisayar bulundu, { $m } tanesi eklenmeyi bekliyor
       *[other] { $n } yeni bilgisayar bulundu, { $m } tanesi eklenmeyi bekliyor
    }
home-none-new = Yakında yeni bilgisayar yok
home-troubleshoot-title = Başka bilgisayar bulunamadı
home-troubleshoot-1 = Bu bilgisayarla aynı ağda olduklarından emin olun
home-troubleshoot-2 = Onlarda RoamKey’in açık olduğundan emin olun
home-troubleshoot-3 = IP adresiyle de ekleyebilirsiniz
home-discover-button = Bul

## Host screen

host-pending-title = Eklenmeyi bekleyen bilgisayarlar
host-pending-admit = Ekle
host-pending-dismiss = Ekleme
host-pending-card-label = { $name }, eklenmeyi bekliyor. Eklemek için yerleşime sürükleyin ya da menü için Enter tuşuna basın
host-pending-drag-hint = Eklemek için yukarıdaki yerleşimin üzerinde bırakın; başka bir yerde bırakırsanız iptal edilir
host-pending-drop-hint = Kesikli çerçevenin olduğu yere eklemek için bırakın
host-connected-count =
    { $n ->
        [one] { $n } bağlı
       *[other] { $n } bağlı
    }
host-stop = Ana bilgisayar olmayı bırak
host-badge = Ana bilgisayar
host-owner-line = { $name } · { $addr }
host-details = Ayrıntılar…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Ana bilgisayara bağlı
controlled-hint = Klavye, fare, pano ve dosyalar paylaşılıyor
controlled-host-offline = Ana bilgisayar çevrimdışı
controlled-disconnect = Bağlantıyı kes

## Choosing and joining a host

choose-host-prompt = Yakında birkaç ana bilgisayar var. Birini seçin
choose-join = Katıl
stranger-host-prompt = “{ $name }” adlı ana bilgisayar bu bilgisayarı denetlemek istiyor. Öncekinin yerine ona katılmak ister misiniz?
stranger-host-decline = Katılma
reconnect-host = “{ $name }” adlı ana bilgisayara yeniden bağlan

## Settings

settings-open = Ayarlar
settings-ask-before-join = Bir ana bilgisayara katılmadan önce sor
settings-ask-before-join-hint = Açıkken bu bilgisayar, bir ana bilgisayar onu denetlemeden önce size sorar

## Main window and computer status

app-title = RoamKey
device-status-connected = Bağlı
device-status-connecting = Bağlanıyor…
device-status-offline = Çevrimdışı
device-status-disconnected = Bağlantı kesildi
device-status-waiting-confirm = Kabul etmesi bekleniyor
controlled-connecting = Ana bilgisayarın bağlanması bekleniyor
controlled-approve-hint = “{ $name }” üzerinde bu bilgisayarı yerleşime sürükleyin
device-status-waiting-approval = Eklenmeyi bekliyor
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Bilgisayarları masanızdaki yerleşime uygun şekilde sürükleyin
arrange-step-left = Sola taşı
arrange-step-right = Sağa taşı
arrange-step-up = Yukarı taşı
arrange-step-down = Aşağı taşı
arrange-identify = Belirle
arrange-remove = Sil
arrange-no-room = O tarafta yer yok
arrange-fit = Pencereye sığdır
arrange-remove-title = “{ $name }” silinsin mi?
arrange-remove-explain = Bilgisayar başlangıç ekranına geri döner. “Bul” düğmesine tıkladıktan sonra yeniden görünür ve onu yerleşime sürükleyerek yeniden ekleyebilirsiniz.
arrange-remove-cancel = Vazgeç
device-unreachable = Aradaki bir bilgisayar çevrimdışı olduğundan buna şu an ulaşılamıyor

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, ana bilgisayar
tile-position-right-below =
    { $n ->
        [one] { $m ->
            [one] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk altında
           *[other] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk altında
        }
       *[other] { $m ->
            [one] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk altında
           *[other] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk altında
        }
    }
tile-position-right-above =
    { $n ->
        [one] { $m ->
            [one] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk üstünde
           *[other] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk üstünde
        }
       *[other] { $m ->
            [one] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk üstünde
           *[other] ana bilgisayarın { $n } kutucuk sağında ve { $m } kutucuk üstünde
        }
    }
tile-position-left-below =
    { $n ->
        [one] { $m ->
            [one] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk altında
           *[other] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk altında
        }
       *[other] { $m ->
            [one] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk altında
           *[other] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk altında
        }
    }
tile-position-left-above =
    { $n ->
        [one] { $m ->
            [one] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk üstünde
           *[other] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk üstünde
        }
       *[other] { $m ->
            [one] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk üstünde
           *[other] ana bilgisayarın { $n } kutucuk solunda ve { $m } kutucuk üstünde
        }
    }
tile-position-right =
    { $n ->
        [1] ana bilgisayarın hemen sağında
       *[other] ana bilgisayarın { $n } kutucuk sağında
    }
tile-position-left =
    { $n ->
        [1] ana bilgisayarın hemen solunda
       *[other] ana bilgisayarın { $n } kutucuk solunda
    }
tile-position-below =
    { $n ->
        [1] ana bilgisayarın hemen altında
       *[other] ana bilgisayarın { $n } kutucuk altında
    }
tile-position-above =
    { $n ->
        [1] ana bilgisayarın hemen üstünde
       *[other] ana bilgisayarın { $n } kutucuk üstünde
    }

## Taking over as host

takeover-button = Bu bilgisayarı ana bilgisayar yap
takeover-in-progress = Devralınıyor…
takeover-failed-no-answer = Devralınamadı: ana bilgisayar yanıt vermedi
takeover-failed-denied = Devralınamadı: ana bilgisayar reddetti
takeover-host-offline = Ana bilgisayar çevrimdışı. Önce bağlantıyı kesin, sonra bu bilgisayarı ana bilgisayar yapın
takeover-host-too-old = Ana bilgisayar, devretmeyi desteklemeyen eski bir RoamKey sürümünü çalıştırıyor
takeover-busy = Ana bilgisayar, rolünü başka bir bilgisayara devrediyor
follow-host-prompt = Ana bilgisayar, rolünü “{ $name }” adlı bilgisayara devretti. Ona katılmak ister misiniz?
