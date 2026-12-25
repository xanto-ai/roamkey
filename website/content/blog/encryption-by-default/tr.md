---
title: "Varsayılan olarak şifreleme: RoamKey neyi korur, neyi korumaz"
description: RoamKey bilgisayarlarınız arasındaki her bağlantıyı şifreler. Bunun neyi kapsadığı, kendiliğinden katılmanın neye izin verip neye vermediği ve hangi risklerin kaldığı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu yazının başlığı, RoamKey logosunun yanında
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Klavye paylaşan bir program, parolalar dahil yazdığınız her şeyi bir bilgisayardan diğerine taşır. RoamKey bu trafiğin tamamını şifreler. Şifreleme, tek ücretsiz sürümün parçasıdır; bir ek değildir ve ücretsizdir. Bu yazı nelerin korunduğunu, bilgisayarların birbirine nasıl katıldığını ve hangi risklerin kaldığını anlatır.

## Neler şifrelenir

- **Klavye ve fare girdisi** DTLS ile iletilir. RoamKey, [WebRTC.rs](https://github.com/webrtc-rs/webrtc) projesinin DTLS uygulamasını kullanır.
- **Dosyalar** TLS ile iletilir. Pano metni, klavye ve fareyle aynı bağlantıyı, uzunsa dosyalarla aynı bağlantıyı kullanır.
- **Kutucuktaki duvar kâğıdı.** Ana bilgisayar, her bilgisayarın duvar kâğıdının küçültülmüş bir kopyasını şifreli bağlantı üzerinden ve yalnızca bağlı olduğu bir bilgisayardan alır.

Her bilgisayarın kendi sertifikası vardır ve sertifikanın parmak izi, bilgisayarların birbirini tanıma yoludur.

Bir ana bilgisayara kendiliğinden katılmış bir bilgisayar, elle kurduğunuz bir bilgisayarla tamamen aynı şekilde korunur. Katılma yalnızca hangi parmak izinin yetkili bilgisayarlar listesine yazılacağını belirler. Şifreleme aynıdır.

![Tuş vuruşları ve pano içeriği, ana bilgisayarla diğer bilgisayarlar arasında yerel ağ içinde şifreli bağlantılarla taşınır; dışarıdaki buluta giden bir hat yoktur](/media/local-only.webp)

## Ağınızda neler herkese açıktır

İki bilgisayar bağlanmadan önce birbirini bulmak zorundadır. Her bilgisayar kendini yerel ağda duyurur ve bu duyurular herkese açıktır ve kimlikleri doğrulanmaz. Aynı ağdaki her cihaz onları görebilir ve her cihaz bir tane gönderebilir.

Bir duyuru, bilgisayarın adını ve adreslerini, sistemini ve rolünü, sertifikasının parmak izini ve ana bilgisayarın bulanık bir kutucuk için kullandığı duvar kâğıdının 40 ortalama rengini içerir. 40 renk bloğunda hiçbir şey metin veya yüz olarak okunamaz, ama ağdaki diğer cihazlar onları görebilir.

## Kendiliğinden katılma neye izin verir

RoamKey, adres yazmadan kendini kurar. İki kural bunun nelere izin verdiğini sınırlar.

**Ana bilgisayar yeni bir bilgisayara kendiliğinden bağlanmaz.** Ana bilgisayarınıza ait olduğunu duyuran bir bilgisayar yalnızca **Eklenmeyi bekleyen bilgisayarlar** altında bir kart olarak gösterilir. Siz onu yerleşime sürükleyene kadar ana bilgisayar ona bağlanmaz, ona klavye veya fare girdisi, pano metni ya da dosya bildirimi göndermez ve onun ana bilgisayarın panosunu değiştirmesine izin vermez.

![Ana bilgisayar penceresi: tuvalde bağlı bir bilgisayar ve altında, eklenmeyi bekleyen iki yeni bilgisayarın kartları](/media/window-allow.en.webp)

**Denetlenen bir bilgisayar yalnızca tek bir durumda kendiliğinden katılır.** Hiç ana bilgisayara katılmamıştır ve RoamKey başladığından beri tam olarak bir ana bilgisayar görmüştür. Diğer her durumda size sorar veya hiçbir şey yapmaz. Zaten bir ana bilgisayara ait olan bir bilgisayar, o bilgisayarda siz yanıt vermeden başka bir ana bilgisayarın kendisini denetlemesine asla izin vermez. Ana bilgisayar değişikliği ayrıca ele alınır: eski ana bilgisayar bunu şifreli bağlantısı üzerinden, yalnızca kendisine ait bilgisayarlara duyurur ve denetlenen bir bilgisayar yalnızca kaydettiği yerleşimde bulunan yeni bir ana bilgisayarı izler.

Ana bilgisayar kendisine katılmış bir bilgisayara bağlanırken sertifika parmak izinin, o bilgisayarın duyurduğu parmak izi olup olmadığını denetler. Değilse ana bilgisayar bağlantıyı kapatır, kutucukta Çevrimdışı görünür ve günlüğe bir uyarı yazılır.

## Neye karşı korumaz

- **Yanlış bilgisayarı eklemek.** Karttaki ad ve adres sahte olabilir. Parmak izi sahte olamaz ama kart onu göstermez. Eklediğiniz anda o bilgisayar klavye ve fare girdinizi alır, panoyu ve dosyaları hemen paylaşır ve siz bırakma kısayoluna basana veya imleci geri itene kadar imlecinizi üzerinde sıkıştırabilir.
- **Önce görünen sahte bir ana bilgisayar.** Hiç ana bilgisayara katılmamış bir bilgisayar, gördüğü tek ana bilgisayara katılır. Bir saldırganın ana bilgisayarı sizinkinden önce görünürse veya sizinkinin görünmesi engellenirse bilgisayar saldırganın ana bilgisayarına katılır. İki veya daha fazla ana bilgisayar görmesi onu bunun yerine sormaya iter, ama bu yalnızca soruyu fark ettiğinizde korur.
- **Güvenilmeyen bir ağdaki müdahale.** Bir cihaz bir bilgisayarı çevrimdışı gösterebilir veya **Eklenmeyi bekleyen bilgisayarlar** bölümünü kartlarla doldurabilir. Bu bir hizmet engelleme saldırısıdır, denetimi ele geçirme değil. RoamKey’deki denetimler zararı azaltır; böyle bir ağı güvenli yapmaz.
- **IP adresiyle eklenen bilgisayarlar.** Böyle bir bağlantının kayıtlı parmak izi yoktur; bu yüzden ana bilgisayar hangi bilgisayarın yanıt verdiğini denetlemez ve bağlantı, sizin bilgisayarı eklemeniz beklenmeden kurulur.
- **Zamanlama saldırıları.** Zamanlama yan kanal saldırılarına karşı şu anda herhangi bir önlem yoktur.

## Neler yapabilirsiniz

- RoamKey’i yalnızca güvendiğiniz bir ağda kullanın.
- Yalnızca tanıdığınız bilgisayarları ekleyin. Emin değilseniz kartı kapatın (**Ekleme**).
- Hiçbir zaman kendiliğinden bir ana bilgisayara katılmaması gereken bir bilgisayarda Ayarlar’da, Gelen bağlantılar altında **Bir ana bilgisayara katılmadan önce sor** seçeneğini açın. Bu durumda her yeni ana bilgisayar için önce sorulur.
- Bir bilgisayarı yanlışlıkla eklediyseniz onu Ayarlar’da, Giden bağlantılar altında silin. Silme kalıcı değildir: o cihaz hâlâ size ait olduğunu duyuruyorsa **Bul** düğmesine bastığınızda veya bu bilgisayarı yeniden ana bilgisayar yaptığınızda **Eklenmeyi bekleyen bilgisayarlar** altında yeniden görünür ve yeniden eklenmesi gerekir. Yeniden başlatma onu geri getirmez. Denetlenen bir bilgisayarda bir ana bilgisayarı yetkili bilgisayarlar listesinden kaldırmak bağlantısını hemen kapatır.

Tüm kurallar belgelerdedir: [Şifreleme](/docs/encryption/) ve [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/). Sık sorulan soruların kısa yanıtları [SSS](/faq/) sayfasındadır.
