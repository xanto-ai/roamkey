---
title: RoamKey iki veya daha fazla bilgisayarda nasıl kurulur
description: RoamKey’i her bilgisayarda açın, birini ana bilgisayar yapın, diğerlerini yerleşime sürükleyin ve ekran kenarından geçin. Bir bilgisayarın alabileceği üç rolle birlikte.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: İlk kurulumla ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.2
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

RoamKey’i her bilgisayarda açın. Klavye ve farenin bağlı olduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğer bilgisayarlar kendiliğinden görünür; tanıdığınız her birini yerleşime sürüklersiniz. Ardından sonraki bilgisayarı denetlemek için imleci ekran kenarından geçirin. Adres yazmanız gerekmez.

## Başlamadan önce

RoamKey’i her bilgisayara kurun; bkz. [RoamKey’i kurun](/docs/installation/). Bilgisayarlar aynı yerel ağda olmalıdır. RoamKey’i yalnızca güvendiğiniz bir ağda kullanın; nedenleri [RoamKey bağlantıyı nasıl şifreler](/docs/encryption/) sayfasında.

![Henüz hiçbir şey bağlanmadan önce RoamKey penceresi: bilgisayarın adı ve adresi ile “Bunu ana bilgisayar yap” düğmesi](/media/window-home.en.webp)

## Ana bilgisayarı kurun ve diğer bilgisayarları bağlayın

1. RoamKey’i her bilgisayarda açın. Her biri aynı küçük pencereyi gösterir: bilgisayarın adı, yerel ağdaki adresi, bir **Bunu ana bilgisayar yap** düğmesi ve “Ana bilgisayar, klavye ve farenin bağlı olduğu bilgisayardır” ipucu. Durum satırında “Ana bilgisayar bekleniyor…” yazar.
2. Klavye ve farenin bağlı olduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Pencere büyür ve “Yakındaki bilgisayarlar aranıyor…” yazar.
3. Diğer bilgisayarlar bu pencerede, tuvalin altındaki **Eklenmeyi bekleyen bilgisayarlar** bölümünde kartlar olarak tek tek belirir. Her kartın durumunda “Eklenmeyi bekliyor” yazar. Daha önce hiçbir ana bilgisayara katılmamış bir bilgisayarın kendi tarafında onaylayacağı bir şey yoktur, ama ana bilgisayar henüz ona bağlanmaz.
4. Tanıdığınız her bilgisayarın kartını yukarıdaki yerleşime sürükleyin ve o bilgisayarın durmasını istediğiniz yerde bırakın. Ana bilgisayar ona bağlanır, kutucuğunu oraya koyar ve onu hatırlar. Bundan sonra kendiliğinden bağlanır ve bir daha sorulmaz. Karttaki kapatma düğmesi (**Ekleme**) bilgisayarı bağlamadan bırakır ve kartı kaldırır.
5. Kutucukları, bilgisayarların masanızdaki yerleşimine uyana kadar sürükleyin.
6. İmleci, bir bilgisayarın kutucuğunun bu bilgisayarın kutucuğuna değdiği ekran kenarından geçirin. Klavye ve fare artık o bilgisayarı denetler. Böyle sürdürebilirsiniz: onun ötesindeki bir kutucuğa, o bilgisayarın kenarından da geçerek ulaşılır.

![“Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

3 ve 4 numaralı adımlar [Bilgisayar ekleyin](/docs/adding-a-computer/) sayfasında, 5 numaralı adım [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/) sayfasında ayrıntılı anlatılır. Başka bir ana bilgisayara ait olan veya önce soran bir bilgisayar farklı davranır; bkz. [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/).

## İlk kurulumdan sonra

Pencereyi kapatmak hiçbir bağlantıyı kesmez: RoamKey menü çubuğunda veya sistem tepsisinde çalışmaya devam eder.

RoamKey’i sonradan açan bir bilgisayar, ana bilgisayarın penceresi görünürken eklenmeyi bekleyen bir kart olarak kendiliğinden belirir. Kaçan bir bilgisayar olursa **Bul** düğmesine basın.

Otomatik bulma bir bilgisayarı bulamazsa, örneğin cihazların birbirini görmesini engelleyen bir misafir Wi-Fi ağında, bilgisayarı elle ekleyin. Bkz. [IP adresiyle bilgisayar ekleme](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Üç rol

Her bilgisayar tam olarak üç durumdan birindedir.

| Rol | Ne görürsünüz | Ne anlama gelir |
| --- | --- | --- |
| Bekleme | **Bunu ana bilgisayar yap** düğmeli ana ekran | Hiçbir şey paylaşılmaz. Bilgisayar bir ana bilgisayar tarafından bulunabilir. |
| Ana bilgisayar | Yerleşim tuvaliyle (her bilgisayar için bir kutucuk) daha büyük bir pencere, altında her yeni bilgisayar için bir kart içeren **Eklenmeyi bekleyen bilgisayarlar** bölümü, **Bul** ve **Ana bilgisayar olmayı bırak** | Klavye ve fare buraya bağlıdır. Yalnızca ana bilgisayarın klavyesi ve faresi diğer bilgisayarlara geçebilir. Ana bilgisayar, etkin her bilgisayara açık bir bağlantı tutar; bu yüzden her kutucuk bağlı olup olmadığını gösterir. Henüz eklenmemiş bir bilgisayar bağlı değildir. |
| Denetlenen | “Ana bilgisayara bağlı”, ana bilgisayarın adı, **Bu bilgisayarı ana bilgisayar yap** ve **Bağlantıyı kes** | Bir ana bilgisayar bu bilgisayarı denetler; klavye, fare, pano ve dosyalar paylaşılır. Bu bilgisayarın kendi klavyesi ve faresi yalnızca bu bilgisayarı yönetir. |

![Denetlenen bir bilgisayarın penceresi: ana bilgisayarına bağlı, “Bağlantıyı kes” ve “Bu bilgisayarı ana bilgisayar yap” düğmeleriyle](/media/window-member.en.webp)

Ana bilgisayar rolünü denetlenen bir bilgisayara taşımak için bkz. [Ana bilgisayarı başka bir bilgisayara devredin](/docs/changing-the-host/).

## Ana bilgisayar olmayı bırakma

**Ana bilgisayar olmayı bırak**, ana bilgisayarı ana ekrana döndürür; denetlediği bilgisayarlar beklemeye geçer. Ana bilgisayarın oluşturduğu bağlantılar ve yerleşim, kapalı olarak ayarlarında kalır. Konumlar, bu bilgisayar bir sonraki sefer ana bilgisayar olduğunda hâlâ oradadır.

Önceki bir sürümde elle yapılandırdığınız bağlantılar eskisi gibi her iki yönde çalışmayı sürdürür; bkz. [Yükseltme](/docs/installation/#upgrade-to-a-new-version).
