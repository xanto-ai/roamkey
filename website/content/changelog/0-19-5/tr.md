---
title: RoamKey 0.19.5
description: Görüntü hizmeti yeniden başladıktan sonra Mac'i yeniden kontrol edin ve işaretçiyi görünmeyen sanal ekranlar yerine gerçek ekranlarda tutun.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: RoamKey logosunun yanında RoamKey 0.19.5 yazısı
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5, 2026-12-30 tarihinde yayımlandı. Kontrol edilen bir Mac'e erişilememesine veya işaretçinin göremediğiniz bir ekrana gönderilmesine yol açabilen iki macOS sorununu düzeltir. Önceki genel sürüm 0.19.2 idi.

![Kontrol edilen Mac penceresinde Studio Mac'in MacBook'a bağlı olduğu ve Disconnect ile Make This the Host Instead düğmelerinin göründüğü ekran](/media/window-member.en.webp)

## Görüntü hizmeti yeniden başladıktan sonra Mac yeniden kontrol edilebilir

Mac'in ekranı kararıp Mac yeniden başlatılmadan macOS parola istediğinde, RoamKey çalışmaya devam ederken o Mac'in ekranıyla çalışan bağlantısını kaybedebiliyordu. Bundan sonra işaretçi Mac'e girmeyi reddediyor, RoamKey'den çıkmak veya daha yeni bir sürüm kurmak geride kalan arka plan sürecini değiştirmiyordu.

0.19.5'te arka plan süreci onu başlatan uygulamayla birlikte kapanır ve RoamKey başlarken geride kalmış bir süreci değiştirir. İşaretçiyi taşıdığınız Mac'e bu sürümü kurun; özellikle o Mac'te bu sorun görüldüyse.

## İşaretçi görebildiğiniz ekranlarda kalır

Bazı uzaktan kontrol programları monitörün yanına sanal bir ekran ekler. Önceki RoamKey sürümleri işaretçiyi, tıklamaların çalıştığı ancak hiçbir şeyin görünmediği bu ekrana gönderebiliyordu. RoamKey 0.19.5 bunun yerine gerçek ekranları ve AirPlay ekranlarını kullanır. Monitörü olmayan bir Mac yine sanal ekranını kullanır, bu nedenle kontrol edilebilir.

## Her bilgisayarı yükseltin

Aynı sürümü kullanmaları için tüm bilgisayarlarınıza 0.19.5'i kurun. Bu sürümde Windows davranışında yenilik yoktur, ancak tüm bilgisayarları tek sürümde tutmak ana bilgisayar ile kontrol edilen bilgisayarlar arasındaki farkları önler.

macOS yükleyicisi Apple tarafından noter onaylıdır. Windows yükleyicisi, ana program ve kaldırıcı imzalıdır ve zaman damgası taşır. Yükleyicileri [indirme sayfasından](/download/) indirin veya [GitHub sürümüne](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release] bakın. Önceki sürümün üzerine kurduğunuzda ayarlarınız ve bağlantılarınız korunur.

[^release]: RoamKey 0.19.5 sürüm notları ve dosyaları, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
