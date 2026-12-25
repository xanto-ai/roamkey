---
title: "RoamKey 18 dilde: arayüz ve web sitesi"
description: RoamKey ve web sitesinin hangi 18 dili konuştuğu, dilin nasıl seçildiği, çevirilerin nasıl yapıldığı ve bunlardan birindeki bir hatanın nasıl bildirileceği.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu yazının başlığı, RoamKey logosunun yanında
topic: t009
related: [docs/settings-and-language, blog/introducing-roamkey, docs/getting-started]
---

RoamKey arayüzü 18 dilde sunulur ve bu web sitesi de öyle. Bu yazı dilleri listeler, dilin uygulamada ve sitede nasıl seçildiğini açıklar ve çevirilerin nasıl yapıldığını açıkça söyler: yapay zekâyla, ana dili konuşanlar tarafından gözden geçirilmeden. Bir hata bulursanız bize bildirin; son bölüm nasıl yapılacağını söyler.

## Diller

English, 简体中文 (Basitleştirilmiş Çince), 繁體中文 (Geleneksel Çince), Español (İspanyolca), العربية (Arapça), Bahasa Indonesia (Endonezce), Português (Brasil) (Brezilya Portekizcesi), Français (Fransızca), 日本語 (Japonca), Русский (Rusça), Deutsch (Almanca), Italiano (İtalyanca), Nederlands (Felemenkçe), Polski (Lehçe), Türkçe (Türkçe), Tiếng Việt (Vietnamca), 한국어 (Korece) ve हिन्दी (Hintçe).

![Ana bilgisayar penceresi diller arasında, ardından koyu moda geçiyor](/media/languages.webp)

## Uygulama nasıl seçer

Varsayılan olarak uygulama sistemi izler. Ayarın adı **Sistemle aynı**’dır. RoamKey, sistemin tercih edilen diller listesini gezer ve desteklediği ilk dili kullanır. Hiçbirini desteklemiyorsa İngilizce kullanır.

Her dilin tek bir çevirisi vardır; bu yüzden bölgesel çeşitler onu paylaşır:

- Portekiz’den Portekizce, Brezilya Portekizcesini gösterir. Herhangi bir bölgeden İspanyolca, tek İspanyolca çeviriyi gösterir.
- Geleneksel yazılı veya Tayvan, Hong Kong ya da Makao’dan Çince, Geleneksel Çinceyi gösterir. Diğer her Çince, Basitleştirilmiş Çinceyi gösterir.
- Sistem önce İsveççeyi, ikinci olarak Almancayı listeliyorsa arayüz Almanca olur.

Kendiniz seçmek için **Ayarlar**’ı açın, Genel bölümüne gidin ve **Dil** seçeneğini değiştirin. Arayüz yeniden başlatmadan hemen değişir ve seçim hatırlanır. RoamKey’in bildirimleri aynı dili kullanır. Komut satırının çıktısı ve günlük İngilizce kalır.

![Ayarlar penceresinin “Genel” grubu: dil, bilgisayar adı ve bağlantı noktası, sertifika parmak izi ve “Oturum açılışında başlat”](/media/window-general.en.webp)

Arapça sağdan sola gösterilir. Yerleşim tuvali yansıtılmaz: masanızın sağındaki bir bilgisayar yine sağda çizilir.

## Web sitesi nasıl seçer

Bu sitenin sayfaları 18 dilin hepsinde, her biri kendi adresinde bulunur. Site sizi kendiliğinden başka bir dile yönlendirmez. Bir İngilizce sayfa açarsanız ve tarayıcınız diğer dillerden birini tercih ediyorsa küçük bir bildirim sayfanın sizin dilinizde de olduğunu söyler ve ona bağlantı verir. Bildirimi kapatabilirsiniz ve tarayıcınız bunu hatırlar. Her sayfanın üstündeki dil menüsü istediğiniz zaman geçiş yapar.

Çevrilmiş makalelerin arayüzle aynı sözcükleri kullanması amaçlanır. İngilizce uygulamada **Discover** adı verilen bir düğme, bir Almanca makalede Almanca uygulamadaki adıyla geçmelidir.

## Çeviriler nasıl yapıldı

Arayüzün ve web sitesinin çevirileri yapay zekâyla üretildi. Ana dili konuşanlar tarafından gözden geçirilmediler. Uygulama için otomatik denetimler hiçbir metnin eksik olmadığından, terimlerin tutarlı kullanıldığından ve hiçbir metnin kesilmediğinden emin olur. Bir cümlenin doğal okunup okunmadığını söyleyemezler.

Bu yüzden bir cümle kasıntılı duyulabilir veya ana dili konuşan birinin seçmeyeceği bir sözcük kullanabilir. Bu sitenin çevrilmiş bir sayfası İngilizce sayfadan farklıysa İngilizce sayfa geçerlidir.

## Çevrilmeden kalanlar

- Uygulamadaki birkaç metin RoamKey’den değil, arayüz araç takımından gelir ve RoamKey’de seçilen dili izlemez: örneğin Kes, Kopyala ve Yapıştır içeren metin alanı menüsü ve ekran okuyucuların seslendirdiği düğme adları.
- macOS’un izin istemleri sistemin dilini izler.
- Bir dil yalnızca bilgisayarda onu gösterebilen yazı tipleri varsa sunulur. Bu, Çince, Japonca, Korece, Rusça, Arapça ve Hintçe için denetlenir.
- Linux’ta masaüstü girdisi yalnızca İngilizce, Almanca ve Basitleştirilmiş Çince olarak vardır.

## Bir hatayı bildirin

Düzeltmeler memnuniyetle karşılanır.

- Bu web sitesinde çevrilmiş her sayfanın altında bir bağlantı vardır: “Çeviride bir hata mı buldunuz? Bize bildirin”. Makalelerde metnin altında benzer bir bağlantı bulunur.
- Uygulama için [GitHub’da bir konu açın](https://github.com/xanto-ai/roamkey/issues).

İkisi de GitHub’daki konu izleyicisine götürür. Lütfen hangi dili kastettiğinizi, metnin nerede göründüğünü ve onun yerine ne yazması gerektiğini söyleyin.

Dil ayarı ve Ayarlar penceresinin geri kalanı [Ayarlar ve dil](/docs/settings-and-language/) sayfasında anlatılır.
