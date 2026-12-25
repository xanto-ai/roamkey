---
title: "Yazılım KVM programlarının karşılaştırması: RoamKey ve dokuz diğeri"
description: RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control ve ShareMouse için tek bir tablo.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Bu genel bakışın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Bu sayfa, tek klavye ve fareyi birkaç bilgisayarda çalıştırmanın on yolunu kapsar. Hangi sistemlerde çalıştıkları, ne kadar tuttukları ve nasıl kurulduklarıyla ayrışırlar. Tablo onları yan yana koyar, ardından gelen bölüm hangisinin hangi masaya uyduğunu söyler. RoamKey dışındaki bir program hakkındaki her ifadenin dipnotlarda, 2026-12-24 tarihinde okunmuş bir kaynağı vardır. Bir satıcı sayfası bir soruyu yanıtlamadığında tablo “Doğrulanmadı” der.

![RoamKey: Üç klavyeli ve üç fareli üç bilgisayar; setlerden ikisi masadan kalkar ve üç bilgisayar için biri yeter](/media/one-desk.webp)

## Tüm programlar tek tabloda

Her ad, tam karşılaştırmanın bulunduğu bir sayfaya götürür.

| Program | Fiyat ve lisans | İşletim sistemleri | Hesap veya özel donanım | Pano ve dosyalar | Şifreleme | Kurulum | Bakım |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Ücretsiz; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; X11 altında yalnızca denetlenen) | Hesap yok | Kopya başına 100 MiB’a kadar metin; macOS ve Windows’ta dosyalar; görsel yok | Her zaman açık | Kendiliğinden bulunur, ardından yerine sürüklenir | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Ücretli, ürüne ve kademeye göre; Synergy 3 için $49 ile $69 arası, bir kez ödenir, 2026-12-24 tarihinde gösterildiği gibi ABD doları cinsinden; 2026-12-25 tarihinde bazı ziyaretçilere aylık $5 tutarında bir abonelik de sunuldu[^spurchase] | Windows, macOS, Linux[^sfeatures] | Programın ilk başlatılışında etkinleştirilen kişisel lisans[^spurchase]; Synergy 4 Dragon’da erken erişim süresince etkinleştirme yok[^sfeatures] | Metin ve görseller; dosya aktarımı yalnızca Synergy 4 Dragon Plus ve Max’te[^sfeatures] | TLS kademeye bağlıdır; Synergy 1 Basic ve Synergy 3 Lite’ta yok[^sfeatures] | Synergy 3 ve Synergy 4 Dragon’da otomatik bulma; Synergy 1’de bir IP adresi[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Ücretsiz; OpenSSL istisnasıyla GPL-2.0[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Doğrulanmadı | Pano paylaşımı[^dreadme]; dosyalar: Doğrulanmadı | TLS, varsayılan olarak açık[^dreadme] | İstemcide girilen sunucu adresi[^dconfig]; otomatik bulma yok[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Ücretsiz; OpenSSL muafiyetiyle GNU GPL sürüm 2[^illicense] | Windows 10 ve 11, macOS 10.12 ve daha yenisi, Linux, FreeBSD, OpenBSD[^ilreadme] | Doğrulanmadı | Pano paylaşımı, Wayland’li Linux’ta yok[^ilreadme] | Doğrulanmadı | Ekranlar bir ızgaraya sürüklenir; istemcide sunucunun adresi[^ilreadme] | Depo Jul 26, 2026 tarihinde arşivlendi[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Ücretsiz; OpenSSL istisnasıyla GNU GPL sürüm 2[^blicense] | Windows 7, 8, 8.1, 10 ve 11, macOS, Linux, FreeBSD, OpenBSD; Wayland yok[^breadme] | Doğrulanmadı | Pano paylaşımı[^breadme] | v2.4.0’dan beri komut satırında varsayılan[^b240] | Ekranlar bir ızgaraya sürüklenir; istemcide sunucunun adresi[^breadme] | Artık bakımı yapılmıyor, diyor v2.4.0 notları[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Ücretsiz; GNU GPL sürüm 3[^lmlicense] | Linux (GNOME, KDE Plasma, wlroots tabanlı birleştiriciler), Windows, macOS; X11 yalnızca alan uçta[^lmreadme] | Hesap: Doğrulanmadı | Pano henüz desteklenmiyor[^lmreadme] | DTLS ile tüm trafik[^lmreadme] | Bilgisayar adı girilir, parmak izi yetkilendirilir[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Ücretsiz, Microsoft PowerToys’in parçası[^pt]; MIT License[^ptlicense] | Windows 11 veya 2004 sürümü ya da daha yenisi Windows 10; gereksinimler yalnızca Windows’u listeler[^ptinstall] | Hesap: Doğrulanmadı; en fazla 4 bilgisayar[^mwb] | Pano; bir seferde tek dosya, en fazla 100 MB[^mwb] | Doğrulanmadı | Bilgisayar adı ve güvenlik anahtarı elle girilir[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Fiyat: Doğrulanmadı; Flow uyumlu bir Logitech fare gerekir[^flow] | Windows 10 ve üzeri, macOS 14 ve üzeri[^flow]; Linux yok[^lplus] | Flow destekli Logitech fare[^flow]; en fazla 3 bilgisayar[^lplus] | Kopyala ve yapıştır ile metin, görseller ve dosyalar[^flow] | Şifreli, diyor önceki Logitech Options yazılımı hakkındaki bir makale[^lold]; Logi Options+ için: Doğrulanmadı | Aynı fareyle eşleştirilen bilgisayarlar kendiliğinden bulunur, diyor aynı makale[^lold] | Sürüm: Doğrulanmadı; destek makalesi 2026-11-26 tarihinde düzenlendi[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | macOS ve iPadOS’un parçası; destek sayfası bir fiyattan söz etmiyor[^uc] | macOS Monterey 12.4 veya üzeri, iPadOS 15.4 veya üzeri; yalnızca Mac’ler ve iPad’ler[^uc] | Her cihazda aynı Apple Hesabı; en fazla 3 cihaz[^uc] | İçerik kopyalama; cihazlar arasında sürükle ve bırak[^uc] | Doğrulanmadı | İmleci ekranın kenarından itin[^uc] | Bir sistem özelliği; destek sayfası ona kendine ait bir sürüm numarası vermiyor[^uc] |
| [ShareMouse](/compare/sharemouse/) | Kişisel kullanım için ücretsiz sürüm[^smhome]; ücretli sürümler Standard ve Professional[^smshop], fiyatlar: Doğrulanmadı | Windows 10/11, macOS 14-15, 26-27[^smdl]; Linux yok[^smfaq] | Hesap: Doğrulanmadı; 2 bilgisayar, Professional’da en fazla 9[^smshop] | Ücretli sürümler: biçimli metin, bitmap’ler, dosyalar ve klasörler[^smfeatures]; Free sürümü: yok[^smshop] | Parola ayarlandığında AES 128[^smnet]; yalnızca ücretli sürümler[^smshop] | Yerel ağdaki diğer kurulumlar kendiliğinden eklenir[^smnet] | 7.0.33, 12/15/2026 tarihinde yayımlandı[^smdl] |

Fiyatlar Amerika Birleşik Devletleri’ndeki bir ağdan okundu ve diğer bölgelerde farklı olabilir. Synergy kademeli üç ürün olarak[^sfeatures] ve ShareMouse üç sürüm olarak[^smshop] gelir; bu yüzden tek bir hücre her durumu içeremez. Bağlantılı sayfalar her ifade için ürünü, kademeyi veya sürümü adlandırır.

## Kim için hangisi

- **Yalnızca Mac’ler ve iPad’ler, tek bir Apple Hesabında, üç cihaz veya daha azı:** Universal Control. macOS ve iPadOS’un parçasıdır ve iPad’leri destekler[^uc].
- **Yalnızca Windows PC’ler, dört veya daha azı:** Microsoft PowerToys’in parçası olan Mouse Without Borders[^mwb].
- **Windows ve macOS’ta Flow destekli bir Logitech fare ve klavye:** Logi Options+ uygulamasının bir özelliği olan Logitech Flow[^flow].
- **Müşteri desteği olan bir şirket ya da öncelikli destek ve çok sayıda bilgisayara kurulumda yardım içeren iş lisansları:** Synergy[^sdeskflow].
- **FreeBSD ve Intel işlemcili Mac’ler dahil çok sayıda sistemde ücretsiz ve açık kaynaklı, ya da zaten ilgili bir program çalıştıran bilgisayarlar:** Input Leap, Barrier ve Synergy 1 ile ağ uyumlu olan Deskflow[^dreadme].
- **Dağıtımınızdan bir paketle Linux ve paylaşılan bir panoya ihtiyaç yok:** Lan Mouse[^lmreadme].
- **Panoda biçimli metin ve resimli Windows ve macOS, ücretli bir sürüm kabul edilebilir:** ShareMouse[^smfeatures].
- **Input Leap veya Barrier zaten kurulu ve ihtiyacınızı karşılıyor:** onda kalabilirsiniz, ama önce Input Leap’in arşiv bildirimini[^ilreadme] ve Barrier’ın bakım notunu[^b240] okuyun.
- **Mac’ler, Windows PC’ler ve Wayland Linux masaüstleri bir arada, ücretsiz, her zaman açık şifreleme ve yazılacak adres olmadan:** RoamKey.

![RoamKey: Ortasında bir Mac bulunan ana bilgisayar penceresi ve çevresinde dört bağlı bilgisayar: ikisi Windows, biri Linux ve biri de başka bir Mac](/media/window-cross.en.webp)

## RoamKey’in doğru seçim olmadığı durumlar

RoamKey her masaya uymaz ve bunu kurmadan önce bilmek daha iyidir.

- Telefonlar veya tabletler için bir sürüm yoktur.
- Görseller ve biçimli metin eşitlenmez; pano düz metin ve dosya taşır.
- X11 altında bir Linux bilgisayar denetlenebilir ama ana bilgisayar olamaz.
- Henüz Linux paketi ve Intel işlemcili Mac’ler için yükleyici yoktur; ikisi de kaynaktan derlenir.
- Dosya kopyalama Linux’ta henüz desteklenmiyor ve Windows’ta yenidir, daha fazla sınanması gerekir.
- RoamKey kendini güncellemez.

[Sistem desteği](/docs/os-support/) sayfasında tam liste vardır. Fikrin kendisi size yeniyse [Yazılım KVM nedir?](/guides/what-is-a-software-kvm/) yazısıyla başlayın. RoamKey’i denemek için [indirme sayfasına](/download/) gidin.

[^rk]: RoamKey README for version 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>; the release date is on the release page, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Synergy website, purchase page, <https://symless.com/synergy/purchase>.
[^sfeatures]: Synergy website, features by product and tier, <https://symless.com/synergy/features>.
[^sdownload]: Synergy website, download page, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy website, page about Synergy and Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: GitHub interface, latest release of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: GitHub interface, latest release of Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub interface, latest release of Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Lan Mouse repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse repository, license file, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: GitHub interface, latest release of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, installing PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: PowerToys repository, license file, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: GitHub interface, latest release of PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, Flow product page, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, article about Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, article "Logitech Flow" about the earlier Logitech Options software, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, the Logi Options+ article through the help center interface, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, article 102459 about Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: ShareMouse website, home page, <https://www.sharemouse.com/>.
[^smshop]: ShareMouse website, shop page with the edition table, <https://www.sharemouse.com/shop/>.
[^smdl]: ShareMouse website, download page, <https://www.sharemouse.com/download/>.
[^smfaq]: ShareMouse website, frequently asked questions, <https://www.sharemouse.com/faq/>.
[^smfeatures]: ShareMouse website, features, <https://www.sharemouse.com/features/>.
[^smnet]: ShareMouse documentation, network settings, <https://www.sharemouse.com/doc/settings/network/>.
