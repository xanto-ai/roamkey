---
title: RoamKey ile ShareMouse karşılaştırması
description: ShareMouse, kişisel kullanım için ücretsiz bir sürümü olan, Windows ve macOS için ticari bir yazılımdır. Sürümlerinin RoamKey ile nasıl karşılaştırıldığı, kaynaklarla.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse, Free, Standard ve Professional sürümleriyle gelen, Windows ve macOS için ticari bir yazılımdır[^shop][^dl]. RoamKey, tek bir sürümü olan, macOS, Windows ve Linux için ücretsiz, açık kaynaklı bir yazılımdır. ShareMouse, daha zengin bir pano, monitör özellikleri ve ana bilgisayarsız bir kurulum isteyen ve bunlar için ücretli bir sürümü kabul eden Windows ve macOS kullanıcıları içindir. RoamKey, işte ve Linux’ta da şifrelemesi her zaman açık tek bir ücretsiz program isteyenler içindir.

![RoamKey: Üç klavyeli ve üç fareli üç bilgisayar; setlerden ikisi masadan kalkar ve üç bilgisayar için biri yeter](/media/one-desk.webp)

## Yan yana

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. Ücretli kademe yok ve bilgisayar sayısında sınır yok. | Üç sürümlü ticari yazılım: Free, Standard ve Professional. Ücretli sürümler, ömür boyu geçerli ve 12 ay bakım içeren bir lisans için tek seferlik ödemedir; geri ödeme politikası yoktur[^shop]. Standard ve Professional fiyatları: Doğrulanmadı. Free sürümü kişisel kullanım içindir[^home]. Bilgisayar sayısı: Free 2, Standard 2, Professional en fazla 9[^shop]. İndirme tüm özellikleri 30 dakika, yeniden başlatmadan sonra bir 30 dakika daha deneyebilir[^dl]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux, Wayland masaüstleri için kaynaktan derlenir; X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | “ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27”[^dl]. Linux ile uyumlu değil, şu anda bunun için plan yok; iPhone, iPad veya Android yok[^faq]. |
| Hesap veya özel donanım | Hesap ve lisans anahtarı yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. | Bir hesap gerekip gerekmediği: Doğrulanmadı; okuduğumuz sayfalar bundan söz etmiyor. Ücretli sürümler, lisans etkinleştirilirken kısa bir internet bağlantısı gerektirir. ShareMouse yerel ağ içindir ve internet üzerinden kullanılamaz[^faq]. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Ücretli sürümlerde pano “formatted text, bitmaps, files and folders containing multiple files” taşır[^features]. Dosyalar ve klasörler sürüklenip bırakılabilir[^drag], Mac ile Windows arasında da[^shop]. Pano, kopyalama anında değil, hedef bilgisayarda ayrılmış bir yapıştırma kısayoluna bastığınızda aktarılır[^clip]. Free sürümünde pano paylaşımı ve dosya sürükle ve bırak yoktur[^shop]. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Şifreleme isteğe bağlı parola korumasıyla birlikte gelir[^features]. Bir parola ayarlamak, ağ verisinin AES 128 (CBC mode) şifrelemesini açar: klavye girdisi, fare koordinatları, pano aktarımı ve dosya iletimi[^net]. Parola koruması yalnızca Standard ve Professional’dadır[^shop]. |
| Kurulum | RoamKey’i her bilgisayarda açın ve klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın, ardından kutucukları masanıza uyacak şekilde sürükleyin. | Varsayılan olarak ShareMouse, yerel ağdaki diğer her ShareMouse kurulumunu kendiliğinden kuruluma ekler[^net]. Kendini “Zero configuration” olarak tanımlar ve monitör konumlarını kendisi bulur. Sabit bir ana bilgisayar yoktur: her bilgisayar diğerlerini denetleyebilir[^features]. Monitörleri elle yerleştirme: Doğrulanmadı. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. RoamKey kendini güncellemez. | İndirme sayfası Windows ve Mac için, ikisi de 12/15/2026 tarihinde yayımlanan 7.0.33 sürümünü gösterir[^dl]. |

## ShareMouse’un daha iyi seçim olduğu durumlar

- **Panoda biçimli metin, resim ve klasörler istiyorsunuz.** ShareMouse’un ücretli sürümleri biçimli metin, bitmap’ler, dosyalar ve klasörler taşır[^features]. RoamKey düz metni ve dosyaları eşitler, görselleri veya biçimli metni değil.
- **Herhangi bir klavyeden denetlemek istiyorsunuz.** ShareMouse’un sabit bir ana bilgisayarı yoktur; her bilgisayar diğerlerini denetleyebilir[^features]. RoamKey’de yalnızca ana bilgisayarın klavyesi ve faresi diğer bilgisayarlara geçer; başka bir bilgisayar **Bu bilgisayarı ana bilgisayar yap** ile rolü devralır.
- **Kendi kendine kurulmasını istiyorsunuz.** ShareMouse, yerel ağdaki diğer kurulumları kendiliğinden ekler[^net] ve monitör konumlarını bulur[^features].
- **Monitör özelliklerine ihtiyacınız var.** Sürüm tablosu, bir monitörü birkaç bilgisayar arasında paylaşmayı, bilgisayarları kilitlemeyi ve ekran koruyucularını birlikte başlatmayı ve uzaktaki bir Windows bilgisayara CTRL-ALT-DEL göndermeyi Professional sürümünde listeler[^shop].
- **Mac’iniz macOS 14 çalıştırıyor.** ShareMouse macOS 14-15 ve 26-27’yi listeler[^dl]. RoamKey yükleyicisi Apple silicon’da macOS 15 veya üzerini gerektirir.
- **Taşınabilir bir sürüm istiyorsunuz.** ShareMouse indirme sayfası Windows ve Mac için bir Portable Edition sunar[^dl].

## RoamKey’in daha iyi seçim olduğu durumlar

- **İşte kullanıyorsunuz.** RoamKey’in herkes için tek bir lisansı vardır. ShareMouse’un Free sürümü kişisel kullanıcılar içindir[^home]; toplamda ikiden fazla ekranda, bir şirkette veya kuruluşta, ücretli bir özellik kullanıldığında ya da işten gelir elde ettiğinizde ücretli bir sürüm gerekir[^freeware].
- **Her durumda şifreleme istiyorsunuz.** RoamKey klavye ve fare girdisini her zaman DTLS ile, dosyaları TLS ile şifreler. ShareMouse’ta şifreleme bir parola ayarlandığında başlar[^net] ve parola koruması ücretli sürümlere aittir[^shop].
- **Masada bir Linux bilgisayar var.** RoamKey Linux’ta kaynaktan derlenir ve Wayland masaüstlerini destekler. ShareMouse Linux ile uyumlu değildir[^faq].
- **Çok sayıda bilgisayarınız var.** RoamKey’de bilgisayar sayısında sınır yoktur. ShareMouse Professional en fazla 9’a, diğer iki sürüm 2’ye izin verir[^shop].
- **Kaynak kodunu okumak istiyorsunuz.** RoamKey, GPL-3.0-or-later lisansı altında özgür yazılımdır ve kodu herkese açıktır.

RoamKey’in kendi sınırları da vardır: pano metni kopya başına 4 KiB’ta durur ve Windows’a ve Windows’tan dosya kopyalama yenidir.

## Nasıl geçilir

RoamKey’in bir ana bilgisayarı vardır; bu yüzden önce klavye ve farenin hangi bilgisayarda olduğuna karar verin.

1. RoamKey’i her bilgisayara [indirme sayfasından](/download/) kurun.
2. Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın.
3. Tanıdığınız her bilgisayarda **İzin ver** düğmesine tıklayın. Yeni bir bilgisayar bu tıklamadan önce hiçbir şey almaz.
4. Kutucukları masanıza uyana kadar sürükleyin.

Sonradan başka bir klavyeden çalışmak için orada **Bu bilgisayarı ana bilgisayar yap** düğmesine tıklayın; yerleşim aynı kalır. Bkz. [Ana bilgisayarı değiştirme](/docs/changing-the-host/) ve [Pano eşitleme](/docs/clipboard-sync/). Diğer programlar [genel bakıştadır](/compare/software-kvm-overview/).

![RoamKey: Denetlenen bir bilgisayarın penceresi: ana bilgisayarına bağlı, “Bağlantıyı kes” ve “Bu bilgisayarı ana bilgisayar yap” düğmeleriyle](/media/window-member.en.webp)

[^home]: ShareMouse website, home page, <https://www.sharemouse.com/>.
[^shop]: ShareMouse website, shop page with the edition table, <https://www.sharemouse.com/shop/>.
[^freeware]: ShareMouse website, terms of the Free edition, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: ShareMouse website, download page, <https://www.sharemouse.com/download/>.
[^faq]: ShareMouse website, frequently asked questions, <https://www.sharemouse.com/faq/>.
[^features]: ShareMouse website, features, <https://www.sharemouse.com/features/>.
[^clip]: ShareMouse website, clipboard sharing, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: ShareMouse documentation, drag and drop, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: ShareMouse documentation, network settings, <https://www.sharemouse.com/doc/settings/network/>.
