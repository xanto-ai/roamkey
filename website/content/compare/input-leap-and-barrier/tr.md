---
title: RoamKey’in Input Leap ve Barrier ile karşılaştırması
description: Input Leap arşivlendi ve Barrier’ın artık bakımı yapılmıyor. Her iki programın neleri kapsadığı, her ifade için bir kaynakla ve RoamKey’in neyi farklı yaptığı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier ve Input Leap aynı aileden ücretsiz, açık kaynaklı programlardır: Barrier, Synergy 1.9 kod tabanından çatallandı[^breadme] ve Input Leap, Barrier’ı sürdüren kişilerin Barrier çatalıdır[^ilreadme]. Bugün RoamKey’den başlıca fark bakımdır. Input Leap deposu Jul 26, 2026 tarihinde arşivlendi ve salt okunurdur[^ilreadme]; Barrier v2.4.0 notları Barrier’ın artık bakımının yapılmadığını söyler[^b240]. İkisi de onları zaten çalıştıranlar ya da yeni programların kapsamadığı sistemleri olanlar için bir seçenek olarak kalır. RoamKey, güncel Mac’ler, Windows PC’ler ve Wayland Linux masaüstlerinde yeni bir şey kuranlar içindir.

![RoamKey: Üç klavyeli ve üç fareli üç bilgisayar; setlerden ikisi masadan kalkar ve üç bilgisayar için biri yeter](/media/one-desk.webp)

## Yan yana

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. | Ücretsiz ve açık kaynaklı. Lisans dosyası, OpenSSL’e izin veren bir muafiyetle GNU GPL sürüm 2’dir[^illicense]. | Ücretsiz ve açık kaynaklı. Lisans dosyası, OpenSSL istisnasıyla GNU GPL sürüm 2’dir[^blicense]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux, Wayland masaüstleri için kaynaktan derlenir; X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | Windows 10 ve 11; macOS 10.12 ve daha yenisi; Linux; FreeBSD; OpenBSD. 32 bit Windows yok[^ilreadme]. Wayland desteği v3.0.0 ile geldi; XWayland’in düzgün çalışmayacağı notuyla[^il300]. | Windows 7, 8, 8.1, 10 ve 11; arayüzü 10.12 Sierra veya daha yenisini gerektiren macOS; Linux; FreeBSD; OpenBSD. 32 bit Windows yok. Wayland desteklenmez: “As of late 2021, there is no expected completion date for Wayland support”[^breadme]. |
| Hesap veya özel donanım | Hesap yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. | Doğrulanmadı. Okuduğumuz sayfalar hiçbirinden söz etmiyor. | Doğrulanmadı. Okuduğumuz sayfalar hiçbirinden söz etmiyor. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Pano paylaşımı desteklenir, ama şu anda Wayland’li Linux’ta değil. Sürükle ve bırak Linux’ta çalışmaz[^ilreadme]. v3.0.0 bir pano boyutu sınırı ekledi ve X11 altında png, tiff, jpg ve webp resimleri kopyalanıp yapıştırılırken dönüştürme getirdi[^il300]. | Pano paylaşımı desteklenir. Sürükle ve bırak Linux’ta çalışmaz[^breadme]. v2.4.0, “improves drag and drop support on Windows when Barrier is being run as a portable app” olan `--drop-target` seçeneğini ekledi[^b240]. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Doğrulanmadı. Okuduğumuz README ve sürüm notları şifrelemenin varsayılan olarak açık olup olmadığını söylemiyor. | v2.4.0’dan beri şifreleme komut satırında varsayılandır: `--enable-crypto` varsayılan oldu ve `--disable-crypto` onu kapatır. SSL bağlantıları SHA256 parmak izleriyle onaylanır. İstemcilerin kimliğini doğrulama varsayılan olarak kapalıdır[^b240]. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin. | Sunucuda yeni bir ekranı ızgaraya sürükleyin; ekran adları büyük ve küçük harf dahil tam olarak eşleşmelidir. İstemcide sunucunun IP adresini girin ya da istendiğinde Bonjour veya otomatik yapılandırmayı kullanın. `--config` bir yapılandırma dosyası yükler[^ilreadme]. | Aynı adımlar: sunucuda ızgaraya sürüklenen ekranlar, istemcide sunucunun IP adresi veya Bonjour otomatik yapılandırması ve bir yapılandırma dosyası için `--config`[^breadme]. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. | Depo sayfası şöyle diyor: “This repository was archived by the owner on Jul 26, 2026. It is now read-only.”[^ilreadme] Son sürüm v3.0.3, 2025-06-13 tarihinde yayımlandı[^illatest]. Varsayılan daldaki son işleme: 2025-11-27[^ilcommits]. | v2.4.0 notları şöyle diyor: “Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.”[^b240] Son sürüm v2.4.0, 2021-11-01 tarihinde yayımlandı[^blatest]. Varsayılan daldaki son işleme: 2022-02-04[^bcommits]. Deponun kendisi arşivlenmemiştir[^brepo]. |

## Input Leap veya Barrier’ın daha iyi seçim olduğu durumlar

- **Zaten işinize yarıyorlar.** Kurulumunuz bugün çalışıyorsa sizi değişikliğe zorlayan bir şey yok. Önümüzdeki yıllar için birine güvenmeden önce tabloda alıntılanan Input Leap arşiv bildirimini[^ilreadme] ve Barrier bakım notunu[^b240] okuyun.
- **Eski bir sisteminiz var.** Barrier, Windows 7, 8 ve 8.1’i[^breadme], Input Leap ise macOS 10.12 ve daha yenisini[^ilreadme] listeler. RoamKey yükleyicileri 64 bit Windows 10 veya üzerini ya da Apple silicon’da macOS 15 veya üzerini gerektirir.
- **FreeBSD veya OpenBSD kullanıyorsunuz.** İki program da bunları listeler[^ilreadme][^breadme]. RoamKey macOS, Windows ve Linux’u kapsar.
- **Dağıtımınızdan bir paket istiyorsunuz.** Barrier README’si birçok dağıtımdaki paketlerin bir listesine işaret eder[^breadme]. RoamKey’in henüz Linux paketi yoktur ve kaynaktan derlenir.
- **X11 altında resim kopyalıyorsunuz.** Input Leap v3.0.0, X11 altında panodaki png, tiff, jpg ve webp resimleri için dönüştürme ekledi[^il300]. RoamKey düz metni ve dosyaları eşitler, görselleri değil.

## RoamKey’in daha iyi seçim olduğu durumlar

- **Güncel bir sürümü olan bir program istiyorsunuz.** RoamKey 0.19.0, 2026-12-22 tarihinde yayımlandı. Input Leap ve Barrier’ın durumu için yukarıdaki bakım satırına bakın[^ilreadme][^b240].
- **Linux masaüstünüz Wayland çalıştırıyor.** RoamKey, GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve wlroots tabanlı çoğu birleştiricide Wayland altında hem denetleyebilir hem denetlenebilir ve pano metni Linux’ta çalışır. Barrier Wayland’i desteklemez[^breadme] ve Input Leap şu anda Wayland’li Linux’ta panoyu paylaşmaz[^ilreadme].
- **Ekran adları ve adresler yazmak istemiyorsunuz.** RoamKey’de ana bilgisayar diğer bilgisayarları yerel ağda kendiliğinden bulur. Siz **İzin ver** düğmesine tıklayana kadar yeni bir bilgisayar hiçbir şey almaz.
- **Bir Mac ile bir Windows PC arasında dosya kopyalıyorsunuz.** RoamKey, macOS ile Windows arasında dosya ve klasörleri kopyalar; Windows’ta bu yenidir ve daha fazla sınanması gerekir. Bkz. [Dosyaları kopyalama](/docs/copying-files/).
- **Anahtarsız şifreleme istiyorsunuz.** RoamKey klavye ve fare girdisini her zaman DTLS ile, dosyaları TLS ile şifreler. [Şifreleme](/docs/encryption/) bunun neye karşı koruduğunu anlatır.

## Nasıl geçilir

Elinizdekine yakın kalmak istiyorsanız önce Deskflow’a bakın: README’si, v1.17.0.96’dan itibaren Deskflow’un Input Leap ve Barrier ile ağ uyumlu olduğunu belirtir[^dreadme]. Bkz. [RoamKey ile Deskflow karşılaştırması](/compare/deskflow/).

RoamKey ile her bilgisayarın RoamKey çalıştırması gerekir; bu yüzden tüm bilgisayarlar birlikte değişir:

1. RoamKey’i her bilgisayara [indirme sayfasından](/download/) kurun.
2. Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine, ardından diğerlerinin her birinde **İzin ver** düğmesine tıklayın. [Başlarken](/docs/getting-started/) ayrıntıları içerir.

Ekran adları gerekmez: her bilgisayar kendi adıyla görünür. Tüm programlar [genel bakışta](/compare/software-kvm-overview/) yer alır.

![RoamKey: Tuval üzerinde yan yana üç bilgisayar, her birinin kendi adı var, ana bilgisayar ortada](/media/window-three.en.webp)

[^ilreadme]: Input Leap repository, README and archive notice, <https://github.com/input-leap/input-leap>.
[^illicense]: Input Leap repository, license file, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, release notes of v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: GitHub interface, latest release of Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: GitHub interface, commits of Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Barrier repository, README, <https://github.com/debauchee/barrier>.
[^blicense]: Barrier repository, license file, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, release notes of v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: GitHub interface, latest release of Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: GitHub interface, commits of Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: GitHub interface, Barrier repository, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Deskflow repository, README, <https://github.com/deskflow/deskflow>.
