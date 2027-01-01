---
title: Yerleşimi kaybetmeden başka bir bilgisayarı ana bilgisayar yapın
description: Ana bilgisayar rolünü taşımak için denetlenen bir bilgisayarda Bu bilgisayarı ana bilgisayar yap düğmesine tıklayın. Diğer bilgisayarların ne yaptığı ve ana bilgisayar çevrimdışıyken ne yapılacağı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Ana bilgisayarı değiştirmeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Denetlenen bir bilgisayarda **Bu bilgisayarı ana bilgisayar yap** düğmesine tıklayın. Bu bilgisayar ana bilgisayar olur, eski ana bilgisayar ise denetlenen bilgisayar olur. Yerleşim aynı kalır: tüm bilgisayarlar göreli konumlarını korur. Diğer bilgisayarlar yeni ana bilgisayarı kendiliğinden izler.

![Denetlenen bir bilgisayar tek tıkla ana bilgisayar olur ve aynı yerleşimi gösterir](/media/handover.en.webp)

## Diğer bilgisayarlar ne yapar

Eski ana bilgisayar bunu diğer bilgisayarlara şifreli bağlantıları üzerinden bildirir ve yalnızca kendisine ait bilgisayarlara bildirir. Bilgisayarlar, iki koşulla sormadan yeni ana bilgisayara katılır: yeni ana bilgisayar kaydettikleri yerleşimde bulunur ve siz onlarda **Bağlantıyı kes** düğmesine basmamışsınızdır.

- **Bir ana bilgisayara katılmadan önce sor** seçeneği açık olan bir bilgisayar bunun yerine sorar: “Ana bilgisayar, rolünü “…” adlı bilgisayara devretti. Ona katılmak ister misiniz?”; tırnak işaretleri arasında yeni ana bilgisayarın adı bulunur.
- O sırada çevrimdışı olan bir bilgisayar geri döndüğünde izler.

![Ana bilgisayarı rolünü başka bir bilgisayara devrettikten sonra denetlenen bilgisayardaki soru: “Katılma” ve “Katıl” düğmeleri](/media/window-handed-over.en.webp)

## Hangi bilgisayarlar izinli sayılır

Yerleşimde zaten bulunan bilgisayarlar, yeni ana bilgisayarda eklenmiş sayılır. “Eklenmeyi bekliyor” yazmazlar, hemen bağlanırlar ve eski hücrelerini alırlar.

Devirden sonra görünen bilgisayarlar her zamanki gibi eklenmeyi bekler ve onları yerleşime siz sürüklersiniz. Bkz. [Bilgisayar ekleyin](/docs/adding-a-computer/).

## Eski ana bilgisayar çevrimdışıyken

Eski ana bilgisayar çevrimdışıyken düğme devre dışıdır ve “Ana bilgisayar çevrimdışı. Önce bağlantıyı kesin, sonra bu bilgisayarı ana bilgisayar yapın” yazar.

1. **Bağlantıyı kes** düğmesine basın.
2. **Bunu ana bilgisayar yap** düğmesine basın.

![Ana bilgisayarı çevrimdışı olan denetlenen bir bilgisayarın penceresi](/media/window-host-offline.en.webp)

Bu bir devir değildir; bu yüzden diğer bilgisayarların yeni ana bilgisayarda yeniden eklenmesi gerekir.

## Diğer iletiler

- “Devralınamadı: ana bilgisayar yanıt vermedi”
- “Devralınamadı: ana bilgisayar reddetti”
- “Ana bilgisayar, devretmeyi desteklemeyen eski bir RoamKey sürümünü çalıştırıyor”
- “Ana bilgisayar, rolünü başka bir bilgisayara devrediyor”

## Sınırlar

Yerleşim tuvalinden önceki bir sürümü çalıştıran bir bilgisayar, ana bilgisayarlığı devralamaz veya devredemez. Yerleşimin diğer sınırları [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/#limits) sayfasında listelenir.

Denetlenen bir bilgisayarın, devir olmadan farklı bir ana bilgisayar göründüğünde ne yaptığı [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/) sayfasında anlatılır.
