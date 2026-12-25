---
title: RoamKey 0.19.0
description: RoamKey’in ilk herkese açık sürümü. Kutucuklar her bilgisayarın gerçek duvar kâğıdını gösterir, yeni bir simge var ve yükleyiciler lisansları içerir. Bilinen sınırlarla.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: RoamKey 0.19.0 sözcükleri, RoamKey logosunun yanında
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0, 2026-12-22 tarihinde yayımlandı. RoamKey’in ilk herkese açık sürümüdür: masanızdaki her bilgisayar için tek klavye ve fare. Aşağıdaki liste, 0.18.1 sürümünden bu yana nelerin değiştiğini söyler.

![Ortasında bir Mac bulunan ana bilgisayar penceresi ve çevresinde dört bağlı bilgisayar: ikisi Windows, biri Linux ve biri de başka bir Mac](/media/window-cross.en.webp)

## Yeni

- **Kutucuklarda gerçek duvar kâğıtları.** Bir kutucuk artık bilgisayarının gerçek duvar kâğıdını, varsayılan olarak net biçimde gösterir. İmleç bir kutucuğun üzerindeyken duvar kâğıdı buzlu cama dönüşür. İlk ekran ve denetlenen bir bilgisayarın penceresi de aynısını yapar. Duvar kâğıdı gelene kadar veya alınamadığında kutucuk renk bloklarını ya da renk geçişini korur.
- **Duvar kâğıdı nasıl iletilir.** Ana bilgisayar, bağlı her bilgisayardan duvar kâğıdının küçültülmüş bir kopyasını, en uzun kenarı en fazla 640 piksel olacak şekilde, şifreli bağlantı üzerinden alır. Kopya bellekte kalır ve yerel ağdaki duyurunun parçası değildir. Her iki bilgisayarda da bu sürüm gerekir.
- **Açık ve koyu.** Açık ve koyu sürümü olan bir duvar kâğıdı, masaüstünün kullandığı sürümde gösterilir ve açık ile koyu mod arasındaki geçişi izler.
- **Uygulama, tepsi ve menü çubuğu için yeni bir simge**: iki bilgisayar arasında bölünmüş bir tuş, dikişi geçen bir imleç.
- **Yükleyicilerde lisanslar.** Yükleyiciler RoamKey’in lisansını ve içerdikleri kütüphanelerin lisanslarını içerir.

## Düzeltilenler

- Pencereye gönderilen, yuva arabelleğinden büyük bir olay artık kesilmiyor.
- Okumayı bırakan bir pencerenin bağlantısı, diğerlerini bekletmek yerine kesiliyor.

## Bilinen sınırlar

- Yaklaşık 4 KB’tan uzun metin diğer bilgisayara kopyalanmaz.
- Windows’a ve Windows’tan dosya kopyalama yenidir ve daha fazla sınanması gerekir.
- Windows’ta `roamkey cli` ile gönderilen bir komut kaybolabilir.

## Yükseltme

RoamKey henüz kendini güncellemiyor. RoamKey’den çıkın, bu sürümü eskisinin üzerine kurun ve aynısını diğer bilgisayarlarınızda da yapın. Ayarlar ve bağlantılar korunur.

## İndirme

Yükleyiciler [indirme sayfasındadır](/download/).

| Sistem | Gereksinim |
| --- | --- |
| macOS | Apple silicon, macOS 15 veya üzeri |
| Windows | 64 bit Windows 10 veya üzeri, yönetici hakkı gerekmez |
| Linux ve Intel işlemcili Mac’ler | Kaynaktan derleyin; bkz. [Kaynaktan derleme](/docs/building-from-source/) |

Her iki yükleyici de imzalıdır ve macOS olanı Apple tarafından noter onayından geçirilmiştir. SHA-256 sağlama toplamları, sürümün `SHA256SUMS.txt` dosyasındadır. Bu sürümün kaynağından derlenirler ve kaynak GPL-3.0-or-later kapsamındadır. RoamKey, [Mousehop](https://github.com/jondkinney/mousehop) projesinin değiştirilmiş bir sürümüdür.
