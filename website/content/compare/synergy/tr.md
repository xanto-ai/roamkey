---
title: RoamKey ile Synergy karşılaştırması
description: RoamKey ile Synergy’nin fiyat, lisans, sistemler, pano, dosyalar, şifreleme ve kurulum bakımından farkları; Synergy hakkındaki her ifade için bir kaynakla.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy, bilgisayarlar arasında tek klavye ve fareyi paylaşan ticari bir programdır. Synergy 1, Synergy 3 ve Synergy 4 Dragon olmak üzere üç ürün olarak satılır ve her birinin bilgisayar sayısını ve bazı özellikleri belirleyen kademeleri vardır[^features]. RoamKey, tek indirmesi olan ve kademesi bulunmayan özgür yazılımdır. Synergy, her sürümü test eden ve müşteri desteği sunan bir şirket isteyenler ya da uzun süreli destekli bir Linux dağıtımı kullananlar içindir[^sdeskflow]. RoamKey, Mac’ler, Windows PC’ler ve Wayland Linux masaüstleri için ücretsiz, açık kaynaklı ve şifrelemesi her zaman açık bir program isteyenler içindir.

İsimle ilgili bir not: şirket birkaç yıl Symless olarak anıldı ve adını Temmuz 2026’da yeniden Synergy olarak değiştirdi[^about]. Web sitesi hâlâ symless.com adresindedir ve alt bilgisi Synergy App Ltd adını verir[^shome]. İndirme sayfası üçüncü ürünü “Synergy 4 Dragon Beta” olarak adlandırır[^sdownload].

![RoamKey: Üç klavyeli ve üç fareli üç bilgisayar; setlerden ikisi masadan kalkar ve üç bilgisayar için biri yeter](/media/one-desk.webp)

## Yan yana

| | RoamKey | Synergy |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. Ücretli kademe yok ve bilgisayar sayısında sınır yok. | Ücretli. Kişisel lisans tek seferlik bir ödemedir[^purchase]. 2026-12-24 tarihinde Amerika Birleşik Devletleri’nden bir ziyaretçiye gösterilen fiyatlar, ABD doları cinsinden: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. 2026-12-25 tarihinde sayfa bazı ziyaretçilere, tüm Synergy ürünlerini kapsayan aylık $5 tutarında bir abonelik de sundu[^purchase]. Synergy 4 Dragon fiyatları: Doğrulanmadı. Sayfa para birimini ziyaretçinin ülkesine göre seçer; bu yüzden fiyatlar bölgeye göre farklıdır[^purchase]. Kademe bilgisayar sayısını belirler: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Lisans: Synergy, Synergy 1’in ve Synergy 3 ile Synergy 4 içindeki Core’un GPL 2.0 altında olduğunu belirtir[^sdeskflow]; Deskflow wikisi, Ekim 2024 itibarıyla doğru olarak işaretlenmiş bir listede Synergy 3’ü tescilli olarak verir[^forks]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux kaynaktan derlenir: GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve wlroots tabanlı çoğu birleştirici. X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | Windows 10 ve üzeri: Synergy 1 için x64 ve Arm, Synergy 3 ile Synergy 4 Dragon için x64. Üçü için de Apple silicon ve Intel’de macOS 12 ve üzeri. Linux: Synergy 1, x64 ve Arm’da Rocky 8 ve Ubuntu 22.04 dahil en geniş aralığı listeler; Synergy 3, x64 ve Arm’da deb, rpm, Arch ve Flatpak’i listeler; Synergy 4 Dragon, x64’te Debian 13, Fedora 43 ve üzeri, Ubuntu 26.04 ve Arch’ı listeler[^features]. Üçü de Wayland’de ve X11’de çalışır[^sdeskflow]. Satın alma sayfası Raspberry Pi OS’i de anar[^purchase]. |
| Hesap veya özel donanım | Hesap ve lisans anahtarı yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır ve bilgisayarlar aynı yerel ağdadır. | Satın alma sayfasındaki sistem gereksinimleri: bilgisayarlar aynı ağdadır ve her birinin kendi ekranı vardır. Kullanım için internet bağlantısı gerekmez. Kişisel lisans, program ilk kez sunucu veya istemci olarak başladığında etkinleştirilir; çevrimdışı ağlar için hesap bir çevrimdışı seri anahtar sunar[^purchase]. Synergy 4 Dragon erken erişimdedir ve bu sürede etkinleştirme yoktur[^features]. İndirme sayfasında hangi ürüne sahip olduğunuzu öğrenmek için bir oturum açma vardır[^sdownload]. Programı çalıştırmak için oturum açmış olmanız gerekip gerekmediği: Doğrulanmadı. |
| Pano ve dosyalar | Kopya başına 100 MiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Metin ve görseller, üç ürünün her kademesinde kopyalanıp yapıştırılır. Dosya aktarımı: Synergy 1 ve Synergy 3’te yok; Synergy 4 Dragon’da yalnızca Plus ve Max kademelerinde[^features]. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. Her bilgisayarın kendi sertifikası vardır. | Ürüne ve kademeye bağlıdır. TLS, Synergy 1 Pro’da, Synergy 3 Plus ve Max’te ve Synergy 4 Dragon’un her kademesinde vardır; orada varsayılan olarak açıktır. Synergy 1 Basic ve Synergy 3 Lite bunu içermez[^features]. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birini yerleşimde, masanızda durduğu yere sürükleyin. | Synergy 1’de otomatik bulma yoktur: bir IP adresi girersiniz. Synergy 3 ve Synergy 4 Dragon bilgisayarları kendiliğinden bulur[^features]. Bilgisayarların arayüzde sürüklenerek yerleştirilip yerleştirilmediği: Doğrulanmadı. |
| Bakım | 0.19.2 sürümü, 2026-12-25 tarihinde yayımlandı. Herkese açık ilk sürüm, 2026-12-22 tarihli 0.19.0 sürümüydü. RoamKey kendini güncellemez: yeni sürümler elle kurulur. | İndirme sayfası 2026-12-24 tarihinde şunları gösteriyordu: Synergy 1 v1.22.5 (December 16, 2026), Synergy 3 v3.9.1 (October 29, 2026), Synergy 4 Dragon Beta v4.2.0 (December 21, 2026)[^sdownload]. Synergy, üçünün de geliştirildiğini ve yeni özellikler ile düzeltmeler aldığını belirtir[^sdeskflow]. |

## Synergy’nin daha iyi seçim olduğu durumlar

- **Programın arkasında bir şirket istiyorsunuz.** Synergy kendini, açık kaynaklı proje Deskflow üzerine kurulu ticari ürün olarak tanımlar. Şirket sürümleri yayımlanmadan önce test eder ve müşteri desteği sunar; iş lisansları öncelikli destek, kilitli ayarlar ve onu çok sayıda bilgisayara kurmada yardım ekler[^sdeskflow]. RoamKey için hatalar ve sorular GitHub’daki konu listesine gider.
- **Uzun süreli destekli bir Linux dağıtımı kullanıyorsunuz.** Synergy 1 bu tür dağıtımları, örneğin Ubuntu 22.04 ve Rocky Linux 8’i destekler[^sdeskflow]. RoamKey’in henüz Linux paketi yoktur ve kaynaktan derlenir.
- **Linux bilgisayarlarınız X11 çalıştırıyor.** Synergy, üç ürünün de Wayland’in yanı sıra X11’de çalıştığını belirtir[^sdeskflow]. RoamKey’de X11 altındaki bir Linux bilgisayar yalnızca denetlenebilir.
- **Intel işlemcili bir Mac’iniz veya daha eski bir macOS’unuz var.** Synergy, Apple silicon’da ve Intel’de macOS 12 ve üzerini listeler[^features]. RoamKey yükleyicisi Apple silicon ve macOS 15 veya üzeri gerektirir; Intel işlemcili bir Mac’te RoamKey kaynaktan derlenir.
- **Bilgisayarlar arasında resim kopyalıyorsunuz.** Her Synergy kademesi metin ve görselleri kopyalayıp yapıştırır[^features]. RoamKey düz metni ve dosyaları eşitler, görselleri değil.
- **Önce denemek ve bir kez ödemek istiyorsunuz.** Kişisel lisanslar tek seferlik bir ödemedir; kart gerektirmeyen 30 günlük ücretsiz deneme ve 30 gün içinde geri ödeme vardır[^purchase].
- **Uzun bir geçmişe değer veriyorsunuz.** Synergy ilk kez 2001’de yayımlandı ve şirket onu 2008’de devraldı[^about].

## RoamKey’in daha iyi seçim olduğu durumlar

- **Ödemek veya bir kademe seçmek istemiyorsunuz.** RoamKey ücretsizdir ve her özellik tek indirmededir: şifreleme, pano eşitleme, dosya kopyalama ve her sayıda bilgisayar. Synergy’de kademe, bilgisayar sayısını ve Synergy 1 ile Synergy 3’te TLS’nin dahil olup olmadığını belirler[^features].
- **Bir Mac ile bir Windows PC arasında dosya kopyalıyorsunuz.** RoamKey, macOS ile Windows arasında dosya ve klasörleri kopyala ve yapıştır ile kopyalar; Windows’ta bu yenidir ve daha fazla sınanması gerekir. Synergy 1 ve Synergy 3 dosya aktarımı listelemez[^features]. Bkz. [Dosyaları kopyalama](/docs/copying-files/).
- **Hesap ve etkinleştirme istemiyorsunuz.** RoamKey’de oturum açılacak ve etkinleştirilecek bir şey yoktur. Synergy 1 veya Synergy 3 kişisel lisansı, program ilk başlatıldığında etkinleştirilir[^purchase]; Synergy 4 Dragon’da erken erişim süresince etkinleştirme yoktur[^features].
- **Yazılımın parasını şirketiniz ödüyor.** RoamKey’in herkes için tek bir lisansı vardır ve ayrı bir iş sürümü yoktur. Synergy için satın alma sayfası, bir şirket Synergy için ödeme yaptığında, bedelini geri ödediğinde, dağıttığında veya yönettiğinde bir Business lisansı gerektiğini, kendi paranızla ödüyorsanız, Synergy’yi iş için kullansanız bile, kişisel lisansın doğru olduğunu söyler[^purchase].

RoamKey’in burada önem taşıyan sınırları da vardır. 0.19.0 sürümü ilk herkese açık sürümüdür, görseller ve biçimli metin eşitlenmez ve Linux’ta henüz paket ve dosya kopyalama yoktur. Tam liste [Sistem desteği](/docs/os-support/) sayfasındadır.

## Nasıl geçilir

1. RoamKey’i klavye ve fareyi paylaşan her bilgisayara kurun. Yükleyiciler [indirme sayfasındadır](/download/); ayrıntılar [Kurulum](/docs/installation/) sayfasındadır.
2. RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Tanıdığınız her bilgisayarı yerleşime sürükleyin. [Başlarken](/docs/getting-started/) her adımı gösterir.
3. Kutucukları masanıza uyana kadar sürükleyin.

![RoamKey: “Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

RoamKey lisans anahtarı ve hesap gerektirmez; bu yüzden kurulacak başka bir şey yoktur. Diğer programlarla karşılaştırmak için [yazılım KVM programlarına genel bakış](/compare/software-kvm-overview/) sayfasına bakın.

[^features]: Synergy website, features by product and tier, <https://symless.com/synergy/features>.
[^purchase]: Synergy website, purchase page, <https://symless.com/synergy/purchase>.
[^sdownload]: Synergy website, download page, <https://symless.com/synergy/download>.
[^sdeskflow]: Synergy website, page about Synergy and Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Synergy website, about page, <https://symless.com/synergy/about>.
[^shome]: Synergy website, home page, <https://symless.com/synergy>.
[^forks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
