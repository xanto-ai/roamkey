---
title: RoamKey ayarları ve dil nasıl değiştirilir
description: Ayarlar penceresinde her ayarın nerede olduğu, arayüzün 18 dil arasında nasıl değiştirileceği ve çevirilerin neleri kapsamadığı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Ayarlar ve dille ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.0
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

**Ayarlar**’ı RoamKey penceresinin üst çubuğundaki Ayarlar düğmesiyle açın. Ayarlar, durumdan Genel’e ve Hakkında’ya kadar dokuz grupta toplanır. Dili değiştirmek için **Ayarlar › Genel › Dil** altında birini seçin: arayüz yeniden başlatmadan hemen değişir ve seçim hatırlanır.

## Ayarlar’daki gruplar

![Ayarlar penceresinin “Genel” grubu: dil, bilgisayar adı ve bağlantı noktası, sertifika parmak izi ve “Oturum açılışında başlat”](/media/window-general.en.webp)

Önceki sürümlerdeki uzun ayarlar sayfası artık **Ayarlar** penceresidir. Her şey hâlâ oradadır, şu gruplarda:

| Grup | İçerik |
| --- | --- |
| Girdiyi okuma ve uygulama durumu | Girdiyi okumanın ve uygulamanın açık olup olmadığı, **Yeniden etkinleştir** ile birlikte |
| Genel | **Dil**, bilgisayar adı ve bağlantı noktası, sertifika parmak izi, **Oturum açılışında başlat** |
| Denetlerken otomatik bırakma | Bırakma eşiği |
| Giden bağlantılar | **Ekle** (IP adresiyle) ve her bağlantı için kendi seçenekleriyle bir satır: pano ve dosya paylaşımı, Komut tuşunu Kontrol olarak kullanma, gerekli geçiş değiştirici tuşu, bağlantı adresi |
| Gelen bağlantılar | **Yetkilendir**, yetkili bilgisayarların listesi, **Bir ana bilgisayara katılmadan önce sor** |
| Ağ keşfi | mDNS keşfi |
| Pano gizliliği | Hariç tutulan uygulamalar |
| Bırakma kısayolu | Fareyi bırakan tuş birleşimi |
| Hakkında | Sürüm, derleme, kaynak kodu |

Tuvaldeki bir kutucukta **Ayrıntılar…** seçeneğini seçmek, **Ayarlar**’ı o bilgisayarın satırı genişletilmiş olarak açar.

Bu sayfalar seçenekleri açıklar: **Ekle** ve **Yetkilendir** için [Bilgisayar ekleyin](/docs/adding-a-computer/), **Bir ana bilgisayara katılmadan önce sor** için [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/), paylaşım ve hariç tutulan uygulamalar için [Pano eşitleme nasıl çalışır](/docs/clipboard-sync/), bir bağlantının seçenekleri için [Yapılandırma dosyası](/docs/configuration/).

## Dili değiştirme

![Ana bilgisayar penceresi diller arasında, ardından koyu moda geçiyor](/media/languages.webp)

Arayüz 18 dilde sunulur. Her biri dil seçicide kendi adıyla listelenir:

English, 简体中文 (Çince, Basitleştirilmiş), 繁體中文 (Çince, Geleneksel), Español (İspanyolca), العربية (Arapça), Bahasa Indonesia (Endonezce), Português (Brasil) (Portekizce, Brezilya), Français (Fransızca), 日本語 (Japonca), Русский (Rusça), Deutsch (Almanca), Italiano (İtalyanca), Nederlands (Felemenkçe), Polski (Lehçe), Türkçe (Türkçe), Tiếng Việt (Vietnamca), 한국어 (Korece) ve हिन्दी (Hintçe).

Seçicinin ilk girdisi olan **Sistemle aynı** varsayılandır.

Seçim `config.toml` içinde `ui_language` olarak saklanır ve RoamKey’in gönderdiği bildirimler de aynı dili kullanır. Komut satırı çıktısı ve günlük İngilizce kalır.

Arapça sağdan sola gösterilir. Yerleşim tuvali yansıtılmaz: sağdaki bir bilgisayar yine sağda çizilir; böylece gerçek yönler doğru kalır.

## Sistemle aynı nasıl seçer

RoamKey, sistemin tercih edilen diller listesini gezer ve sahip olduğu ilk dili kullanır. Hiçbirine sahip değilse İngilizce kullanır. Bölgesel çeşitler ait oldukları dile eşlenir ve her dilin tek bir çevirisi vardır:

- Portekiz’den Portekizce, Brezilya Portekizcesini gösterir. Herhangi bir bölgeden İspanyolca, tek İspanyolca çeviriyi gösterir.
- Geleneksel yazılı veya Tayvan, Hong Kong ya da Makao’dan Çince, Geleneksel Çinceyi gösterir. Diğer her Çince, Basitleştirilmiş Çinceyi gösterir.
- Sistem dilleri önce İsveççe, sonra Almanca ise arayüz Almanca olur.

## Bilinen sınırlamalar

- Birkaç metin GTK ve libadwaita’dan gelir ve RoamKey’de seçilen dili izlemez: metin alanlarının bağlam menüsü (Kes, Kopyala, Yapıştır, Tümünü seç, Emoji ekle), uygulama listesindeki “Ara” ipucu, bildirimlerin kapat düğmesinin araç ipucu ve ekran okuyucuların seslendirdiği düğme adları.
- Bir dil yalnızca bilgisayarda onu gösterebilen yazı tipleri varsa sunulur. Bu, Çince, Japonca, Korece, Rusça, Arapça ve Hintçe için denetlenir. Sistem dilinde bunlar yoksa RoamKey İngilizce kullanır.
- macOS izin istemlerinin metni, RoamKey’de seçilen dili değil, sistem dilini izler.
- Linux masaüstü girdisi ve yazılım merkezi bilgileri mevcut dillerini (İngilizce, Almanca ve Basitleştirilmiş Çince) korur.
- Çeviriler yapay zekâyla üretildi ve ana dili konuşanlar tarafından gözden geçirilmedi. Otomatik denetimler eksik çevirileri, tutarlı terimleri ve kesilmiş metni kapsar; bir cümlenin doğal okunup okunmadığını kapsamaz. Düzeltmeler memnuniyetle karşılanır.
