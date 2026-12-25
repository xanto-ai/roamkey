---
title: RoamKey ile Logitech Flow karşılaştırması
description: Logitech Flow, Windows ve macOS’ta Flow uyumlu Logitech farelerle çalışır. Tek bir bilgisayarın klavyesini ve faresini paylaşan RoamKey ile nasıl karşılaştırıldığı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow, Logi Options+ uygulamasının bir özelliğidir. Flow destekli bir Logitech fareyi ve onunla birlikte Flow destekli bir Logitech klavyeyi, Windows veya macOS çalıştıran bilgisayarlar arasında taşır[^flow]. RoamKey, tek bir bilgisayara bağlı klavyeyi ve fareyi, yani ana bilgisayarınkini, paylaşan ücretsiz bir programdır ve Linux’ta da çalışır. Logitech Flow, zaten uyumlu Logitech cihazlarına sahip olan ve iki ya da üç bilgisayarı olanlar içindir[^lplus]. RoamKey, Flow destekli cihazı olmayanlar, bir Linux bilgisayarı olanlar veya daha fazla bilgisayarı olanlar içindir.

![RoamKey: Sıradan bir fare, dikey bir fare ve bir dokunmatik yüzey sırayla kullanılır ve her biriyle imleç diğer bilgisayara geçer](/media/any-mouse.webp)

## Yan yana

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. | Fiyat: Doğrulanmadı. Ürün sayfası indirmeyi sunuyor ve bunun için bir fiyat belirtmiyor. Flow uyumlu bir Logitech fare gerekir[^flow]. Lisans koşulları: Doğrulanmadı. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux, Wayland masaüstleri için kaynaktan derlenir; X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | Flow sayfası Windows 10 ve üzerini, macOS 14 ve üzerini listeler[^flow]. Logi Options+’ın Linux derlemesi yoktur: “There is currently no native Linux build.”[^lplus] |
| Hesap veya özel donanım | Hesap yok. RoamKey, ana bilgisayara bağlı klavyeyi ve fareyi paylaşır. Bilgisayar sayısında sınır yok. | Her bilgisayarla kendi kanalında eşleştirilmiş, Flow destekli bir Logitech fare; klavyenin onu izlemesi için Flow destekli bir Logitech klavye; her bilgisayarda Logi Options+, hepsi aynı ağda[^flow]. En fazla üç bilgisayar[^lplus]: farenin kaç Easy-Switch cihazı desteklediğine bağlı olarak iki veya üç[^lold] ve ürün sayfası ikiden söz eder[^flow]. Ayarları yedeklemek için bir Logi ID ile oturum açılması önerilir ve çevrimdışı yükleyici, Logitech’in buluta bağlı özellikler arasında saydığı Flow’u içermez[^lplus]. Flow için oturum açmanın gerekip gerekmediği: Doğrulanmadı. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Metin, görseller ve dosyalar bilgisayarlar arasında kopyala ve yapıştır ile aktarılabilir[^flow]. Dosyaları bir bilgisayardan diğerine sürüklemek desteklenmez; Ekim 2022’de en son düzenlenmiş, önceki Logitech Options yazılımı hakkındaki bir makaleye göre[^lold]. Bunun Logi Options+ için hâlâ geçerli olup olmadığı: Doğrulanmadı. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Önceki Logitech Options yazılımı hakkındaki makale, bilgisayarların 59866 numaralı TCP bağlantı noktasında güvenli bir eşler arası ağ kurduğunu ve üzerinden gönderilen tüm trafiğin şifrelendiğini söyler[^lold]. Bu ifadenin Logi Options+’ı da kapsayıp kapsamadığı: Doğrulanmadı. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin. | Önceki Logitech Options yazılımı hakkındaki makaleye göre: aynı fareyle eşleştirilen bilgisayarlar kendiliğinden bulunur, bir Logitech bulut hizmeti bir yönlendirici veya güvenlik duvarı arkasındaki bilgisayarların bulunmasına yardım eder, ilk bağlantı internet erişimi gerektirir ve bilgisayarlar arayüzde sürüklenerek yerlerine konur[^lold]. Logi Options+ makalesi tıpatıp aynı Wi-Fi veya kablolu ağ alt ağını ister ve bir bilgisayar uykudayken ya da kilit ekranını gösterirken Flow’un duraklatıldığını söyler[^lplus]. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. RoamKey kendini güncellemez. | Logi Options+ hakkındaki destek makalesi en son 2026-11-26 tarihinde düzenlendi[^lplusapi]. Logi Options+’ın güncel sürümü ve yayım tarihi: Doğrulanmadı. |

## Logitech Flow’un daha iyi seçim olduğu durumlar

- **Zaten Flow uyumlu Logitech cihazları kullanıyorsunuz.** Ürün sayfasının öne çıkardığı MX fareler gibi Flow destekli bir fareyle Logitech Flow üç adımda kurulur: Logi Options+’ı her bilgisayara kurun, fareyi her biriyle eşleştirin ve onları aynı ağa bağlayın[^flow].
- **Bilgisayarlar arasında resim kopyalıyorsunuz.** Logitech Flow metni, görselleri ve dosyaları kopyala ve yapıştır ile aktarır[^flow]. RoamKey düz metni ve dosyaları eşitler, görselleri değil.
- **Bilgisayarlarınız yalnızca Windows ve macOS çalıştırıyor ve iki ya da üç tane.** Logitech, Flow’u aynı yerel ağdaki en fazla üç Windows ve macOS bilgisayarını denetleyen bir özellik olarak tanımlar[^lplus].
- **Mac’iniz macOS 14 çalıştırıyor.** Logitech Flow sayfası macOS 14 ve üzerini listeler[^flow]. RoamKey yükleyicisi Apple silicon’da macOS 15 veya üzerini gerektirir.

## RoamKey’in daha iyi seçim olduğu durumlar

- **Flow destekli cihazlarınız yok.** RoamKey, ana bilgisayara bağlı klavyeyi ve fareyi paylaşır ve onlar o tek bilgisayara bağlı kalır.
- **Masada bir Linux bilgisayar var.** RoamKey Linux’ta kaynaktan derlenir ve Wayland masaüstlerini destekler. Logi Options+’ın Linux derlemesi yoktur[^lplus].
- **Üçten fazla bilgisayarınız var.** RoamKey’de bilgisayar sayısında sınır yoktur. Onları bir tuvalde, istediğiniz yana yerleştirirsiniz ve imleç art arda birkaç bilgisayardan geçebilir.
- **Her şeyin yerel ağda kalmasını istiyorsunuz.** RoamKey’de hesap yoktur ve yalnızca yerel ağda, aradaki bir sunucu olmadan çalışır.
- **Kaynak kodunu okumak istiyorsunuz.** RoamKey, GPL-3.0-or-later lisansı altında özgür yazılımdır ve kodu herkese açıktır.

RoamKey’in kendi sınırları da vardır: pano metni kopya başına 4 KiB’ta durur ve resimler eşitlenmez.

## Nasıl geçilir

RoamKey’de klavye ve fare tek bir bilgisayara, ana bilgisayara bağlı kalır ve RoamKey onların girdisini yerel ağ üzerinden diğerlerine taşır.

1. RoamKey’i her bilgisayara [indirme sayfasından](/download/) kurun.
2. Klavyeyi ve fareyi en çok oturduğunuz bilgisayara bağlı bırakın. Orada **Bunu ana bilgisayar yap** düğmesine tıklayın.
3. Diğer bilgisayarların her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin.

![Henüz hiçbir şey bağlanmadan önce RoamKey penceresi: bilgisayarın adı ve adresi ile “Bunu ana bilgisayar yap” düğmesi](/media/window-home.en.webp)

[Başlarken](/docs/getting-started/) her adımı anlatır ve [Ana bilgisayarı değiştirme](/docs/changing-the-host/) başka bir bilgisayarın rolü nasıl devraldığını gösterir. Diğer programlar [genel bakıştadır](/compare/software-kvm-overview/).

[^flow]: Logitech, Flow product page, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, article about Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, article "Logitech Flow" about the earlier Logitech Options software, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; the date of its last edit is in the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, the same Logi Options+ article through the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
