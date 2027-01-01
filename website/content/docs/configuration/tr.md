---
title: "RoamKey yapılandırma dosyası: config.toml açıklaması"
description: config.toml dosyasının nerede olduğu, kopyalayabileceğiniz bir örnek, dört paylaşım anahtarı, Komut tuşunu Kontrol olarak kullanma, değiştirici tuşla geçiş ve bağlantı adresleri.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Yapılandırma dosyasıyla ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey, başlarken `$XDG_CONFIG_HOME/roamkey/config.toml` dosyasını okur ve orada listelenen bilgisayarları yükler. `$XDG_CONFIG_HOME` varsayılan olarak `~/.config/` dizinidir; Windows’ta ayarlar `%LOCALAPPDATA%\RoamKey\` altındadır. Dosyayı oluşturmak için aşağıdaki örneği kopyalayın. Bir bağlantının seçenekleri ayarlar penceresinden de değiştirilebilir.

## Örnek yapılandırma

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

`position` değeri `left`, `right`, `top` veya `bottom` olabilir.

![config.toml içinde position, bir bilgisayarın ana bilgisayarın hangi yanında olduğunu belirtir: right yerine left yazıldığında kutucuğu diğer yanda olur](/media/config-file.webp)

`release_bind` içindeki tuş simgeleri [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs) dosyasındaki gibi adlandırılır. Bu adların değişmesi muhtemeldir.

## RoamKey’in kendi yazdığı anahtarlar

Tuvalde yapılan yerleşim, her bilgisayar için bir `[[arrangement.cell]]` içeren bir `[arrangement]` tablosuna kaydedilir (`fp`, `x`, `y`, `name`, `os`). Ana bilgisayar `x = 0, y = 0` konumundadır. RoamKey, yerleşim her değiştiğinde tabloyu yeniden yazar; her bilgisayar kendi sürümünü tutar ve ana bilgisayar onu yeniler. RoamKey çalışırken düzenlemeyin: böyle bir değişiklik geçerli olmaz ve üzerine yazılır.

RoamKey, ana bilgisayar ve katılma özelliklerini kullandığınızda birkaç anahtarı da kendiliğinden yazar:

- en üst düzeyde: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` ve `[arrangement]` tablosu;
- kendi oluşturduğu bağlantılarda: `fingerprint`, `managed`, `entered` ve `cell`.

Bunları normalde elle yazmazsınız. [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys) dosyasında anlatılırlar.

## Paylaşım varsayılanları

Her bağlantının dört paylaşım anahtarı vardır. Pano metni ve dosyalar ayrıdır: her yönün, bilgisayar başına kendi anahtarı vardır.

| Anahtar | Nerede | Anlamı |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | burada kopyaladığınız metin bu bilgisayara gider |
| `clipboard_receive` | `[[clients]]` | bu bilgisayarda kopyalanan metin buraya uygulanır |
| `file_send` | `[[clients]]` | burada kopyaladığınız veya sürüklediğiniz dosyalar bu bilgisayara gidebilir |
| `file_receive` | `[[clients]]` | bu bilgisayarda kopyalanan veya sürüklenen dosyalar buraya gelebilir |

Aynı dört anahtar her `[authorized_fingerprints."<fingerprint>"]` girdisinde de vardır. Orada `*_send`, “gelen bağlantısı üzerinden bu bilgisayara”, `*_receive` ise “bu bilgisayardan” anlamına gelir. İki ucun birlikte nasıl çalıştığı [Pano eşitleme nasıl çalışır](/docs/clipboard-sync/) sayfasında anlatılır.

- **Yeni bağlantılar.** Eklediğiniz bir bağlantı ve yetkilendirdiğiniz bir bilgisayar dört anahtar açık olarak başlar. Ayarlar penceresi bunları **Panoyu o bilgisayarla paylaş**, **O bilgisayardan gelen panoyu kabul et**, **Dosya gönder** ve **Dosya al** olarak gösterir. Zaten yetkili olan bir bilgisayarı yetkilendirmek yalnızca adını günceller; anahtarları değerlerini korur.
- **Mevcut girdiler.** Bir girdi, `config.toml` içindeki değerlerini korur.
- **Elle yazılmış dosyalar.** Eksik bir pano anahtarı kapalı sayılır. Eksik bir dosya anahtarı, aynı girdinin pano anahtarını izler: `file_send`, `clipboard_send` anahtarını; `file_receive` ise `clipboard_receive` anahtarını izler. RoamKey dosyayı ilk kaydettiğinde iki dosya anahtarını da açıkça, true veya false olarak yazar; böylece dosya anahtarları o andan itibaren bağımsızdır. `authorized_fingerprints` içindeki kısa `"<fingerprint>" = "name"` biçiminde her anahtar kapalıdır.

Bir anahtarı kapatmak hemen geçerli olur ve yeniden başlatmalarda korunur.

![Ayarlar penceresinde bir bağlantının dört paylaşım anahtarı: ikisi pano, ikisi dosyalar için, hepsi açık](/media/window-sharing.en.webp)

## Mac’te Komut tuşunu Kontrol olarak kullanma

Bir Mac’te her giden istemcinin isteğe bağlı bir **Komut tuşunu Kontrol olarak kullan** anahtarı vardır. Varsayılan olarak kapalıdır. Karşıdaki bilgisayar Windows veya Linux çalıştırıyorsa kullanışlıdır: Komut+C, V, A ve Z oraya Ctrl+C, V, A ve Z olarak ulaşır.

Bu bir değiş tokuş değil, tek yönlü bir takma addır. Fiziksel Control tuşu Control olarak çalışmayı sürdürür; Komut ise o istemci için artık karşıdaki bilgisayarın Super veya Windows tuşu gibi davranmaz. Dosyada `[[clients]]` girdisine `command_as_ctrl = true` yazın. Gönderen bilgisayar macOS çalıştırmıyorsa anahtar yok sayılır.

## Geçiş için değiştirici tuş isteme

Her giden istemcinin isteğe bağlı bir **Geçiş için değiştirici tuş iste** anahtarı vardır. Açıkken, seçilen değiştirici tuş basılı tutulmadıkça o istemcinin kenarına doğru hareket etmek hiçbir şey yapmaz. Tuş basılıyken geçiş, otomatik geçişle tamamen aynı davranır. Soldaki ya da sağdaki tuş işe yarar.

Ayarlar penceresinde Control, Alt/Option, Shift veya Super/Komut/Windows seçin. Dosyada `[[clients]]` girdisindeki ayarlar `require_crossing_modifier = true` ve `crossing_modifier = "control"`, `"alt"`, `"shift"` veya `"super"` biçimindedir. Varsayılan kapalıdır; bu yüzden mevcut istemciler otomatik geçişi korur.

Kenarda hangi değiştirici tuşların basılı tutulduğunu bildiren arka uçlarda RoamKey bunu, imleci kilitlemeden veya gizlemeden önce denetler. Engellenen bir geçiş bu durumda kısa bir yakalama ve bırakma olmadan yerel ekranın kenarında durur. Anahtar kapalıyken bu denetim tümüyle atlanır.

## Birden çok adresi olan bilgisayarlar

Birden çok adresi olan bir bilgisayar, örneğin aynı anda hem kablolu hem Wi-Fi’ye bağlı bir dizüstü, her arayüzün adresini mDNS üzerinden duyurur. RoamKey hepsini herhangi bir ayar olmadan bulur. Onları yarıştırıp önce bağlanan adresi kullanmak yavaş bir Wi-Fi yoluna düşebilir; bu yüzden seçim yapabilirsiniz.

Ayarlar penceresindeki **Bağlantı adresi** açılır listesi her adayı IP adresi, arayüz türü (Kablolu veya Wi-Fi) ve gecikmesiyle listeler. Arayüz türünü karşıdaki bilgisayar duyurur; gecikme hafif bir arka plan yoklamasından gelir. Açılır liste şunları sunar:

- **Otomatik**: mDNS üzerinden duyurulan birincil arayüzü tercih ederek tüm adayları yarıştırır. Kendiliğinden asla geçiş yapmaz.
- **En hızlı** (varsayılan): ulaşılabilir adaylar arasında en düşük gecikmelisini tercih eder ve onda kalır. Yalnızca etkin yol öldüğünde veya başka biri uzun süre çok daha hızlı olduğunda geçiş yapar. Geçiş yeniden bağlanmak demektir ve yeniden bağlanma imleci bu bilgisayara geri fırlatır. Bu yüzden RoamKey, imlecin o bilgisayara en son girdiği andan sonra bir saat bekler (bağlantı zaten değiştirilene kadar) ve bilgisayar başına en çok beş dakikada bir geçiş yapar. Bu mod, hiçbir yapılandırma gerektirmeden her ağda çalışır.
- **Belirli bir adres**: bağlantıyı yalnızca geçerli ağda o IP adresine sabitler. Sabitleme kalır (sessiz bir yedeğe geçiş yoktur). Ağın bir parmak izine (varsayılan ağ geçidinin MAC adresi) bağlıdır; bu yüzden evde yapılan bir sabitleme başka bir ağda bağlantıyı bozmaz. Orada RoamKey, temel `mode` değerine döner.

`mode`, `[[clients]]` girdisinde saklanır. Ağ başına sabitlemeler, ağ parmak iziyle anahtarlanan ve yalnızca sayısal IP adresleri içeren bir `network_locks` tablosunda saklanır. Bulunan adresler, gecikme ve arayüz etiketleri canlı durumdur ve saklanmaz.
