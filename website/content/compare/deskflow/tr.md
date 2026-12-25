---
title: RoamKey ile Deskflow karşılaştırması
description: RoamKey ve Deskflow ikisi de ücretsiz ve açık kaynaklıdır. Bu sayfa sistemleri, panoyu, şifrelemeyi, kurulumu ve bakımı karşılaştırır; Deskflow için kaynaklarla.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey ve Deskflow ikisi de tek klavye ve fareyi paylaşan ücretsiz, açık kaynaklı programlardır ve Deskflow da RoamKey gibi bağlantıyı varsayılan olarak şifreler[^dreadme]. Başlıca fark, kapsam ile kurulum arasındadır. Deskflow, FreeBSD ve Intel işlemcili Mac’ler dahil daha fazla sistem listeler ve Input Leap, Barrier ve Synergy 1 ile ağ uyumluluğunu belirtir[^dreadme]. RoamKey diğer bilgisayarları kendiliğinden bulur ve macOS ile Windows için imzalı yükleyicileri vardır. Deskflow, bu sistemlere veya bu uyumluluğa ihtiyacı olanlar içindir. RoamKey, Mac’leri, Windows PC’leri ve Wayland Linux masaüstleri olup adres yazmak istemeyenler içindir.

![RoamKey: İmleç bir Mac’ten bir Windows bilgisayara geçer, orada aynı klavyeyle metin yazılır ve imleç geri döner](/media/mac-windows.webp)

## Yan yana

| | RoamKey | Deskflow |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. Ücretli kademe yok. | Ücretsiz ve açık kaynaklı; OpenSSL istisnasıyla GPL-2.0 altında[^dreadme]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux kaynaktan derlenir: GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve wlroots tabanlı çoğu birleştirici. X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | Windows 10 v1809 veya üzeri. Projenin Apple silicon için derlemeleri için macOS 13 veya üzeri; Intel işlemcili Mac’ler veya yerel derlemeler için macOS 12 veya üzeri. Linux’ta sunucu ve istemci için libei 1.3+ ve libportal 0.8+, arayüz için Qt 6.7+ gerekir; bunu karşılamayan sistemler için README Flatpak önerir. FreeBSD resmen desteklenir. Wayland desteklenir; “Some features may be unavailable or broken on Wayland” notuyla[^dreadme]. |
| Hesap veya özel donanım | Hesap yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. | Doğrulanmadı. Okuduğumuz sayfalar ne bir hesaptan ne de özel donanımdan söz ediyor. |
| Pano ve dosyalar | Kopya başına 100 MiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Pano paylaşımı desteklenir[^dreadme]. Bir ayar pano boyutunu megabayt cinsinden sınırlar, bir başkası pano paylaşımını kapatır[^dconfig]. v1.27.0 notları Wayland için pano desteğini listeler[^d127]. Hangi biçimler, örneğin metin ve görseller: Doğrulanmadı. Dosya kopyalama veya sürükleme: Doğrulanmadı. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. Her bilgisayarın kendi sertifikası vardır. | TLS şifrelemesi varsayılan olarak etkindir[^dreadme]. `tlsEnabled` ayarının varsayılanı `true` değeridir[^dconfig]. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birini yerleşime sürükleyin. Yükleyiciler imzalıdır ve macOS uygulaması Apple tarafından noter onayından geçirilmiştir. | Bir arayüz ve düz metin bir yapılandırma dosyası; istemciye sunucunun IP adresi veya bilgisayar adı verilir[^dconfig]. Otomatik bulma yoktur ve proje bir tane geliştirmeyi düşünmüyor; Ekim 2024 itibarıyla doğru olarak işaretlenmiş bir wiki sayfasına göre[^forks]. Arayüz olmadan komut satırından çalıştırılabilir[^dwiki]. README, projenin noter onayı için bir Apple sertifikası kullanmadığı için macOS’un imzasız uygulamaları hasarlı olarak bildirdiğini ve Windows’ta Microsoft Visual C++ Redistributable’ın ayrıca kurulması gerektiğini söyler[^dreadme]. Bilgisayarları sürükleyerek yerleştirme: Doğrulanmadı. |
| Bakım | 0.19.2 sürümü, 2026-12-25 tarihinde yayımlandı. Herkese açık ilk sürüm, 2026-12-22 tarihli 0.19.0 sürümüydü. RoamKey kendini güncellemez. | Son sürüm v1.27.0, 2026-10-01 tarihinde yayımlandı[^dlatest]. “Continuous v1.27.0.38” adlı sürekli bir ön sürüm derlemesi 2026-12-23 tarihlidir[^dreleases]. Depo arşivlenmemiştir ve son gönderimi 2026-12-23 tarihindendir[^drepo]. |

## Deskflow’un daha iyi seçim olduğu durumlar

- **RoamKey’in kapsamadığı bir sisteme ihtiyacınız var.** Deskflow; Windows, macOS, Linux ve BSD türevi sistemleri anar, FreeBSD’yi resmen destekler ve Intel işlemcili Mac’leri macOS 12’den itibaren destekler[^dreadme]. RoamKey’in yükleyicisi yalnızca Apple silicon’lı Mac’ler ve 64 bit Windows için vardır.
- **Bilgisayarlarınızdan bazıları zaten ilgili bir program çalıştırıyor.** v1.17.0.96’dan itibaren Deskflow, Input Leap, Barrier ve Synergy 1 ile ağ uyumludur; Synergy 3 henüz uyumlu değildir[^dreadme]. RoamKey ile her bilgisayarın RoamKey çalıştırması gerekir.
- **Linux’ta kaynaktan derlemek istemiyorsunuz.** Kütüphane gereksinimlerini karşılamayan Linux sistemleri için Deskflow README’si Flatpak önerir[^dreadme]. RoamKey’in henüz Linux paketi yoktur.
- **Pano sınırını kendiniz belirlemek istiyorsunuz.** Deskflow’da megabayt cinsinden sayılan bir pano boyutu sınırı ayarı vardır[^dconfig]. RoamKey’de metin sınırı sabittir, kopya başına 100 MiB’tır ve daha uzun metin gönderilmez.
- **Uzun bir geçmişe değer veriyorsunuz.** Deskflow ilk kez 2001’de Chris Schoeneman tarafından Synergy olarak oluşturuldu[^dreadme]. Kod katkısı ve mali destek vererek onu destekleyen Synergy’nin resmi yukarı akış projesidir[^drel].

## RoamKey’in daha iyi seçim olduğu durumlar

- **Adres yazmak istemiyorsunuz.** RoamKey’de ana bilgisayar diğer bilgisayarları yerel ağda kendiliğinden bulur ve yeni bir bilgisayar, siz onu yerleşime sürükleyene kadar hiçbir şey almaz. Wikisine göre Deskflow’da otomatik bulma yoktur[^forks].
- **Ek adım gerektirmeden açılan yükleyiciler istiyorsunuz.** macOS için RoamKey uygulaması bir Developer ID ile imzalıdır ve Apple tarafından noter onayından geçirilmiştir; Windows yükleyicisi imzalıdır ve yönetici hakkı gerektirmez. Deskflow için README’deki noter onayı ve Visual C++ Redistributable notlarına bakın[^dreadme].
- **Linux masaüstleriniz Wayland çalıştırıyor.** RoamKey, GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve wlroots tabanlı çoğu birleştiricide Wayland altında hem denetleyebilir hem denetlenebilir ve pano metni orada çalışır. Deskflow README’si Wayland’in desteklendiğini ve bazı özelliklerin Wayland’de kullanılamayabileceğini ya da bozuk olabileceğini söyler[^dreadme]. RoamKey’in Linux’ta kendi sınırları vardır: henüz dosya kopyalama yok ve ne uzun metin ne de birden çok bilgisayarı yerleştirme orada sınandı.

![RoamKey: Ana bilgisayar penceresi: tuvalde bağlı bir bilgisayar ve altında, eklenmeyi bekleyen iki yeni bilgisayarın kartları](/media/window-allow.en.webp)

## Nasıl geçilir

Deskflow bir sunucu ve istemcilerle kurulur ve her istemciye sunucunun adresi verilir[^dconfig]. RoamKey’de girilecek adres yoktur: klavye ve farenin bulunduğu bilgisayar olan ana bilgisayarı seçersiniz ve diğerlerini o bulur.

1. RoamKey’i her bilgisayara [indirme sayfasından](/download/) ya da Linux’ta [kaynaktan derleyerek](/docs/building-from-source/) kurun.
2. [Başlarken](/docs/getting-started/) sayfasını izleyin: **Bunu ana bilgisayar yap**, ardından diğerlerini yerleşime sürükleyin.

Bir bilgisayar bulunamazsa RoamKey onu IP adresiyle de ekleyebilir; bkz. [Bilgisayar ekleme](/docs/adding-a-computer/). Diğer programlar [genel bakış](/compare/software-kvm-overview/) sayfasındadır.

[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Deskflow repository, configuration documentation, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, release notes of v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Deskflow wiki, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Deskflow wiki, home page, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Deskflow wiki, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: GitHub interface, latest release of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: GitHub interface, releases of Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: GitHub interface, Deskflow repository, <https://api.github.com/repos/deskflow/deskflow>.
