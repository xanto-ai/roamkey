---
title: Bir bilgisayarı kim denetleyebilir ve ne zaman önce sorar
description: Bir bilgisayar bir ana bilgisayara ne zaman kendiliğinden katılır, ne zaman önce size sorar, Bağlantıyı kes ne yapar ve ana bilgisayar çevrimdışı olduğunda ya da değiştiğinde ne olur.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bir ana bilgisayara katılmayla ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Bir bilgisayar bir ana bilgisayara yalnızca tek bir durumda kendiliğinden katılır: hiç ana bilgisayara katılmamıştır, tam olarak bir tane görmektedir ve RoamKey başladığından beri başka bir ana bilgisayar görmemiştir. Diğer her durumda size sorar veya hiçbir şey yapmaz. Daha önce bir ana bilgisayara katılmış olan bir bilgisayar yalnızca o ana bilgisayarı kabul eder.

![Denetlenen bir bilgisayarın penceresi: ana bilgisayarına bağlı, “Bağlantıyı kes” ve “Bu bilgisayarı ana bilgisayar yap” düğmeleriyle](/media/window-member.en.webp)

## Her durumda ne olur

Tablo, denetlenecek bilgisayarı anlatır. İletilerde NAME, ana bilgisayarın adını temsil eder.

| Durum | Ne olur |
| --- | --- |
| Hiç ana bilgisayara katılmamıştır, tam olarak bir tane görür ve RoamKey başladığından beri başka bir ana bilgisayar görmemiştir | Aynı anda başka bir ana bilgisayar çıkarsa diye yaklaşık 3 saniye izledikten sonra o ana bilgisayara kendiliğinden katılır. |
| Hiç ana bilgisayara katılmamıştır, tam olarak bir tane görür, ama RoamKey başladığından beri iki veya daha fazlasını görmüştür | Kendiliğinden katılmaz. **Bir ana bilgisayara katılmadan önce sor** açıkken yeni bir ana bilgisayar için yaptığı gibi sorar: “NAME adlı ana bilgisayar bu bilgisayarı denetlemek istiyor. Öncekinin yerine ona katılmak ister misiniz?”, **Katıl** ve **Katılma** düğmeleriyle. |
| Hiç ana bilgisayara katılmamıştır ve birkaç tane görür | Onları listeler (“Yakında birkaç ana bilgisayar var. Birini seçin”) ve sizin **Katıl** ile birini seçmenizi bekler. Birini reddederseniz kalanlara yine kendiliğinden katılmaz. |
| Daha önce bir ana bilgisayara katılmıştır | Yalnızca o ana bilgisayarı kabul eder. Ana bilgisayar geri geldiğinde bağlantı kendiliğinden sürer. |
| Farklı bir ana bilgisayar görünür | Katılmaz. Sorar: “NAME adlı ana bilgisayar bu bilgisayarı denetlemek istiyor. Öncekinin yerine ona katılmak ister misiniz?”, **Katıl** ve **Katılma** düğmeleriyle. Katılırsanız önceki ana bilgisayarın erişimi hemen kesilir. **Katılma** seçimi RoamKey yeniden başlayana kadar hatırlanır. |
| **Bir ana bilgisayara katılmadan önce sor** açıktır | Her yeni ana bilgisayar için önce sorulur. Zaten ait olduğu ana bilgisayarlar sormadan yeniden bağlanır. |
| **Bağlantıyı kes** düğmesine bastınız | Ana bilgisayar erişimini hemen kaybeder ve bilgisayar ana ekrana döner. Kendiliğinden asla yeniden bağlanmaz: o ana bilgisayar ağdayken ana ekran “NAME adlı ana bilgisayara yeniden bağlan” seçeneğini sunar ve bağlantıyı yalnızca ona tıklamak geri getirir. Bu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklamak da bağlantısı kesilmiş durumu sona erdirir. |

![Bir bilgisayarın, ait olmadığı bir ana bilgisayara katılmadan önce sorduğu soru: “Katılma” ve “Katıl” düğmeleri](/media/window-stranger-host.en.webp)

## Bir ana bilgisayara katılmadan önce sor

**Bir ana bilgisayara katılmadan önce sor** anahtarı **Ayarlar**’da, Gelen bağlantılar grubundadır. Bir bilgisayarın sizin yanıtınız olmadan yeni bir ana bilgisayara asla katılmaması gerekiyorsa açın. Siz yanıtlayana kadar bilgisayar o ana bilgisayarın penceresinde gösterilmez.

![Ayarlar penceresinde “Bir ana bilgisayara katılmadan önce sor” anahtarı, açık](/media/window-ask-before.en.webp)

Bir bilgisayarın gördüğü ana bilgisayarların kaydı yalnızca RoamKey çalışırken tutulur. Nedeni [RoamKey bağlantıyı nasıl şifreler](/docs/encryption/#how-a-computer-decides-to-join) sayfasında açıklanır.

## Ana bilgisayar çevrimdışı olduğunda veya ana bilgisayar olmayı bıraktığında

Ana bilgisayar, çıktığı veya uykuya geçtiği için ağdan kaybolursa denetlenen bilgisayar kendi ekranında kalır ve “Ana bilgisayar çevrimdışı” gösterir. Ana bilgisayar döndüğünde kendiliğinden toparlanır.

Ana bilgisayar, ana bilgisayar olmayı bırakırsa bilgisayar ana ekrana döner ama onu hâlâ hatırlar ve o yeniden ana bilgisayar olduğunda ona yeniden katılır.

## Aynı anda iki ana bilgisayar

Kendisi ana bilgisayar olan bir bilgisayar başka bir ana bilgisayara asla katılmaz. İki bilgisayar yaklaşık aynı anda ana bilgisayar yapılırsa ikisi de ana bilgisayar olarak kalır ve diğerleri seçim yapmanızı ister.

![Yakında iki ana bilgisayar gören ve hangisine katılacağını soran bir bilgisayarın penceresi](/media/window-choose-host.en.webp)

Ana bilgisayar rolünü bilerek bir bilgisayardan diğerine taşımak için bkz. [Başka bir bilgisayarı ana bilgisayar yapın](/docs/changing-the-host/). Ana bilgisayarın kendini duyuran bir bilgisayara nasıl davrandığı [Bilgisayar ekleyin](/docs/adding-a-computer/) sayfasında anlatılır.
