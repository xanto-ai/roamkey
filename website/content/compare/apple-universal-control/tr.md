---
title: RoamKey ile Apple Universal Control karşılaştırması
description: Universal Control, bir Mac’i aynı Apple Hesabındaki diğer Mac’lere ve iPad’lere bağlar. RoamKey, Mac’leri Windows ve Linux bilgisayarlara bağlar. Kaynaklarla bir karşılaştırma.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control, macOS ve iPadOS’a yerleşik bir ayardır. Onunla bir Mac’in klavyesi, faresi veya izleme dörtgeni, aynı Apple Hesabıyla oturum açmış yakındaki en fazla iki Mac’i veya iPad’i denetler[^uc]. RoamKey, Mac’leri Windows ve Linux bilgisayarlara bağlayan ayrı bir programdır ve hesap gerektirmez. Universal Control yalnızca Mac’leri ve iPad’leri olanlar içindir. RoamKey, bir Mac’in yanında bir Windows PC veya bir Linux bilgisayarın durduğu ya da Mac’lerin farklı hesaplara ait olduğu masalar içindir.

![RoamKey: İmleç bir Mac’ten bir Windows bilgisayara geçer, orada aynı klavyeyle metin yazılır ve imleç geri döner](/media/mac-windows.webp)

## Yan yana

| | RoamKey | Universal Control |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. | Sistemin parçasıdır: System Settings > Displays içinde açılır ve destek sayfasındaki kurulum adımları bir kurulum içermez. Destek sayfası bir fiyattan söz etmez[^uc]. Lisans koşulları: Doğrulanmadı. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux, Wayland masaüstleri için kaynaktan derlenir; X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. Telefonlar veya tabletler için sürüm yoktur. | macOS Monterey 12.4 veya üzeri ve iPadOS 15.4 veya üzeri. Mac’ler: 2017 veya sonrasından iMac ve iMac Pro ile iMac (Retina 5K, 27-inch, Late 2015); MacBook Air (13-inch, 2017) dışında 2016 veya sonrasından diğer Mac’ler. iPad’ler: her iPad Pro, iPad (6th generation) veya üzeri, iPad Air (3rd generation) veya üzeri, iPad mini (5th generation) veya üzeri. Sayfa yalnızca Mac’leri ve iPad’leri listeler; Windows’u veya Linux’u değil[^uc]. |
| Hesap veya özel donanım | Hesap yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. Bilgisayarlar aynı yerel ağdadır, kablolu veya Wi-Fi. Bilgisayar sayısında sınır yok. | Her cihaz, iki faktörlü kimlik doğrulamayla aynı Apple Hesabıyla oturum açmıştır. Cihazlar birbirinin 10 metre (30 feet) yakınındadır ve Bluetooth, Wi-Fi ve Handoff açıktır. iPad hücresel bağlantısını paylaşmıyor, Mac de internet bağlantısını paylaşmıyor olmalıdır. Bir Mac ve en fazla iki başka Mac veya iPad, toplam üç cihaz[^uc]. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | İçerik cihazlar arasında kopyalanabilir. Cihazlar arasında sürükle ve bırak desteklenir; örneğin Mac’ler arasında dosyalar veya bir iPad’de Files uygulamasına bir dosya; sürüklemenin çalışmadığı yerde Command-C ve Command-V kullanılabilir[^uc]. Panonun tam olarak neyi taşıdığı, örneğin resimleri ve dosyaları: Doğrulanmadı. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Doğrulanmadı. Destek sayfası şifrelemeden söz etmiyor[^uc]. |
| Kurulum | RoamKey’i her bilgisayara kurun ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin. | Yakındaki bir cihaza bağlanmak için imleci ekranın kenarından itin; sonra kendiliğinden yeniden bağlanabilir. Displays ayarlarında cihazların resimlerini sürükleyerek yerleştirin; bir iPad veya başka bir Mac solda, sağda veya altta olabilir; bir Mac’in ekranı ayrıca üstte de olabilir[^uc]. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. RoamKey kendini güncellemez. | macOS ve iPadOS’un bir özelliği; destek sayfası ona kendine ait bir sürüm numarası vermiyor ve yayım tarihi olarak July 15, 2026 gösteriyor[^uc]. |

## Universal Control’ün daha iyi seçim olduğu durumlar

- **Yalnızca Mac’leriniz ve iPad’leriniz var.** Universal Control, macOS ve iPadOS’un parçasıdır ve her cihazın ayarlarında açılır[^uc].
- **Cihazlardan biri bir iPad.** Universal Control iPad’leri destekler[^uc]. RoamKey bir masaüstü yazılımıdır ve tabletler veya telefonlar için sürümü yoktur.
- **Cihazlar arasında dosya ve fotoğraf sürüklüyorsunuz.** Universal Control, fare veya izleme dörtgeniyle cihazlar arasında sürükle ve bırakı destekler; örneğin bir iPad’de Files uygulamasına bir dosya[^uc]. RoamKey dosyaları yalnızca macOS veya Windows çalıştıran bilgisayarlar arasında sürükler, denetlenen bir bilgisayardan diğerine değil.
- **Mac’iniz eski.** Universal Control, Apple’ın listelediği Mac’lerde macOS Monterey 12.4’ten itibaren çalışır[^uc]. RoamKey yükleyicisi Apple silicon ve macOS 15 veya üzerini gerektirir.
- **Klavyelerden herhangi birini kullanmak istiyorsunuz.** Cihazlar bağlandıktan sonra hangisinin klavyesi, faresi veya izleme dörtgeni olursa olsun hepsinde çalışır[^uc]. RoamKey’de yalnızca ana bilgisayarın klavyesi ve faresi diğer bilgisayarlara geçer.
- **Üç veya daha az cihazınız var.** Universal Control bir Mac’i ve en fazla iki cihazı daha kapsar[^uc].

## RoamKey’in daha iyi seçim olduğu durumlar

- **Masada bir Windows PC veya bir Linux bilgisayar var.** RoamKey’in macOS ve Windows için yükleyicileri vardır ve Linux’ta kaynaktan derlenir; bu yüzden tek klavye ve fare bu sistemler arasında çalışır. [Bir Mac ile Windows arasında klavye ve fare paylaşma](/guides/share-keyboard-and-mouse-between-mac-and-windows/) rehberi kurulumu gösterir.
- **Mac’leriniz farklı hesaplarla oturum açmış.** Örneğin işten bir Mac ve kendinize ait bir Mac. RoamKey’de hesap yoktur: bilgisayarların yalnızca aynı yerel ağda olması gerekir.
- **Üçten fazla bilgisayarınız var.** RoamKey’de bilgisayar sayısında sınır yoktur. Onları bir tuvalde, istediğiniz yana yerleştirirsiniz ve imleç art arda birkaç bilgisayardan geçebilir.
- **Bluetooth’a bağlı kalmak istemiyorsunuz.** Universal Control, cihazlar birbirinin 10 metre yakınındayken Bluetooth, Wi-Fi ve Handoff’un açık olmasını gerektirir[^uc]. RoamKey, kablolu veya Wi-Fi, her yerel ağda çalışır.
- **Windows ile bir Mac klavyesi kullanıyorsunuz.** Bir Windows veya Linux bilgisayar için **Komut tuşunu Kontrol olarak kullan** açıkken Komut+C, V, A ve Z oraya Ctrl+C, V, A ve Z olarak ulaşır.

![RoamKey: Ortasında bir Mac bulunan ana bilgisayar penceresi ve çevresinde dört bağlı bilgisayar: ikisi Windows, biri Linux ve biri de başka bir Mac](/media/window-cross.en.webp)

RoamKey’in kendi sınırları da vardır: pano metni kopya başına 4 KiB’ta durur, resimler eşitlenmez ve uygulamanın her bilgisayara kurulması gerekir.

## Nasıl geçilir

Universal Control bir sistem ayarıdır; System Settings > Displays içinde bulunur[^uc].

1. RoamKey’i her bilgisayara [indirme sayfasından](/download/) kurun. Her Mac’te macOS ilk başlatmada Erişilebilirlik ve Giriş İzleme izinlerini vermenizi ister ve bir **RoamKey’i ayarla** penceresi sizi bunun içinden geçirir.
2. Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın.
3. Tanıdığınız her bilgisayarda **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin.

[Başlarken](/docs/getting-started/) ayrıntıları içerir ve [Sistem desteği](/docs/os-support/) her sistemde nelerin çalıştığını listeler. Diğer programlar [genel bakıştadır](/compare/software-kvm-overview/).

[^uc]: Apple Support, article 102459 about Universal Control, <https://support.apple.com/en-us/102459>.
