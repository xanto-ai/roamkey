---
title: Pano eşitleme bilgisayarlarınız arasında nasıl çalışır
description: RoamKey’in pano eşitlemesinin neleri gönderdiği, her yön ve her bilgisayar için anahtar, parola yöneticilerinin nasıl dışarıda bırakılacağı ve sınırları.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Pano eşitlemeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Bir bilgisayarda metni kopyalayın, diğerinde yapıştırın: RoamKey, bağlı bilgisayarlar arasında panoyu her iki yönde eşitler. Kopya başına 100 MiB’a kadar düz metni kapsar; macOS ve Windows’ta ayrıca dosya ve klasörleri de. Yeni bağlantılarda açıktır ve her yön, her bilgisayar çifti için ayrı ayrı kapatılabilir.

![Mac’te kopyalanan metin, bir Windows bilgisayardaki pencereye yapıştırılıyor](/media/clipboard.en.webp)

## Neler eşitlenir

- macOS, Windows ve Linux’ta **metin**. Kopyaladığınız anda gönderilir.
- macOS ve Windows’ta **dosya ve klasörler**. Yalnızca yapıştırdığınızda gönderilirler; bkz. [Dosyaları kopyalama ve sürükleme](/docs/copying-files/).

Pano metni, yerleşimde ana bilgisayarın yanında olmayan bilgisayarlara da ulaşır. Hâlâ eklenmeyi bekleyen bir bilgisayar hiçbir şey almaz; bkz. [Bilgisayar ekleyin](/docs/adding-a-computer/).

## Her yön için bir anahtar

Her yön ayrı ayrı denetlenir ve pano metninin o yönde akması için iki uç da buna izin vermelidir.

| Yön | `config.toml` içindeki anahtar | Nerede | Ayarlar penceresinde |
| --- | --- | --- | --- |
| Giden | `clipboard_send` | her `[[clients]]` girdisi | **Panoyu o bilgisayarla paylaş** |
| Gelen | `clipboard_receive` | her `[authorized_fingerprints]` girdisi | **O bilgisayardan gelen panoyu kabul et** |

`clipboard_send` açıkken bu bilgisayarda kopyaladığınız şey o bilgisayara gider. `clipboard_receive` açıkken o bilgisayardan gelen pano metni bu bilgisayarın panosuna uygulanır.

![Panonun her yönünün kendi anahtarı vardır: biri kapalıyken kopyalar o yönde durur, diğer yönde yine de ulaşır](/media/clipboard-direction.webp)

Dosyaların kendi anahtar çifti vardır: aynı iki yerde `file_send` ve `file_receive`. Metin `clipboard_*` anahtarlarına, dosyalar `file_*` anahtarlarına göre değerlendirilir; bu yüzden dosyaları kapatmak metin eşitlemesini çalışır bırakır, tersi de geçerlidir. Her yönde iki uç da denetlenir.

Elle yazılmış bir `config.toml` dosyasında eksik bir pano anahtarı kapalı sayılır, eksik bir dosya anahtarı ise pano anahtarını izler. Yeni bağlantıların varsayılanları [Paylaşım varsayılanları](/docs/configuration/#sharing-defaults) bölümündedir.

## Denetlenen bir bilgisayardan pano

Yalnızca denetlenen bir bilgisayarın, onu denetleyen bilgisayar için bir `[[clients]]` girdisi yoktur. Yine de panosunu gönderebilir: kopyaları, denetleyenin mevcut gelen bağlantısı üzerinden geri gider. Bu yüzden ortadaki bir bilgisayar diğerlerini yönlendirebilir ve her bilgisayarı diğer her bilgisayarın istemcisi olarak yapılandırmanız gerekmez. İki uç da buna izin verir:

- **Denetlenen bilgisayar**: denetleyenin `[authorized_fingerprints]` girdisinde `clipboard_send = true` (ayarlar penceresinde: **Panoyu o bilgisayara geri gönder**).
- **Denetleyen**: o bilgisayarın `[[clients]]` girdisinde `clipboard_receive = true` (ayarlar penceresinde: **O bilgisayardan gelen panoyu kabul et**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Denetleyen metni uygular ve diğer pano eşlerine iletir; böylece tüm bilgisayarların panosu aynı olur. Denetlenen bilgisayardaki kopyalar yalnızca denetleyen bağlıyken gönderilir. Bağlantı yokken yapılan bir kopya kuyruğa alınmaz.

## Uygulamaları panodan uzak tutma

Bir hariç tutma listesi, pano içeriği asla iletilmemesi gereken uygulamaları işaretler; örneğin parola yöneticileri, hassas düzenleyiciler veya Apple Mesajlar. RoamKey, kopyalama anında en öndeki uygulamaya bakar.

Ayarlar penceresinde **Pano gizliliği → Yönet** seçeneğini açın. Orada, bu bilgisayarda o anda çalışan uygulamaların adı ve simgesiyle aranabilir bir seçici ve şu anda hariç tutulan uygulamaların, her biri tek tıkla kaldırılabilen bir listesi bulunur.

![“Pano gizliliği” penceresi: hariç tutulan iki uygulama ve bir tane daha eklemek için bir seçici](/media/window-clipboard-privacy.en.webp)

`config.toml` içinde liste `clipboard_suppress_apps` olup her sistem için ayrı bir yuvası vardır:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Her bilgisayar yalnızca kendi sisteminin yuvasını okur ve yazar, diğerlerine dokunmaz. Bu yüzden tek bir yapılandırma dosyası, örneğin bir dotfiles deposu aracılığıyla, bir bilgisayar kendi tanımlayıcılarını yanlış yuvaya yazmadan birkaç bilgisayarda kullanılabilir.

## macOS’ta otomatik hariç tutma

Listenize ek olarak macOS’taki RoamKey, [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/) türünü taşıyan pano içeriğini dışarıda bırakır. Bu, 1Password, Bitwarden, KeePassXC ve çoğu modern parola yöneticisinin kullandığı topluluk kuralıdır; bu yüzden kopyaları listede bir girdi olmadan hariç tutulur.

## Üç veya daha fazla bilgisayar

RoamKey’in gönderdiği her kopya, geldiği bilgisayarın sertifika parmak izini taşır. RoamKey her kopyanın kaynağını ve içeriğini 1 saniye hatırlar ve aynısını yeniden iletmez. Bu yüzden üç veya daha fazla bilgisayarda bir kopya başladığı yere geri dönmez: A’dan B’ye, oradan C’ye giden kopya A’ya dönmez.

## Uzun metin

Uzun metin kopyalama yenidir. Şimdiye kadar yalnızca macOS’ta sınandı; Windows’ta ve Linux’ta henüz sınanmadı.

Kısa metin, kopyalama duyurusuyla birlikte gider. Birkaç kilobayttan uzun metni ise diğer bilgisayar, dosyaların kullandığı aynı şifreli TCP bağlantısı üzerinden hemen alır. Bu, şu koşullarda çalışır:

- **İki bilgisayarda da uzun metni destekleyen bir sürüm gerekir.** Daha eski sürümlü bir bilgisayar kısa metinleri almaya devam eder.
- **TCP bağlantı noktasına ulaşılabilmelidir.** Numarası girdi için kullanılan UDP bağlantı noktasıyla aynıdır, varsayılan olarak `4252`; bkz. [Güvenlik duvarı ve bağlantı noktaları](/docs/command-line/#firewall-and-ports).
- **Yalnızca pano anahtarları geçerlidir.** Uzun metin, dosya anahtarlarına değil `clipboard_send` ve `clipboard_receive` anahtarlarına uyar.

Bir metin sınırı aştığında, bağlı bir bilgisayardaki sürüm uzun metin için fazla eski olduğunda ve uzun bir metin ulaşmadığında bir bildirim size haber verir. Yavaş bir aktarım sürerken bir bildirim metnin alındığını, sonraki de artık yapıştırabileceğinizi söyler. Windows ve Linux’ta bu bildirimler için RoamKey pencere sürecinin çalışıyor olması gerekir; yalnızca arka plan hizmeti çalışırken gösterilmezler ve günlük, metnini vermeden yalnızca bir bildirimin gösterilmediğini yazar.

Linux’ta uzun metnin kendine özgü bazı sınırları da vardır:

- Panoda uzun metin varken pano saniyede iki kez baştan sona okunur; çünkü Linux bir değişikliği fark etmenin ucuz bir yolunu sunmaz.
- Aynı uzun metni yeniden kopyalamak onu yeniden göndermez. Arada başka bir şey kopyalayın.
- Hariç tutma listesi metin okunduktan sonra denetlenir; bu yüzden uzun bir metni kopyaladıktan hemen sonra listedeki bir uygulamadan başka bir uygulamaya geçmeyin.
- X11 altında bazı programlar çok uzun metni yapıştıramayabilir. Belirleyici olan, X sunucusunun en büyük istek boyutudur; bu çoğunlukla 16 MiB dolayındadır.

## Sınırlar

- **Yalnızca metin ve dosyalar**, dosyalar da yalnızca macOS ve Windows’ta. Görseller ve biçimli metin (RTF, HTML) eşitlenmez; aynı anda birkaç biçim içeren bir pano da eşitlenmez.
- **Kopya başına en fazla 100 MiB metin.** Daha uzun metin gönderilmez ve bir bildirim bunu söyler. Kopyaladığınız bilgisayarın panosu etkilenmez.
- **Yalnızca UTF-8.** Geçersiz bayt dizileri reddedilir.
- **Çok hızlı kopyalar tek sayılabilir.** RoamKey bir değişikliği panoyu belirli aralıklarla denetleyerek fark eder, çünkü macOS’ta bunun için yerel bir olay yoktur. Bir denetim içinde, çok hızlı art arda yapılan iki kopya birleşebilir.
- **Önceki bir sürümden bağlantılar.** Yeni bilgisayarları henüz sormayan bir sürümde ana bilgisayarın kendiliğinden oluşturduğu bir bağlantı, imleç o bilgisayarın üzerine bir kez taşınana kadar pano metni almaz. Bkz. [RoamKey bağlantıyı nasıl şifreler](/docs/encryption/#connections-from-earlier-versions).
