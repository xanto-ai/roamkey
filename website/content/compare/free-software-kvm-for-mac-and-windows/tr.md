---
title: Mac ile Windows PC arasında çalışan ücretsiz yazılım KVM’leri
description: Mac ile Windows PC arasında tek klavye ve fareyi hangi ücretsiz programlar paylaştırır, hangisi neyi kopyalar ve şifreler, hangi adlar listeden düşer; kaynaklarla.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] ve Lan Mouse[^lmreadme] ücretsizdir, açık kaynaklıdır ve hem macOS’ta hem Windows’ta çalışır. ShareMouse’un da bu çift için kişisel kullanıma yönelik, paylaşılan panosuz ücretsiz bir sürümü vardır[^smshop]. RoamKey iki bilgisayar arasında düz metni ve dosyaları kopyalar; Mac yükleyicisi Apple silicon ve macOS 15 veya üzerini gerektirir. Deskflow panoyu da paylaşır ve Intel işlemcili Mac’leri de destekler[^dreadme]. Lan Mouse panoyu henüz paylaşmaz[^lmreadme].

![RoamKey: İmleç bir Mac’ten bir Windows bilgisayara geçer, orada aynı klavyeyle metin yazılır ve imleç geri döner](/media/mac-windows.webp)

## Bu çift için ücretsiz programlar

Tablo, aynı masada bir Mac ve bir Windows PC olduğunda önemli olan şeylere bakar. “Doğrulanmadı”, 2026-12-24 tarihinde okuduğumuz sayfaların soruyu yanıtlamadığı anlamına gelir.

| Program | Ücretsiz ne demek | Mac’te | PC’de | Kopyala ve yapıştır | Şifreleme |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Tamamı, GPL-3.0-or-later altında, evde ve işte | Apple silicon’lı macOS 15 veya üzeri; imzalı ve noter onayından geçirilmiş (notarized) yükleyici | 64 bit Windows 10 veya üzeri; imzalı yükleyici | Kopya başına 100 MiB’a kadar düz metin ve dosyalar; görsel yok | Her zaman açık[^rk] |
| [Deskflow](/compare/deskflow/) | Tamamı, OpenSSL istisnasıyla GPL-2.0 altında[^dreadme] | Apple silicon’da macOS 13 veya üzeri, Intel’de macOS 12 veya üzeri; uygulama noter onayından geçirilmemiş[^dreadme] | Windows 10 v1809 veya üzeri, ayrıca Visual C++ Redistributable[^dreadme] | Pano paylaşımı[^dreadme]; dosyalar: Doğrulanmadı | TLS, varsayılan olarak açık[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Tamamı, GNU GPL sürüm 3 altında[^lmlicense] | Intel ve ARM için paketler; uygulama noter onayından geçirilmemiş[^lmreadme]; en düşük macOS sürümü: Doğrulanmadı | Yükleyici veya `winget install lan-mouse`[^lmreadme]; en düşük Windows sürümü: Doğrulanmadı | Henüz değil[^lmreadme] | DTLS ile tüm trafik[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), Free sürümü | Kişisel kullanım, her biri tek ekranlı 2 bilgisayar[^smshop] | macOS 14-15 ve 26-27[^smdl] | Windows 10 ve 11[^smdl] | Free sürümünde yok[^smshop] | Free sürümünde yok: şifreleme, parola belirlenince açılır[^smnet]; parola koruması ise yalnızca ücretli sürümlerde var[^smshop] |

Input Leap ve Barrier ücretsizdir[^illicense][^blicense] ve ikisi de her iki sistemi de anar[^ilreadme][^breadme], ama hiçbiri artık geliştirilmiyor: Input Leap deposu 26 Temmuz 2026 tarihinde arşivlendi[^ilreadme], Barrier’ın son sürüm notları ise onun artık bakımının yapılmadığını söylüyor[^b240]. Onlarla yeni bir kurulum başlatmazdık. [Onların sayfası](/compare/input-leap-and-barrier/), zaten birini kullanıyorsanız ne yapacağınızı anlatır.

## Karşınıza çıkan ama uymayan adlar

Aynı aramada bu dört adla karşılaşabilirsiniz. Her biri kendi işini yapar, ama hiçbiri elinizdeki fareyle bir Mac ile bir Windows PC’yi bağlayan ücretsiz bir program değildir.

- **Mouse Without Borders** ücretsizdir[^ptlicense], ama sistem gereksinimleri yalnızca Windows’u listeler[^ptinstall]. İki Windows PC için [iyi bir adaydır](/compare/mouse-without-borders/).
- **Universal Control**, Mac’leri ve iPad’leri bağlar[^uc]. Bir Windows PC katılamaz.
- **Synergy** her iki sistemde de çalışır ve 30 gün ücretsiz denenebilir; sonrasında ücretli bir üründür. Örneğin Synergy 3 Lite, bir kez ödenen $49 tutar[^spurchase].
- **Logitech Flow**, Windows ile macOS arasında çalışır, ama Flow’u destekleyen bir fare gerektirir[^flow]. Zaten böyle bir fareniz varsa önce ona bakın.

## İki bilgisayarınız için hangisi

- **Apple silicon’lı bir Mac ve ikisi arasında dosya kopyalıyorsunuz:** RoamKey. Dosyaları ve klasörleri her iki yönde olağan kopyala ve yapıştır ile kopyalar. Bu, Windows’ta yenidir ve daha fazla sınanması gerekir.
- **Intel işlemcili bir Mac veya macOS 15’ten eski bir sürüm:** Deskflow; Intel’de macOS 12’den, Apple silicon’da macOS 13’ten itibaren[^dreadme]. RoamKey’in bu Mac’ler için yükleyicisi yoktur. Lan Mouse’un da Intel işlemcili Mac’ler için bir paketi vardır[^lmreadme].
- **Sık sık uzun metin parçaları kopyalıyorsunuz:** Deskflow. Pano sınırı megabayt cinsinden bir ayardır[^dconfig]. RoamKey kopya başına 100 MiB’a kadar düz metin alır, ama uzun metin kopyalama orada yenidir ve Windows’ta henüz sınanmadı.
- **Yalnızca imleç ve tuşlar önemli:** Lan Mouse bunu panosuz yapar[^lmreadme], ShareMouse’un Free sürümü de kişisel kullanım için aynısını yapar[^smshop].
- **İş bilgisayarı:** RoamKey, Deskflow veya Lan Mouse. Ücretsiz ShareMouse, bir şirkette kullanım ya da size para kazandıran iş için tasarlanmamıştır[^smfreeware].

## RoamKey’den burada ne beklemeli

RoamKey bizim kendi programımızdır. Mousehop’un değiştirilmiş bir sürümüdür; Mousehop ise lan-mouse’un bir çatalıdır (fork)[^rk]. Bu çift için sınırları şunlardır. Görseller ve biçimli metin eşitlenmez. Kendini güncellemez: her yeni sürümü siz indirirsiniz. 2026-12-22 tarihli 0.19.0 sürümü onun ilk herkese açık sürümüdür; bu yüzden geçmişi, 2001’e uzanan Deskflow’a göre[^dreadme] çok daha kısadır.

Karşılığında kurulacak şey azdır. İki bilgisayarda da açarsınız, klavye ve fare bulunan bilgisayarı ana bilgisayar olarak seçersiniz ve diğerini yerleşime sürüklersiniz. Normalde yazılacak adres yoktur; hesap da ücretli bir kademe de yoktur.

![RoamKey: “Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

[Mac ile Windows PC arasında klavye ve fare paylaşma](/guides/share-keyboard-and-mouse-between-mac-and-windows/) yazısı, macOS’un istediği izinler dahil adımları baştan sona anlatır. Yükleyiciler [indirme sayfasındadır](/download/).

[^rk]: RoamKey README for version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; the encryption is described in the guide, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Lan Mouse repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse repository, license file, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: ShareMouse website, shop page with the edition table, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse website, download page, <https://www.sharemouse.com/download/>.
[^smnet]: ShareMouse documentation, network settings, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: ShareMouse website, freeware policy, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, installing PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys repository, license file, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, article 102459 about Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Synergy website, purchase page, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, Flow product page, <https://www.logitech.com/en-us/software/flow.html>.
