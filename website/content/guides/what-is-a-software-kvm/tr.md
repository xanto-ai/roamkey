---
title: Yazılım KVM nedir ve KVM anahtarından farkı nedir?
description: Yazılım KVM, yerel ağ üzerinden bilgisayarlar arasında tek klavye ve fareyi paylaşır. Donanım KVM anahtarından farkı ve yapamadıkları.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t001
product: 0.19.5
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Yazılım KVM, tek klavye ve farenin yerel ağ üzerinden birkaç bilgisayarda çalışmasını sağlayan bir programdır. Her bilgisayar kendi ekranını korur ve imleç ekran kenarında birinden diğerine geçer. Donanım KVM anahtarı ise klavyeyi, fareyi ve monitörü birlikte değiştiren, kablolu bir kutudur.

## Harfler ne anlama gelir

KVM, klavye, video ve fare (keyboard, video, mouse) sözcüklerinin kısaltmasıdır. Donanım KVM anahtarı genellikle masadaki bir kutudur. Ona bir klavye, bir fare ve bir monitör takılır; kutudan her bilgisayara kablolar gider. Kutudaki bir düğme veya bir tuş birleşimi, üçünün o anda bağlı olduğu bilgisayarı seçer. Bilgisayarlar birbirinden habersizdir ve genellikle üzerlerine bir program kurmak gerekmez.

![KVM anahtarıyla bir düğmeye basmak diğer bilgisayarı ortak ekrana getirir; yazılımsal KVM ile iki bilgisayar da kendi ekranını korur ve imleç aralarındaki kenardan geçer](/media/switch-box.webp)

Yazılım KVM adı ödünç alır ama üç harften yalnızca ikisini işler. Klavyeyi ve fareyi paylaşır. Video sinyalini taşımaz.

## Yazılım KVM nasıl çalışır

Burada örnek olarak, bir yazılım KVM olan RoamKey kullanılıyor.

1. RoamKey her bilgisayarda kurulu ve açıktır.
2. Bir bilgisayar ana bilgisayardır: klavye ve farenin bağlı olduğu bilgisayar.
3. Ana bilgisayar yazdıklarınızı ve fareyi nasıl hareket ettirdiğinizi okur. İmleç başka bir bilgisayardayken ana bilgisayar bu girdiyi yerel ağ üzerinden o bilgisayara gönderir ve oradaki RoamKey onu yeniden oynatır.
4. Bilgisayarların masanızda nerede durduğunu ana bilgisayara, penceresindeki kutucukları düzenleyerek söylersiniz. İki kutucuğun bir kenarı paylaştığı yerde imleç bir ekrandan diğerine geçer.

![Bir imleç ortadaki Mac’ten çıkar, sağdaki Windows bilgisayara girer ve orada metin yazılır, ardından soldaki MacBook’a kadar ilerler; hepsi tek klavye ve fareyle](/media/hero.en.webp)

Hiçbir şey değiştirilmez. Tüm ekranlar açık kalır ve klavye imleci izler. Adımlar [Başlarken](/docs/getting-started/) sayfasındadır.

## Farklar yan yana

| | Donanım KVM anahtarı | RoamKey gibi yazılım KVM |
| --- | --- | --- |
| Neye ihtiyacınız var | Bir kutu ve her bilgisayar için bir kablo seti | Her bilgisayarda program ve tek bir yerel ağ |
| Ekranlar | Genellikle bir monitör aynı anda bir bilgisayarı gösterir | Her bilgisayarın kendi ekranı vardır ve hepsi birlikte görünür |
| Bilgisayar değiştirme | Bir düğmeye veya tuş birleşimine basılır | İmleç ekranın kenarından geçirilir |
| Metin ve dosyalar | Genellikle bilgisayarlar arasında aktarılmaz | Pano metni paylaşılır; dosyalar macOS ve Windows arasında kopyalanabilir |
| Sistem başlamadan önce | Genellikle çalışır, çünkü bilgisayar sıradan bir klavye görür | Çalışmaz, çünkü program henüz çalışmıyordur |
| Ağ | Genellikle gerekmez | Tüm bilgisayarlar aynı yerel ağda olmalıdır |

## Yazılım KVM’nin yapamadıkları

- **Video değiştirmez.** Her bilgisayarın kendi ekranı olmalıdır. İki bilgisayar için tek monitör istiyorsanız bu işi bir donanım anahtarı ya da monitörün giriş düğmesi yapmalıdır.
- **Her bilgisayar çalışıyor olmalıdır.** RoamKey, bilgisayarda oturum açtığınızda başlar. Bir bilgisayar başlarken, bellenim kurulumunda veya yeniden başlatmadan sonra kimse oturum açmadan önce RoamKey orada çalışmaz. Bu anlar için o bilgisayara bağlı bir klavyeye ihtiyacınız vardır.
- **Ağa ihtiyaç duyar.** Bilgisayarlar aynı yerel ağda olmalıdır. RoamKey internet üzerinden çalışmaz ve aradaki bir sunucu yoktur. İmlecin ne kadar hızlı hissettireceği ağınıza bağlıdır.
- **Ana bilgisayara bağlıdır.** Ana bilgisayar çıkarsa veya uykuya geçerse diğer bilgisayarlar **Ana bilgisayar çevrimdışı** gösterir ve ana bilgisayar döndüğünde kendiliğinden toparlanır. Her bilgisayarın kendi klavyesi ve faresi o bilgisayarda çalışmaya devam eder.
- **Bazı sistemleri destekler, hepsini değil.** RoamKey macOS, Windows ve Linux’ta çalışır; Linux’ta sınırlar vardır. Tablo [Sistem desteği](/docs/os-support/) sayfasındadır. Bir donanım anahtarı genellikle bilgisayarın hangi sistemi çalıştırdığına bağlı değildir.

## Yazılım KVM neler ekler

Bilgisayarlar birbiriyle konuştuğu için bir yazılım KVM, kablolu bir kutunun genellikle yapamadığı şeyleri yapabilir.

- Bir bilgisayarda kopyaladığınız metin başka birinde yapıştırılabilir. RoamKey’de bu, kopya başına 100 MiB’a kadar düz metindir. Bkz. [Pano eşitleme](/docs/clipboard-sync/).
- Dosya ve klasörler bir bilgisayarda kopyalanıp başka birinde yapıştırılabilir. RoamKey’de bu macOS ve Windows’ta çalışır; Linux henüz desteklemiyor. Bkz. [Dosyaları kopyalama](/docs/copying-files/).
- Yerleşim masanızı izler: istediğiniz sayıda bilgisayar, istediğiniz yanda. Bkz. [Bilgisayarları yerleştirme](/docs/arranging-computers/).
- RoamKey ücretsiz ve açık kaynaklıdır; bilgisayarlar arasındaki bağlantı şifrelidir.

## Hangisi uygun

Bilgisayarlar tek monitörü paylaşıyorsa, sistem başlamadan önce klavyeye ihtiyacınız varsa veya bilgisayarlar aynı ağda olmayabilirse ya da ek program kurulu olmayabilirse bir donanım KVM anahtarı seçin.

Her bilgisayarın kendi ekranı varsa, örneğin bir masaüstü bilgisayarın yanında bir dizüstü varsa ve tek klavye ve fare, ortak bir pano ve ek kablo olmamasını istiyorsanız bir yazılım KVM seçin.

## Sonraki adımlar

- [RoamKey’i indirin](/download/) ve [Başlarken](/docs/getting-started/) sayfasını izleyin.
- Bir Mac ve bir Windows bilgisayar için [adım adım rehbere](/guides/share-keyboard-and-mouse-between-mac-and-windows/) bakın.
- Birkaç yazılım KVM vardır. [Genel bakış](/compare/software-kvm-overview/) onları her bilginin kaynağıyla yan yana koyar.
