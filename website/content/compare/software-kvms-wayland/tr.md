---
title: Wayland üzerinde hangi yazılım KVM'leri çalışır?
description: RoamKey, Deskflow, Lan Mouse, Input Leap ve Barrier'ın Wayland üzerindeki güncel karşılaştırması, birleştirici gereksinimleri ve sınırlamalarıyla birlikte.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey bir ana bilgisayarın çevresinde Linux, macOS ve Windows bilgisayarlarını gösteriyor
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland birleştirici oturumlarından oluşan bir ailedir, bu nedenle “Wayland'ı destekler” ifadesi her masaüstünde aynı sonucu garanti etmez. RoamKey 0.19.2'nin herkese açık kılavuzu GNOME 45 veya daha yenisini, KDE Plasma 6.1 veya daha yenisini ve Sway 1.8 veya daha yenisi, Hyprland ve Wayfire dahil çoğu wlroots birleştiricisini listeler. Kılavuz ayrıca X11, Sway ve Wayfire için sınırlamaları kaydeder[^rk].

![RoamKey, Studio Mac ana bilgisayarının üstünde Linux Desk'i, iki yanında Windows bilgisayarlarını ve altında bir Mac mini'yi gösteriyor](/media/window-cross.en.webp)

## Güncel karşılaştırma

Tablo, her projenin resmi sayfasında 2027-01-01 tarihinde yazanları kaydeder. “Doğrulanmadı”, kontrol ettiğimiz sayfanın o sütun hakkında açık bir iddia sunmadığı anlamına gelir. Bu, özelliğin çalışamayacağı anlamına gelmez.

| Program | Wayland girişi | Koşullar veya sınırlamalar | Wayland üzerinde pano |
| --- | --- | --- | --- |
| RoamKey[^rk] | Evet | GNOME 45+, KDE Plasma 6.1+ ve Sway 1.8+, Hyprland ve Wayfire dahil çoğu wlroots birleştiricisi. X11 yalnızca alıcıdır. Sway ve bazı wlroots oturumlarında değiştirici olayları kaçırılabilir; Wayfire için yeni bir sürüm ve `shortcuts-inhibit` gerekir. | Doğrulanmadı |
| Deskflow[^deskflow] | Evet | README, Wayland'ı `libei` ve `libportal` kitaplıklarının etkinleştirdiğini söylüyor. Linux paketleri `libei` 1.3+ ve `libportal` 0.8+ gerektirir; bazı özellikler kullanılamayabilir veya bozuk olabilir. | Doğrulanmadı |
| Lan Mouse[^lan] | Evet | Matrisi wlroots, KDE ve GNOME arka uçlarını listeler. X11 yalnızca alıcıdır. Wayfire için yeni bir sürüm ve `shortcuts-inhibit` gerekir; gerekli arka uca sahip olmayan wlroots oturumlarında değiştirici olayları kaçırılabilir. | Doğrulanmadı |
| Input Leap[^input] | v3.0.0 ile eklendi | Sürüm notu Wayland desteğinin eklendiğini ve XWayland'ın düzgün çalışmayacağını bildiriyor. Deposu arşivlendi[^inputarchive]. | Doğrulanmadı |
| Barrier[^barrier] | Doğrulanmadı | README, Wayland'ı gelecekteki bir ilgi alanı olarak tanımlıyor ve 2021 sonu itibarıyla beklenen bir tamamlanma tarihi olmadığını söylüyor. | Doğrulanmadı |

## RoamKey'in Wayland desteği ne anlama geliyor?

RoamKey X11 üzerinde girdi alabilir, ancak herkese açık kılavuz X11'i gönderen bir oturum olarak tanımlamaz. Wayland masaüstü için kılavuz GNOME 45+, KDE Plasma 6.1+ ve çoğu wlroots birleştiricisini desteklenenler olarak listeler. Alıcı tarafta gerekli `libei` desteği olmayan bir Sway veya başka wlroots oturumu, gönderen cihaz `layer-shell` arka ucunu kullanmadığında Control, Shift, Alt veya Super olaylarını kaçırabilir. Wayfire için yeni bir sürüm ve yapılandırmasında `shortcuts-inhibit` eklentisi gerekir[^rk].

Aynı kılavuz, tuvalin, birden çok bilgisayardan geçişin ve duvar kağıdı döşemelerinin Linux üzerinde henüz test edilmediğini söyler. İşaretçi ve klavye yönlendirmesi çalışsa bile bu bölümleri kendi masaüstünüzde kontrol etmeniz gerekir. Bu karşılaştırmada özellikle Wayland üzerindeki pano davranışı da **Doğrulanmadı**.

![Bir Mac dizüstü bilgisayar, bir Windows ekranı ve bir Linux terminali tek bir klavye ve fareyle kontrol ediliyor](/media/three-systems.webp)

## Diğer seçenekler nasıl farklılaşıyor?

- **Deskflow**, Wayland'ın `libei` ve `libportal` üzerinden desteklendiğini belgeliyor ve bu Linux kitaplıklarının sürümlerini belirtiyor. README'si bazı Wayland özelliklerinin kullanılamayabileceği veya bozuk olabileceği konusunda da uyarıyor[^deskflow].
- **Lan Mouse** bir arka uç matrisi yayımlar. wlroots girdi yakalamayı, GNOME ve KDE için `libei`'yi ve girdi öykünmesi için bir uzak masaüstü portalını listeler. X11 arka ucu yalnızca alıcı olarak işaretlenmiştir ve Wayfire yönergelerinde `shortcuts-inhibit` bulunur[^lan].
- **Input Leap**, XWayland uyarısıyla birlikte Wayland desteğini v3.0.0'da duyurdu. Depo artık arşivlendiğinden, kullanmayı planladığınız sürümü kontrol edin ve daha sonra düzeltmelerin geleceğini varsaymayın[^input][^inputarchive].
- **Barrier**, README'sinde Wayland'ı hâlâ gelecekteki çalışma olarak tanımlıyor. Sayfa güncel bir desteklenen birleştirici listesi vermiyor, bu nedenle bu karşılaştırma Wayland girdisini **Doğrulanmadı** olarak işaretliyor[^barrier].

## Önce hangisini denemelisiniz?

- Masaüstünüz GNOME 45+, KDE Plasma 6.1+ veya listelenen bir wlroots birleştiricisiyse RoamKey'in sınırlamalarını Lan Mouse'un arka uç matrisiyle karşılaştırın. Her iki proje de Wayland yollarını ve birleştiriciye özgü koşulları belgeliyor[^rk][^lan].
- `libei` ve `libportal` etrafında kurulmuş bir kurulum istiyorsanız Deskflow bu bağımlılıkları ve bilinen Wayland sorunlarını belgeliyor[^deskflow].
- Zaten bir Input Leap v3.0.0 derlemeniz varsa sürüm notları XWayland uyarısıyla birlikte Wayland'ı kapsıyor. Arşivlenmiş depo, devam eden bakımı varsaymak yerine tam derlemeyi kontrol etmeniz için bir nedendir[^input][^inputarchive].
- Wayland bir gereksinimse Barrier'ın kendi README'si bugün güvenilecek desteklenen bir yol sunmuyor[^barrier].

Bu tablodaki hiçbir program diğer bilgisayarın ekranını taşımaz. Girdiyi ağ üzerinden paylaşırlar, bu nedenle her bilgisayardaki birleştirici ve girdi yakalama izinleri neyin çalışacağını belirlemeye devam eder. RoamKey için her bilgisayara aynı herkese açık sürümü kurun ve [Linux kılavuzuyla](/guides/roamkey-on-linux/) başlayın. [Mac ve Windows karşılaştırması](/compare/free-software-kvm-for-mac-and-windows/) farklı bir bilgisayar çiftini ele alır.

[^rk]: RoamKey'in 0.19.2 sürümü için herkese açık kılavuzu, işletim sistemi desteği ve sınırlamalar, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: Deskflow README'si, Wayland SSS'si ve Linux gereksinimleri, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: Lan Mouse README'si, işletim sistemi desteği ve ayrıntılı arka uç matrisi, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Input Leap v3.0.0 sürüm notları, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Input Leap deposu arşiv bildirimi, <https://github.com/input-leap/input-leap>.
[^barrier]: Barrier README'si, Wayland SSS'si, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
