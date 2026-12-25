---
title: RoamKey 0.19.2
description: Yeni bilgisayarı yerine sürükleyin, 100 MiB’a kadar metin kopyalayın, Mac’te dosyaları arka planda alın ve kötü bağlantıda tuş kaybetmeden yazın.
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: RoamKey 0.19.2 sözcükleri, RoamKey logosunun yanında
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2, 2026-12-25 tarihinde yayımlandı. Dört şeyi iyileştirir: bilgisayar eklemeyi, uzun metin kopyalamayı, Mac’te dosya almayı ve kötü bir bağlantıda yazmayı. Bundan önceki herkese açık sürüm 0.19.0 idi.

[Kaynak koddaki değişiklik günlüğü](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md), ikisinin arasında bir sürüm daha listeler; o sürümde başka bir ağa geçen bilgisayarlar için iki düzeltme vardır. O sürüm hiçbir zaman tek başına yayımlanmadı. Düzeltmeleri bu yeni sürümle geliyor ve aşağıdakilerin tümü 0.19.0 sürümünden bu yana yenidir.

## Yeni bilgisayarı yerine sürükleyin

Yeni bir bilgisayarın kartını **Eklenmeyi bekleyen bilgisayarlar** bölümünden yerleşime sürükleyin ve bırakın. Bilgisayar bağlanır ve bıraktığınız yere yerleşir; bu, iki bilgisayarın arası da olabilir. Bu yöntem, **İzin ver** ve **Yoksay** düğmelerinin yerini alır.

![Bir kart tuvalde boş bir yere sürükleniyor; kesikli bir çerçeve bilgisayarın nereye yerleşeceğini gösteriyor](/media/window-drag-card.en.webp)

Bir bilgisayarı dışarıda bırakmak için kartını kapatın (**Ekleme**). Sürüklemeden eklemek için kartın menüsünde **Ekle** seçeneğini seçin. Daha fazlası [Bilgisayar ekleme](/docs/adding-a-computer/) sayfasındadır.

## 100 MiB’a kadar metin kopyalayın

Artık başka bir bilgisayara 100 MiB’a kadar metin kopyalanabilir. 0.19.0 sürümünde yaklaşık 4 KB’tan uzun metin hiçbir uyarı olmadan kayboluyordu. Uzun metin, dosyalarla aynı şifreli bağlantı üzerinden gider.

- Bir metin fazla uzun olduğunda, diğer bilgisayardaki sürüm fazla eski olduğunda ve bir metin ulaşmadığında bir bildirim size haber verir. Yavaş bir aktarım sürerken bir bildirim metnin alındığını, sonraki de artık yapıştırabileceğinizi söyler.
- İki bilgisayarda da 0.19.2 gerekir. Daha eski sürümlü bir bilgisayar kısa metinleri almaya devam eder.
- Uzun metin kopyalama şimdiye kadar yalnızca macOS’ta sınandı; Windows’ta ve Linux’ta henüz sınanmadı.

Koşullar ve sınırlar [Pano eşitleme nasıl çalışır](/docs/clipboard-sync/#long-text) sayfasındadır.

## Dosyalar Mac’e arka planda gelir

Dosyaları bir Mac’in Finder penceresine veya masaüstüne bırakın ya da orada ⌘V tuşuna bir kez basın ve başka bir işe geçin. Dosyalar tamamlandıklarında o klasörde görünür. Bu şekilde ilk kez yapıştırdığınızda macOS, RoamKey’in Finder’ı denetleyip denetleyemeyeceğini sorar.

![Dosyalar bir klasöre bırakılıyor, iş başka bir yerde sürüyor ve dosyalar tamamlandıklarında klasörde görünüyor](/media/files-background.webp)

Ekranın köşesindeki küçük bir pencere neyin geldiğini, hangi bilgisayardan geldiğini ve ne kadarının ulaştığını bir iptal düğmesiyle birlikte gösterir. Ardından dosyaların nereye gittiğini veya neden ulaşmadığını söyler. Pencere RoamKey’in kendisine aittir; bu yüzden Mac’in bildirim ayarlarına bağlı değildir. Daha fazlası [Dosya kopyalama ve sürükleme](/docs/copying-files/#the-transfer-window-on-a-mac) sayfasındadır.

![Bir Mac’in köşesindeki küçük pencere: ilerleme çubuğuyla süren bir aktarım ve tamamlanmış bir aktarım](/media/window-transfer.en.webp)

## Kötü bir bağlantıda yazma

Başka bir bilgisayarı denetlerken her tuş vuruşu ve tıklama, o bilgisayar onaylayana kadar yinelenir. Bu yüzden ağdaki kısa bir kesinti artık hiçbir tuşu kaybettirmez veya iki kez yazdırmaz: yazdıklarınız sırasıyla işlenir.

- Bağlantı 5 saniyeden uzun süre kesik kalırsa fare ve klavye ana bilgisayara döner. Bir bildirim kaç tuş vuruşunun, hangi bilgisayara ulaşmadığını söyler. Bunlar sonradan kendiliğinden yazılmaz.
- Fareyi geri alan kısayol, bağlantı kesikken de her zaman çalışır.
- İki bilgisayarda da 0.19.2 gerekir. Taraflardan birinde daha eski bir sürüm varsa tuşlar eskisi gibi davranır.
- Bu, Mac’ler arasında sınandı; gerçek bir Windows veya Linux bilgisayarda henüz sınanmadı.

Ayrıntılar [Kötü bir bağlantıda yazma](/docs/arranging-computers/#typing-over-a-poor-connection) bölümündedir.

## Diğer değişiklikler ve düzeltmeler

- **Ağ değiştirme.** Bilgisayarlar başka bir ağa geçtikten veya geri döndükten sonra kendiliğinden yeniden bağlanır. 0.19.0 sürümünde bunun için bazen RoamKey’i yeniden başlatmak gerekiyordu.
- **Otomatik bulmadan önce kurulmuş bağlantılar.** Bilgisayarın adı ağla birlikte değiştiğinde onu yeniden bulurlar ve artık aynı adlı başka bir bilgisayarla karıştırmazlar.
- **Bir bilgisayarı iki bilgisayarın arasına koyma.** İki kutucuğun arasına bıraktığınız bir kutucuk artık tek sürüklemede aralarına girer. Bir kutucuğun ortasına bırakırsanız ikisi yine yer değiştirir.
- **Denetlenen bir Mac’teki imleç.** Sağ, orta veya yan fare düğmesinin bırakıldığı bilgisi yolda kaybolduğunda imleç artık orada takılı kalmaz.
- **Finder penceresine bırakılan dosyalar.** Son macOS sürümlerinde, aktarım sırasında fareye veya klavyeye dokunduğunuzda kayboluyorlardı. Bu artık olmuyor.
- **Mac’te başka bir uygulamaya bırakılan dosyalar.** Bir tıklama, tuş vuruşu veya kaydırma teslimi iptal ederse dosyalar artık silinmek yerine bir gün saklanır.
- **exFAT diskler.** Mac’te dosyalar artık exFAT bir diskteki klasöre konabilir.
- **Katılmayı henüz kabul etmemiş bilgisayarlar.** Artık ana bilgisayar penceresinde gösterilmezler. Kartları, kabul ettiklerinde görünür.

## Bilinen sınırlar

- Windows’a ve Windows’tan dosya kopyalama hâlâ yenidir. Gerçek bir Windows masaüstünde henüz baştan sona sınanmadı.
- Windows’ta `roamkey cli` ile gönderilen bir komut kaybolabilir.

## Yükseltme

Tüm bilgisayarlarınızı birlikte yükseltin. Uzun metin kopyalama ve kaybolan tuş vuruşlarını yineleme, yalnızca iki bilgisayarda da 0.19.2 varsa çalışır.

RoamKey yeni sürüm olup olmadığını denetlemez ve kendini güncellemez. Yükleyiciyi [indirme sayfasından](/download/) alın, RoamKey’den çıkın, bu sürümü eskisinin üzerine kurun ve aynısını diğer bilgisayarlarınızda da yapın. Ayarlar ve bağlantılar korunur. Linux’ta ve Intel işlemcili Mac’lerde kaynaktan derleyin; bkz. [Kaynaktan derleme](/docs/building-from-source/).
