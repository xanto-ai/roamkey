---
title: Bir Mac ile bir Windows PC arasında tek klavye ve fare nasıl paylaşılır
description: İndirmeden ilk geçişe kadar adım adım. RoamKey’i Mac’e ve Windows PC’ye kurun, ana bilgisayarı seçin, diğerini yerleşime sürükleyin ve geçin.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t003
product: 0.19.2
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

RoamKey’i iki bilgisayara da kurun ve ikisinde de açın. Klavye ve farenin bağlı olduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğer bilgisayar göründüğünde onu yerleşime sürükleyin. Ardından imleci ekran kenarından geçirin: diğer bilgisayarda devam eder ve klavye onu izler. RoamKey ücretsizdir.

![İmleç bir Mac’ten bir Windows bilgisayara geçer, orada aynı klavyeyle metin yazılır ve imleç geri döner](/media/mac-windows.webp)

## Neye ihtiyacınız var

- Apple silicon ve macOS 15 veya üzeri olan bir Mac. Intel işlemcili bir Mac’te RoamKey’in kaynaktan derlenmesi gerekir; bkz. [Kaynaktan derleme](/docs/building-from-source/).
- 64 bit Windows 10 veya üzeri olan bir PC.
- Aynı yerel ağdaki iki bilgisayar, kabloyla veya Wi-Fi ile. Güvendiğiniz bir ağ kullanın.
- Her bilgisayar için bir ekran. RoamKey klavye ve fareyi paylaşır, görüntüyü değil.
- İkisinde de RoamKey’in aynı sürümü.

## 1. adım: RoamKey’i Mac’e kurun

1. `.dmg` dosyasını [indirme sayfasından](/download/) edinin.
2. Açın ve RoamKey’i Applications klasörüne sürükleyin.
3. RoamKey’i başlatın. Uygulama bir Developer ID ile imzalıdır ve Apple tarafından noter onayından geçirilmiştir (notarized).
4. **RoamKey’i ayarla** penceresi, her biri bir **Ayarları aç** düğmesiyle iki izni listeler: Erişilebilirlik ve Giriş İzleme. Bunlara Sistem Ayarları’nda izin verin. İzin verildiğinde RoamKey kendiliğinden yeniden başlar. RoamKey’in çalışması için tek başına Erişilebilirlik yeterlidir.

![Bir Mac’te RoamKey’in istediği iki izni gösteren kurulum penceresi, “Erişilebilirlik” ve “Giriş İzleme”, ikisine de henüz izin verilmedi](/media/window-permissions.en.webp)

RoamKey menü çubuğunda çalışır ve Dock simgesi yoktur. Penceresini açmak için menü çubuğu öğesini kullanın.

## 2. adım: RoamKey’i Windows PC’ye kurun

1. `-setup.exe` dosyasını [indirme sayfasından](/download/) edinin ve çalıştırın. Geçerli kullanıcı için kurulur ve yönetici hakkı gerektirmez.
2. RoamKey’i yükleyicinin son sayfasından veya Başlat menüsünden başlatın.
3. İlk başlatmada RoamKey, Windows Güvenlik Duvarı’na bir kural ekleyebilmek için bir kez yönetici onayı ister. Onaylayın. Kural olmadan iki bilgisayar birbirine ulaşamayabilir.

Pencereyi kapatmak RoamKey’den çıkmaz. Bildirim alanında kalır. Windows 11 yeni simgeleri küçük okun arkasındaki taşma alanına koyar; RoamKey simgesini görev çubuğuna sürükleyebilirsiniz.

## 3. adım: Ana bilgisayarı seçin

İki bilgisayar da artık aynı küçük pencereyi gösterir: bilgisayarın adı, yerel ağdaki adresi ve bir **Bunu ana bilgisayar yap** düğmesi.

Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır. Mac de Windows PC de ana bilgisayar olabilir. Onda **Bunu ana bilgisayar yap** düğmesine tıklayın. Penceresi büyür ve yakındaki bilgisayarları aramaya başlar.

## 4. adım: Diğer bilgisayarı yerleşime sürükleyin

Diğer bilgisayar ana bilgisayar penceresinde **Eklenmeyi bekleyen bilgisayarlar** altında bir kart olarak görünür. Adres yazmazsınız. Kartı, bu bölümün üstündeki yerleşime sürükleyin ve o bilgisayar masanızda ana bilgisayarın hangi yanındaysa o yanda bırakın. Ana bilgisayar ona bağlanır ve kutucuğunu oraya koyar. Bundan sonra kendiliğinden bağlanır ve bir daha sorulmaz.

![“Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

Yalnızca tanıdığınız bilgisayarları ekleyin. Eklediğiniz bir bilgisayar klavye ve fare girdinizi alır, panoyu ve dosyaları ana bilgisayarla paylaşır.

## 5. adım: Yanı kontrol edin

Kutucuk, diğer bilgisayarın durduğu yanda değilse onu ana bilgisayarın kutucuğunun doğru yanına sürükleyin ve bırakın. Kesikli bir çerçeve nereye yerleşeceğini gösterir. Değişiklik hemen çalışır ve kaydedilir.

![Bir bilgisayarın kutucuğunu tuvalde başka bir yana sürükleme; kesikli bir çerçeve kutucuğun nereye yerleşeceğini gösterir](/media/arrange.en.webp)

## 6. adım: Geçin

İmleci iki kutucuğun değdiği ekran kenarından geçirin. Diğer bilgisayarda devam eder ve şimdi yazdığınız şey oraya gider. Geri dönmek için aynı kenardan geri itin.

İmleç diğer bilgisayarda kalırsa bırakma kısayoluna basın. Varsayılan olarak Ctrl + Shift + Alt + Super’dir ve klavye ile fareyi ana bilgisayara geri getirir.

## Mac ve Windows: bilmeniz gerekenler

- **Komut ve Kontrol.** Ana bilgisayar Mac ise Windows PC için **Komut tuşunu Kontrol olarak kullan** seçeneğini açabilirsiniz. Komut+C, V, A ve Z, Windows’a Ctrl+C, V, A ve Z olarak ulaşır. Control tuşu Control olarak çalışmayı sürdürür. Anahtarı bulmak için Windows PC’nin kutucuğunda menüyü açın ve **Ayrıntılar…** seçeneğini seçin. Varsayılan olarak kapalıdır.
- **Windows’ta görünmeyen imleç.** Windows PC’ye gerçek bir fare bağlı değilse, başka bir bilgisayar onu denetlerken imleç orada görünmez. Bu bilinen bir sorundur.
- **Kopyala ve yapıştır.** Bir bilgisayarda kopyaladığınız metin diğerine, kopya başına 100 MiB’a kadar yapıştırılabilir. Uzun metin kopyalama yenidir ve Windows’ta henüz sınanmadı. Bkz. [Bilgisayarlar arasında kopyala ve yapıştır](/guides/copy-and-paste-between-computers/).
- **Dosyalar.** Dosyaları Finder’da kopyalayın ve Dosya Gezgini’nde Ctrl+V ile yapıştırın ya da tersini Komut+V ile yapın. Mac onları arka planda alır; bu sırada başka bir işe geçebilirsiniz. Windows’a ve Windows’tan dosya kopyalama yenidir ve daha fazla sınanması gerekir. Bkz. [Dosyaları kopyalama](/docs/copying-files/).

## Diğer bilgisayar görünmezse

Ana bilgisayarda **Bul** düğmesine tıklayın. Hiçbir şey bulunmazsa [Bilgisayarlar birbirini bulmuyor veya bağlanmıyor](/guides/computers-cannot-connect/) rehberini izleyin.

## İkiden fazla bilgisayar

Aynı adımlar üçüncü ve dördüncü bir bilgisayar için de işe yarar. Bkz. [Üç veya daha fazla bilgisayar](/guides/three-or-more-computers/).
