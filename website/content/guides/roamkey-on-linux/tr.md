---
title: "RoamKey’i Linux’ta kullanma: Wayland, X11 ve kaynaktan derleme"
description: RoamKey’in Linux’ta Wayland ve X11 altında neler yaptığı, orada henüz neyin çalışmadığı ve paket olmadığı için onu kaynaktan nasıl derleyeceğiniz.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey Linux’ta çalışır, ama henüz paket yoktur; bu yüzden onu kaynaktan derlersiniz. Wayland altında bir Linux bilgisayar diğer bilgisayarları denetleyebilir ve denetlenebilir. X11 altında yalnızca denetlenebilir. Pano metni çalışır. Dosya kopyalama Linux’ta henüz desteklenmiyor ve birden çok bilgisayarı yerleştirme orada sınanmadı.

## Linux’ta neyin çalıştığı

| Özellik | Linux’ta |
| --- | --- |
| Diğer bilgisayarları denetleme | Wayland altında; X11 altında değil |
| Denetlenme | Wayland ve X11 altında |
| Pano metni | Evet |
| Dosya kopyalama ve sürükleme | Henüz değil |
| Birden çok bilgisayarı yerleştirme | Henüz sınanmadı |
| Yükleyici veya paket | Yok; kaynaktan derleyin |

Üç sistemin tamamı için aynı tablo [Sistem desteği](/docs/os-support/) sayfasındadır.

![Ortadaki Windows bilgisayara bağlı tek klavye ve fare, bir Mac dizüstünü ve bir Linux bilgisayarı da denetler; Linux içeren birden çok bilgisayarlık bir düzen henüz test edilmedi](/media/three-systems.webp)

## Wayland altında

Şu masaüstleri desteklenir:

- GNOME 45 veya üzeri
- KDE Plasma 6.1 veya üzeri
- Sway 1.8 veya üzeri, Hyprland ve Wayfire dahil wlroots tabanlı çoğu birleştirici

RoamKey girdiyi nasıl okuyacağını ve yeniden oynatacağını masaüstüne göre kendiliğinden seçer. GNOME ve KDE Plasma’da libei kullanır; girdiyi yeniden oynatmak için masaüstünün `RemoteDesktop` portalını da kullanabilir. wlroots birleştiricilerinde girdiyi okumak için layer-shell protokolünü, yeniden oynatmak için wlroots sanal imleç ve klavye protokollerini kullanır.

Bilinen üç sorun:

- **wlroots birleştiricilerinde değiştirici tuşlar.** libei desteği olmayan bir wlroots birleştirici, denetlenen bilgisayar olduğunda Ctrl, Shift, Alt ve Super değiştirici tuşlarını yalnızca girdiyi gönderen bilgisayar layer-shell yöntemini kullanıyorsa işler. Başka bir göndericiyle bu tuşlar çalışmaz.
- **Wayfire.** Yeni bir sürüm kullanın ve Wayfire yapılandırmasındaki eklenti listesine `shortcuts-inhibit` ekleyin. Bunsuz RoamKey girdiyi okuyamaz.
- **Birden çok bilgisayarı yerleştirme.** Tuval, art arda birkaç bilgisayardan geçme ve duvar kâğıdı kutucukları Linux’ta sınanmadı. Orada anlatıldığı gibi çalışmayabilirler.

## X11 altında

X11 altında RoamKey girdiyi yeniden oynatabilir ama okuyamaz. Pratikte bir X11 bilgisayarı, macOS, Windows ya da Wayland altında Linux çalıştıran bir ana bilgisayar tarafından denetlenebilir; kendi klavyesi ve faresi diğer bilgisayarlara geçemez. X11 altında girdiyi okuma yol haritasındadır ve yapılmamıştır.

## Kaynaktan derleme

RoamKey henüz Arch, Fedora veya nixpkgs paket depolarında yok. Rust’a ve GTK 4 ile libadwaita geliştirme paketlerine ihtiyacınız var. Ardından tek bir komut onu derleyip kurar:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Program `~/.cargo/bin` dizinine yerleşir. Debian ve Ubuntu, Arch, Fedora ve Nix için paket adları [Kaynaktan derleme](/docs/building-from-source/) sayfasındadır.

## Derlemeden sonra

- **Başlatın.** `roamkey` komutunu çalıştırın. Pencere açılır ve adımlar diğer sistemlerdekiyle aynıdır: bkz. [Başlarken](/docs/getting-started/).
- **Güvenlik duvarı.** RoamKey, başka bir tane seçmediyseniz UDP 4252 numaralı bağlantı noktasını, uzun metin için de aynı bağlantı noktası numarasını TCP üzerinden kullanır. `sudo roamkey firewall` komutunu çalıştırın. ufw veya firewalld varsa kuralı kendisi ekler; nftables veya iptables varsa yalnızca komutu yazdırır ve onu siz çalıştırırsınız. Yalnızca UDP’yi açar. Uzun metin için aynı bağlantı noktası numarasına TCP üzerinden de kendiniz izin verin.
- **Oturum açılışında başlatma.** RoamKey, oturum açtığınızda başlamak üzere `~/.config/autostart/` içinde bir dosyayla kendini kaydeder. Bir kaynak çıkışının `target` dizininden çalışan kopya asla kaydedilmez.
- **Pencere olmadan.** `roamkey daemon`, RoamKey’i arka planda, örneğin bir systemd kullanıcı hizmeti olarak çalıştırır. Bkz. [Komut satırı](/docs/command-line/).
- **Ayarlar ve günlükler.** Yapılandırma dosyası `~/.config/roamkey/config.toml`, günlük ise `~/.local/state/roamkey/` içindedir. Bkz. [Yapılandırma](/docs/configuration/).

## Henüz çalışmayanlar

- **Dosyalar.** Bir Linux bilgisayar dosya kopyalama veya sürüklemeye katılmaz. Klavye, fare ve pano metni her zamanki gibi çalışır. Diğer bilgisayarların ayarlarında **Dosya gönder** ve **Dosya al** bir Linux bilgisayar için kullanılamaz: grileşirler.
- **Uzun metin, henüz sınanmadı.** Birkaç kilobayttan uzun metin kopyalama yenidir ve Linux’ta henüz sınanmadı. Yalnızca Linux için geçerli bazı sınırları da vardır. Bunlar [Pano eşitleme](/docs/clipboard-sync/#long-text) sayfasında listelenir.
- **X11 altında ana bilgisayar olma.** Yukarıya bakın.
- **Bir paket.** Henüz Linux paketi yoktur ve RoamKey kendini güncellemez. Yükseltmek için RoamKey’den çıkın, yeni sürümü derleyin ve eskisinin üzerine kurun. Tüm bilgisayarlarda aynı sürümü kullanın.
- **Bazı metinler kendi dilinizde.** Masaüstü girdisi yalnızca İngilizce, Almanca ve Basitleştirilmiş Çince olarak vardır.

RoamKey’in birkaç bölümü Linux’ta henüz sınanmadı. Masaüstünüzde bir şey çalışmıyorsa [GitHub’da bir konu açın](https://github.com/xanto-ai/roamkey/issues) ve dağıtımınızı, masaüstünüzü ve oturumun Wayland mı X11 mi olduğunu yazın. Şu anda en çok Linux masaüstlerinden gelen bildirimler yardımcı olur.
