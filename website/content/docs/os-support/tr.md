---
title: "RoamKey macOS, Windows ve Linux’ta: neyin nerede çalıştığı"
description: RoamKey’in hangi sistemleri ve Linux masaüstlerini desteklediği, her birinin neler yapabildiği, bilinen sorunlar ve RoamKey’in her masaüstünde kullandığı arka uç.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Desteklenen sistemlerle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey macOS, Windows ve Linux’ta çalışır. macOS ve Windows için yükleyici vardır; Linux kaynaktan derlenir. Linux’ta bir bilgisayar, desteklenen Wayland masaüstlerinde ana bilgisayar olabilir; X11’de ise yalnızca denetlenebilir. Dosya kopyalama macOS ve Windows’ta çalışır, Linux’ta henüz desteklenmez. Telefonlar veya tabletler için bir sürüm yoktur.

## Neyin nerede çalıştığı

| Özellik | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Diğer bilgisayarları denetleme | Evet | Evet | Wayland; X11 değil |
| Denetlenme | Evet | Evet | Wayland ve X11 |
| Pano metni | Evet | Evet | Evet |
| Dosya kopyalama ve sürükleme | Evet | Yeni, sınanması gerekiyor | Henüz değil |
| Birden çok bilgisayarı yerleştirme | Evet | Evet | Henüz sınanmadı |

Pano eşitleme, kopya başına 100 MiB’a kadar düz metni ve dosyaları kapsar. Görseller ve biçimli metin eşitlenmez.

![Ortadaki Windows bilgisayara bağlı tek klavye ve fare, bir Mac dizüstünü ve bir Linux bilgisayarı da denetler; Linux içeren birden çok bilgisayarlık bir düzen henüz test edilmedi](/media/three-systems.webp)

## Desteklenen sistemler ve masaüstleri

- **macOS**: yükleyici için Apple silicon ve macOS 15 veya üzeri gerekir. Intel işlemcili bir Mac’te RoamKey’i kaynaktan derleyin.
- **Windows**: yükleyici için 64 bit Windows 10 veya üzeri gerekir.
- **Linux**: GNOME 45 veya üzeri, KDE Plasma 6.1 veya üzeri ve Sway 1.8 veya üzeri, Hyprland ve Wayfire dahil çoğu wlroots tabanlı birleştirici. Henüz Linux paketi yoktur; bkz. [RoamKey’i kaynaktan derleyin](/docs/building-from-source/).

Kurulum [RoamKey’i kurun](/docs/installation/) sayfasında anlatılır.

## Bilinen sorunlar

- **X11**’de şu anda yalnızca girdi uygulama vardır. X11’deki bir bilgisayar yalnızca alan uçta kullanılabilir: denetlenebilir ama diğer bilgisayarları denetleyemez.
- **Sway ve diğer wlroots tabanlı birleştiriciler.** Alan uçta libei bulunmayan birleştiriciler şu anda istemci tarafında değiştirici tuş olaylarını işlemez. Bu durumda gönderen bilgisayar `layer-shell` arka ucunu kullanmıyorsa Ctrl, Shift, Alt ve Super tuşları çalışmaz.
- **Wayfire.** [Wayfire](https://github.com/WayfireWM/wayfire)’ın yeni bir sürümünü kullanın (23 Ekim’den daha yeni olmalıdır) ve Wayfire yapılandırmanızdaki eklenti listesine `shortcuts-inhibit` ekleyin. Aksi halde girdiyi okuma çalışmaz.
- **Windows.** Bir Windows sistemine girdi gönderirken, o makineye gerçek bir fare bağlı değilse fare imleci görünmez.
- **Bilgisayarları yerleştirme.** Tuval, birkaç bilgisayardan geçme ve duvar kâğıdı kutucukları Linux’ta henüz sınanmadı ve orada anlatıldığı gibi çalışmayabilir. Yerleşimin diğer sınırları [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/#limits) sayfasındadır.
- **Uzun metin.** Birkaç kilobayttan uzun metin kopyalama yenidir. Şimdiye kadar yalnızca macOS’ta sınandı, Windows’ta ve Linux’ta henüz sınanmadı; Linux’ta kendine özgü bazı sınırları vardır; bkz. [Uzun metin](/docs/clipboard-sync/#long-text).
- **Dosyalar.** Dosya kopyalama ve sürüklemenin sınırları [Dosyaları kopyalama ve sürükleme](/docs/copying-files/) sayfasındadır.

## Telefonlar ve tabletler

RoamKey; macOS, Windows ve Linux için bir masaüstü yazılımıdır. Telefonlar veya tabletler için bir sürüm yoktur.

## Yakalama ve uygulama arka uçları

Olay göndermek için bir bilgisayarın bir girdi yakalama arka ucuna ihtiyacı vardır. Olay almak için bir girdi uygulama arka ucuna ve bir girdi yakalama arka ucuna ihtiyacı vardır. RoamKey, etkin masaüstü ortamına veya birleştiriciye göre uygun bir arka ucu kendiliğinden seçer.

### Girdi uygulama

| Masaüstü | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Evet | | | | | |
| Wayland (KDE) | | Evet | Evet | | | |
| Wayland (GNOME) | | Evet | Evet | | | |
| Windows | | | | Evet | | |
| macOS | | | | | Evet | |
| X11 | | | | | | Evet |

- `wlroots`, [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) ve [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1) protokollerini kullanır. Çoğu wlroots tabanlı birleştiricide bunlar vardır.
- `libei`, [libei](https://gitlab.freedesktop.org/libinput/libei) kütüphanesini kullanır. GNOME 45 veya üzerinde ve KDE Plasma 6.1 veya üzerinde bulunur.
- `xdp`, [freedesktop remote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop) arayüzünü kullanır. GNOME ve Plasma’da bulunur.
- `x11`, `windows` ve `macos`; X11 oturumları, Windows ve macOS için arka uçlardır.

### Girdi yakalama

| Masaüstü | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Evet | | | | |
| Wayland (KDE) | Evet | Evet | | | |
| Wayland (GNOME) | | Evet | | | |
| Windows | | | Evet | | |
| macOS | | | | Evet | |
| X11 | | | | | Henüz değil |

- `layer-shell`, imleci yakalamak için ekranların kenarlarında bir piksel genişliğinde bir pencere oluşturur ve [layer-shell protokolünü](https://wayland.app/protocols/wlr-layer-shell-unstable-v1) kullanır.
- `libei`, [libei](https://gitlab.freedesktop.org/libinput/libei) kütüphanesini kullanır. GNOME 45 veya üzerinde ve KDE Plasma 6.1 veya üzerinde bulunur.
- `windows` ve `macos`, Windows ve macOS’ta girdi yakalama için arka uçlardır.
- `x11` yakalama henüz yoktur; üzerinde çalışılıyor.
- Hyprland’da RoamKey, `layer-shell` yakalamayı kendiliğinden tercih eder; çünkü orada monitörün sıcak takılması portal üzerinden yakalamayı bozabilir. Açıkça seçilen bir arka uç yine de önceliklidir.
- Güncel sürümü çalıştıran bilgisayarlar tam monitör yerleşimlerini paylaşır. Bir ekrana girme, ekrandan dönme ve imleci yerleştirme, monitörler kademeli olduğunda veya negatif koordinatlarda bulunduğunda da gerçek dış kenarları izler. Eski bilgisayarlar tüm ekranların çevresindeki bir dikdörtgeni kullanmayı sürdürür.
- `layer-shell` üzerinde RoamKey imleci yerel yedek olarak bu bilgisayara döndürdüğünde, birleştiricide sanal imleç girdisi varsa imleç kilidini bıraktıktan sonra imleci geçerli ekran kenarına yerleştirir. Diğer birleştiriciler imleç kilidinin konum ipucunu kullanır.
