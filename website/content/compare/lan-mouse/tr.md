---
title: RoamKey ile Lan Mouse karşılaştırması
description: RoamKey, bir Lan Mouse çatalı olan Mousehop’un değiştirilmiş bir sürümüdür. İki programın neyi paylaştığı, nerede ayrıştığı ve hangisinin hangi masaya uyduğu.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu karşılaştırmanın başlığı, RoamKey logosunun yanında
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey ve Lan Mouse kökleri paylaşır: RoamKey, kendisi de lan-mouse çatalı olan Mousehop’un değiştirilmiş bir sürümüdür[^roamkey]. RoamKey iki projeyle de bağlantılı değildir, onlar tarafından desteklenmez ve onlara bağlanamaz. Başlıca fark, üstüne nelerin eklendiğidir. RoamKey bilgisayarları kendiliğinden bulur, istenen sayıda bilgisayarı bir tuvalde yerleştirir ve pano metnini ile dosyaları eşitler; Lan Mouse’un birkaç Linux dağıtımında paketleri vardır ve panoyu henüz desteklemez[^lmreadme]. Lan Mouse, özellikle Linux’ta özgün projeyi isteyenler içindir. RoamKey, ayrıca kopyala ve yapıştırın gerektiği, Mac’ler ve Windows PC’lerden oluşan karma masalar içindir.

## İkisinin ortak noktaları

İkisi de GPL, sürüm 3 altında özgür yazılımdır[^lmlicense]. İkisi de klavye ve fare girdisini DTLS ile şifreler ve Lan Mouse README’si RoamKey rehberiyle aynı notu taşır: zamanlama yan kanal saldırılarına karşı şu anda herhangi bir önlem yoktur[^lmreadme]. İkisi de aynı Linux masaüstlerini listeler ve ikisinde de X11 altındaki bir Linux bilgisayar yalnızca alan uçta olabilir[^lmreadme]. İkisinin de bir komut satırı arayüzü ve bir arka plan modu vardır[^lmreadme].

## Yan yana

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Fiyat ve lisans | Ücretsiz. GPL-3.0-or-later. | Ücretsiz ve açık kaynaklı. Lisans dosyası GNU GPL sürüm 3’tür[^lmlicense] ve `Cargo.toml` `GPL-3.0-or-later` belirtir[^lmcargo]. |
| İşletim sistemleri | Apple silicon’lı macOS 15 veya üzeri ve 64 bit Windows 10 veya üzeri için yükleyiciler. Linux kaynaktan derlenir: GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve wlroots tabanlı çoğu birleştirici. X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. | GNOME >= 45; KDE Plasma >= 6.1; Sway (>= 1.8), Hyprland ve Wayfire dahil wlroots tabanlı çoğu birleştirici; Windows; macOS. X11’de yalnızca girdi uygulama vardır; bu yüzden yalnızca alan uçta olabilir. README, macOS uygulamasının Apple tarafından noter onayından geçirilmediğini söyler. Ayrıca başka bir yazarın, uzaktan kumanda olarak kullanılabilen, Android ve iOS için bir kavram kanıtı uygulamasını da anar[^lmreadme]. En düşük Windows ve macOS sürümleri: Doğrulanmadı. |
| Hesap veya özel donanım | Hesap yok. Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. | Bir hesap gerekip gerekmediği: Doğrulanmadı. Bağlantı, arayüzdeki **Authorize** ile diğer bilgisayarın sertifika parmak izi yetkilendirilerek kurulur[^lmreadme]. |
| Pano ve dosyalar | Kopya başına 4 KiB’a kadar düz metin. macOS ve Windows’ta dosya ve klasörler (Windows’ta yeni, daha fazla sınanması gerekiyor; Linux’ta henüz yok). Görseller ve biçimli metin eşitlenmez. | Pano henüz desteklenmiyor: “Clipboard support”, README’deki yol haritasında açık bir maddedir[^lmreadme]. Dosya aktarımı: Doğrulanmadı; README ondan söz etmiyor. |
| Şifreleme | Her zaman açık: klavye ve fare girdisi için DTLS, dosyalar için TLS. | Tüm ağ trafiği, WebRTC.rs’in DTLS uygulamasıyla şifrelenir[^lmreadme]. |
| Kurulum | Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerleri kendiliğinden bulunur; her birinde **İzin ver** düğmesine tıklayın. Kutucukları istediğiniz yana, istediğiniz sayıda sürükleyin. IP adresiyle bilgisayar eklemek yedek yoldur. | Arayüzde **Add** düğmesine tıklayın ve diğer bilgisayarın bilgisayar adını girin; alan bilgisayar parmak izini yetkilendirir. `$XDG_CONFIG_HOME/lan-mouse/config.toml` yapılandırma dosyasında sol, sağ, üst ve alt konumları vardır. Bir komut satırı arayüzü ve bir arka plan modu, `lan-mouse daemon`, vardır. UDP 4242 numaralı bağlantı noktası ya da seçtiğiniz bağlantı noktası güvenlik duvarında açık olmalıdır[^lmreadme]. Otomatik bulma: Doğrulanmadı. |
| Bakım | 0.19.0 sürümü, 2026-12-22 tarihinde yayımlandı ve ilk herkese açık sürümdür. | 2026-12-24 tarihinde saat 15:23 UTC’de GitHub’daki son sürüm, 2026-06-12 tarihinde yayımlanan v0.11.0 idi[^lmlatest]; bir öncekisi olan v0.10.0, 2024-11-07 tarihlidir[^lmreleases]. Depoda ayrıca, 2026-12-24 tarihli, 12:48 UTC’deki ve “chore: Release” iletili bir işlemde v0.12.0 etiketi[^lmtags][^lmcommits] vardır ve crates.io en yeni kararlı sürüm olarak 0.12.0’ı gösteriyordu[^lmcrates]. O sırada GitHub’daki sürüm listesi v0.12.0’ı içermiyordu[^lmreleases]. Depo arşivlenmemiştir ve son gönderimi 2026-12-24 tarihindendir[^lmrepo]. |

## Lan Mouse’un daha iyi seçim olduğu durumlar

- **Linux için bir paket istiyorsunuz.** Lan Mouse resmi Arch deposunda, nixpkgs’te ve Fedora için Terra deposunda bulunur ve Windows’ta winget ile kurulabilir[^lmreadme]. RoamKey’in henüz Linux paketi yoktur ve kaynaktan derlenir.
- **Ana sisteminiz Linux.** Lan Mouse birçok Linux masaüstünü, özellikle Sway ve Hyprland gibi wlroots tabanlı birleştiricileri kapsar ve README’si bir systemd hizmetini anlatır[^lmreadme]. RoamKey aynı masaüstlerini listeler, ama yeni parçalarının orada sınırları vardır: dosya kopyalama Linux’ta henüz desteklenmiyor ve birden çok bilgisayarı yerleştirme Linux’ta sınanmadı.
- **Özgün projeyi istiyorsunuz.** Lan Mouse, bu kodun başladığı yerdir ve deposunda, denetlediğimiz günden bir işlemde yeni bir etiket, v0.12.0, vardır[^lmtags][^lmcommits]. RoamKey bu emek sayesinde var.
- **Ortak bir panoya ihtiyacınız yok.** İstediğiniz yalnızca imleci taşımak ve yazmaksa Lan Mouse bunu tüm trafik için şifrelemeyle yapar[^lmreadme].

## RoamKey’in daha iyi seçim olduğu durumlar

- **Bilgisayarlar arasında kopyala ve yapıştır istiyorsunuz.** RoamKey, kopya başına 4 KiB’a kadar pano metnini eşitler ve macOS ile Windows arasında dosya ve klasörleri kopyalar. Lan Mouse’ta pano desteği hâlâ yol haritasında açık bir maddedir[^lmreadme].
- **Bilgisayar adları yazmak istemiyorsunuz.** RoamKey’de ana bilgisayar diğer bilgisayarları yerel ağda kendiliğinden bulur ve siz **İzin ver** düğmesine tıklayana kadar yeni bir bilgisayar hiçbir şey almaz.
- **Bilgisayarları özgürce yerleştirmek istiyorsunuz.** RoamKey’de kutucukları istediğiniz yana sürüklediğiniz bir tuval vardır ve imleç art arda birkaç bilgisayardan geçebilir. Lan Mouse yapılandırma dosyasında dört konum vardır: sol, sağ, üst ve alt[^lmreadme].
- **Bir Mac kullanıyorsunuz.** macOS için RoamKey uygulaması bir Developer ID ile imzalıdır ve Apple tarafından noter onayından geçirilmiştir. Lan Mouse README’si macOS uygulamasının noter onayından geçirilmediğini söyler[^lmreadme].
- **Arayüzü kendi dilinizde istiyorsunuz.** RoamKey 18 dilde gelir ve aralarında yeniden başlatmadan geçiş yapar.

## Nasıl geçilir

RoamKey lan-mouse’a bağlanamaz; bu yüzden tüm bilgisayarlar aynı anda değişir[^roamkey].

1. RoamKey’i tüm bilgisayarlara kurun: yükleyiciler [indirme sayfasındadır](/download/) ve Linux için [Kaynaktan derleme](/docs/building-from-source/) sayfasına bakın.
2. Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine, ardından diğerlerinin her birinde **İzin ver** düğmesine tıklayın; bkz. [Başlarken](/docs/getting-started/).

RoamKey kendi bağlantı noktasını kullanır, varsayılan olarak 4252: girdi için UDP ve dosyalar için aynı numara TCP üzerinden. Elle bir kural oluşturduysanız güvenlik duvarı kuralını denetleyin. [RoamKey Linux’ta](/guides/roamkey-on-linux/) Linux’u daha ayrıntılı kapsar ve [genel bakışta](/compare/software-kvm-overview/) diğer programlar vardır.

[^roamkey]: RoamKey README for version 0.19.0, section "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Lan Mouse repository, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Lan Mouse repository, license file, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Lan Mouse repository, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: GitHub interface, latest release of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: GitHub interface, releases of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: GitHub interface, tags of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: GitHub interface, commits of Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: crates.io interface, the crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: GitHub interface, Lan Mouse repository, <https://api.github.com/repos/feschber/lan-mouse>.
