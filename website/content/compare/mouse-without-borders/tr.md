---
title: "Mouse Without Borders ve bir Mac: RoamKey ile karşılaştırması"
description: Mouse Without Borders, gereksinimleri yalnızca Windows’u listeleyen PowerToys’in parçasıdır. macOS, Windows ve Linux’ta RoamKey ile nasıl karşılaştırıldığı, kaynaklarla.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders, Microsoft’un ücretsiz, açık kaynaklı yardımcı programlar kümesi olan Microsoft PowerToys içindeki bir araçtır[^pt]. Tek klavye ve fareyle en fazla dört bilgisayarı denetler[^mwb] ve PowerToys’in sistem gereksinimleri yalnızca Windows’u listeler[^ptinstall]. RoamKey macOS, Windows ve Linux’ta çalışır. Masadaki her bilgisayar Windows çalıştırıyorsa ve dört veya daha azsa Mouse Without Borders iyi bir seçimdir[^mwb]. RoamKey, ayrıca bir Mac’i veya bir Linux bilgisayarı olan ya da dörtten fazla bilgisayarı olan masalar içindir.

![RoamKey: İmleç bir Mac’ten bir Windows bilgisayara geçer, orada aynı klavyeyle metin yazılır ve imleç geri döner](/media/mac-windows.webp)

## Yan yana

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. | Microsoft PowerToys’in parçası olarak ücretsiz ve açık kaynaklı[^pt]. PowerToys MIT License altındadır[^ptlicense]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux, Wayland masaüstleri için kaynaktan derlenir; X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | Windows 11 ya da x64 veya ARM64 işlemcide Windows 10 sürüm 2004 (20H1, build 19041) veya daha yenisi. Gereksinimler yalnızca Windows’u listeler; sayfa macOS’tan veya Linux’tan söz etmez[^ptinstall]. |
| Hesap veya özel donanım | Hesap yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. Bilgisayar sayısında sınır yok. | Bir hesap gerekip gerekmediği: Doğrulanmadı; sayfa bundan söz etmez. İki bilgisayar bir güvenlik anahtarıyla bağlanır: anahtar bir bilgisayarda üretilir ve diğerinde, ilk bilgisayarın adıyla birlikte girilir. En fazla dört bilgisayar[^mwb]. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta her boyutta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Pano paylaşılır ve dosyalar makineler arasında aktarılır. Dosyalar panodan kopyalanır ve sınır 100 MB’tır. Kopyala ve yapıştır tek bir dosyayla çalışır, sürükle ve bırak da öyle; ağ dosyalarıyla çalışmaz. Klasörlerin ve birden çok dosyanın önce bir zip dosyasına konması gerekir[^mwb]. Pano üzerinden resimler: Doğrulanmadı. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Doğrulanmadı. Belgeler bir güvenlik anahtarını anlatır ve bağlantının şifreli olup olmadığını söylemez[^mwb]. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin. | PowerToys ayarlarında. Diğer bilgisayarın adını ve güvenlik anahtarını elle girersiniz, ardından cihaz simgelerini sıraya sürüklersiniz; yerleşim tek bir sıra veya 2’ye 2’lik bir ızgaradır. Kilit ekranını ve yükseltilmiş haklarla çalışan programları da denetlemesi için bir hizmet olarak kurulabilir; Microsoft bunun ek güvenlik riski getirdiği konusunda uyarır[^mwb]. Otomatik bulma: Doğrulanmadı. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. RoamKey kendini güncellemez. | PowerToys’in son sürümü, 2026-12-22 tarihinde yayımlanan “Release v0.103.3551” sürümüdür[^ptlatest]. Depo arşivlenmemiştir ve son gönderimi 2026-12-24 tarihindendir[^ptrepo]. Belge sayfası en son 2026-06-13 tarihinde güncellendi[^mwb]. |

## Mouse Without Borders’ın daha iyi seçim olduğu durumlar

- **Her bilgisayar Windows çalıştırıyor.** Mouse Without Borders Microsoft’tan gelir, hiçbir şeye mal olmaz ve PowerToys’in parçasıdır[^pt].
- **Tüm bilgisayarlarda aynı anda yazmak istiyorsunuz.** Bir kısayol aynı girdiyi her bilgisayara gönderir, bir başka kısayol hepsini kilitler[^mwb].
- **Kilit ekranına veya yükseltilmiş programlara ihtiyacınız var.** Bir hizmet olarak kurulduğunda Mouse Without Borders kilit ekranını ve yükseltilmiş haklarla çalışan programları denetler[^mwb].
- **ARM64 işlemcili bir Windows PC’niz var.** PowerToys x64 ve ARM64’ü listeler[^ptinstall]. Windows için RoamKey yükleyicisi bir x64 derlemesidir.
- **Dört bilgisayar ve bir seferde tek dosya sınırları içinde kalıyorsunuz.** Bu sınırlar içinde pano ve 100 MB’a kadar tek dosyalar kapsanır[^mwb].

## RoamKey’in daha iyi seçim olduğu durumlar

- **Masada bir Mac veya bir Linux bilgisayar var.** RoamKey’in macOS ve Windows için yükleyicileri vardır ve Linux’ta kaynaktan derlenir. Böylece tek klavye ve fare üç sistemde de çalışır. [Bir Mac ile Windows arasında klavye ve fare paylaşma](/guides/share-keyboard-and-mouse-between-mac-and-windows/) rehberi kurulumu gösterir.
- **Dörtten fazla bilgisayarınız var.** RoamKey’de bilgisayar sayısında sınır yoktur. Onları bir tuvalde, istediğiniz yana yerleştirirsiniz ve imleç art arda birkaç bilgisayardan geçebilir.
- **Klasörleri veya çok sayıda dosyayı kopyalıyorsunuz.** RoamKey, macOS ile Windows arasında bir dosyayı veya çok sayıda dosyayı ve tüm klasörleri, her boyutta kopyalar; yapıştırdığınızda gönderilirler. Windows’ta bu yenidir ve daha fazla sınanması gerekir. Bkz. [Dosyaları kopyalama](/docs/copying-files/).
- **Bağlantının şifreli olduğunu bilmek istiyorsunuz.** RoamKey klavye ve fare girdisini her zaman DTLS ile, dosyaları TLS ile şifreler ve her bilgisayarın kendi sertifikası vardır.
- **Adlar ve anahtarlar yazmak istemiyorsunuz.** Ana bilgisayar diğer bilgisayarları yerel ağda kendiliğinden bulur ve siz **İzin ver** düğmesine tıklayana kadar yeni bir bilgisayar hiçbir şey almaz.

RoamKey’in kendi sınırları da vardır: pano metni kopya başına 4 KiB’ta durur ve resimler eşitlenmez.

## Nasıl geçilir

Her bilgisayar Windows çalıştırıyorsa ve mevcut kurulum ihtiyacınızı karşılıyorsa değiştirmeye gerek yoktur. Masaya bir Mac katıldığında RoamKey, Windows PC’ler dahil her bilgisayara kurulur.

1. Yükleyicileri [indirme sayfasından](/download/) indirin. Windows yükleyicisi yönetici hakkı gerektirmez. İlk başlatmada Windows Güvenlik Duvarı’nda RoamKey için henüz bir kural yoksa RoamKey bir kez yönetici onayı ister ve bir kural ekler.
2. Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine, ardından diğerlerinin her birinde **İzin ver** düğmesine tıklayın. Bir Mac’te macOS önce Erişilebilirlik ve Giriş İzleme izinlerini vermenizi ister.

![RoamKey: Ana bilgisayar penceresi: bağlı bir bilgisayar ve aşağıdaki listede iki yeni bilgisayar, her birinde “Yoksay” ve “İzin ver” düğmesi](/media/window-allow.en.webp)

[Başlarken](/docs/getting-started/) her adımı içerir ve [genel bakış](/compare/software-kvm-overview/) diğer programları listeler.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installing PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys repository, license file, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub interface, latest release of PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: GitHub interface, PowerToys repository, <https://api.github.com/repos/microsoft/PowerToys>.
