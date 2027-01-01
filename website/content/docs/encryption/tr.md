---
title: RoamKey bağlantıyı nasıl şifreler
description: RoamKey’in neleri şifrelediği, ana bilgisayarın bağlanmadan önce neleri denetlediği, her yeni bilgisayarı neden kendiniz eklediğiniz ve güvenilmeyen bir ağda kalan riskler.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Şifrelemeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey klavye ve fare girdisini DTLS ile, dosyaları TLS ile şifreler ve her bilgisayarın kendi sertifikası vardır. Her bağlantı şifrelidir. Yeni bulunan bir bilgisayar, siz onu ana bilgisayarda ekleyene kadar hiçbir şey almaz. Yerel ağdaki duyuruların kimliği doğrulanmaz; bu yüzden RoamKey’i yalnızca güvendiğiniz bir ağda kullanın.

## Neler şifrelenir

RoamKey, [WebRTC.rs](https://github.com/webrtc-rs/webrtc) projesinin DTLS uygulamasını kullanır. Zamanlama yan kanal saldırılarına karşı şu anda herhangi bir önlem yoktur.

Bir ana bilgisayara kendiliğinden katılmış bir bilgisayar, elle yetkilendirdiğiniz bir bilgisayarla tamamen aynı şekilde korunur: klavye, fare ve kısa pano metni için aynı DTLS şifrelemesi, dosyalar ve daha uzun metin için aynı TLS. Katılma yalnızca hangi parmak izinin yetkili listeye yazılacağını belirler. Şifreleme ayarları aynıdır.

![Tuş vuruşları ve pano içeriği, ana bilgisayarla diğer bilgisayarlar arasında yerel ağ içinde şifreli bağlantılarla taşınır; dışarıdaki buluta giden bir hat yoktur](/media/local-only.webp)

Ana bilgisayar kendisine katılmış bir bilgisayara bağlanırken, o bilgisayarın sertifika parmak izinin, bilgisayarın duyurduğu parmak izi olup olmadığını denetler. Uyuşmazlık bağlantıyı kapatır, kutucukta Çevrimdışı görünür ve günlüğe bir uyarı yazılır. Kayıtlı parmak izi olmayan bağlantılar, yani IP adresiyle eklenenler, denetlenmez.

## Her yeni bilgisayarı neden kendiniz eklersiniz

Ana bilgisayar yeni bir bilgisayara kendiliğinden bağlanmaz. “Ben size aitim” diye duyuru yapan bir bilgisayar, siz onu yerleşime sürükleyene veya menüsünde **Ekle** seçeneğini seçene kadar yalnızca **Eklenmeyi bekleyen bilgisayarlar** altında bir kart olarak gösterilir. Bundan önce ana bilgisayar ona bağlanmaz, ona bir yan vermez, ona klavye veya fare girdisi, pano metni ya da dosya bildirimi göndermez ve onun ana bilgisayarın panosunu değiştirmesine izin vermez. Bu, yalnızca ana bilgisayara ait olduğunu iddia eden bir cihaza karşı başlıca korumadır.

Bir bilgisayarı eklemek, paylaşıma rıza anlamına gelir. Eklediğiniz bir bilgisayar hemen bağlanır ve pano metnini ile dosyaları ilk andan itibaren olağan anahtarlara göre paylaşır; ana bilgisayar imlecin ona girmesini beklemez. Bu, ana bilgisayarın yapılandırmasında hatırlanır (`entered = true`). Klavye ve fare aktarımı ile dosyaların Mac’ler arasında sürüklenmesi bundan etkilenmez.

**Ekleme**, **Sil** gibi yapılandırmaya kaydedilir; bu yüzden kart yeniden başlatmadan sonra da gelmez. **Bul** düğmesi veya yeniden ana bilgisayar olmak onu geri getirir. Ana bilgisayar penceresi görünmüyorsa bildirim vermez; bu yüzden bekleyen bir kart fark edilmeyebilir. Adımlar [Bilgisayar ekleyin](/docs/adding-a-computer/) sayfasındadır.

![Ana bilgisayar penceresi: tuvalde bağlı bir bilgisayar ve altında, eklenmeyi bekleyen iki yeni bilgisayarın kartları](/media/window-allow.en.webp)

## Bir bilgisayar katılmaya nasıl karar verir

- Zaten bir ana bilgisayara ait olan bir bilgisayar, o bilgisayarda siz yanıt vermeden başka bir ana bilgisayarın kendisini denetlemesine asla izin vermez.
- Hiçbir ana bilgisayara ait olmayan bir bilgisayar, yalnızca RoamKey başladığından beri tam olarak bir ana bilgisayar görmüşse kendiliğinden katılır. Bir çalışma boyunca gördüğü her ana bilgisayarı hatırlar (32’ye kadar; bunun ötesinde birkaç tane görmüş sayılır). İki veya daha fazlasını gördükten sonra, yalnızca biri kalmış olsa bile bunun yerine sorar: ağda bir ana bilgisayar varsa **Katıl** ve **Katılma** düğmeli bir soru, birkaç tane varsa seçilecek bir liste.
- Bu bellek RoamKey yeniden başladığında temizlenir. **Katıl** veya **Yeniden bağlan** düğmesine kendiniz basmanız onun tarafından asla engellenmez.

Tüm durumlar [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/) sayfasında listelenir.

## Duyuruların kimliği doğrulanmaz

Yerel ağdaki duyuruların kimliği doğrulanmaz; bu yüzden RoamKey onlara körü körüne güvenmez. Birkaç duyuru aynı sertifika parmak izini öne sürüyor ve birbiriyle çelişiyorsa ana bilgisayar o bilgisayarı tartışmalı sayar. Duyurular yeniden uyuşana kadar, bu duyurulara dayanarak o bilgisayar için bağlantı oluşturmaz, onu kapatmaz, adresini değiştirmez ve eski bir bağlantıyı devralmaz. Bir bilgisayar, parmak izini öne süren her duyuru ortadan kalktıktan sonra çevrimdışı gösterilir.

Bu yalnızca beceriksiz müdahalelere karşı korur. Başka bir bilgisayarın duyurusunu birebir kopyalayan veya onu o bilgisayar adına geri çeken bir cihaz, onu ana bilgisayarda çevrimdışı, kapalı veya ulaşılamaz gösterebilir. Ama bu yolla hiçbir şeyin denetimini ele geçiremez; çünkü ana bilgisayar bağlanırken sertifika parmak izini yine denetler.

## Önceki sürümlerden bağlantılar

Ana bilgisayarın, yeni bilgisayarları henüz sormayan bir sürümde kendiliğinden oluşturduğu bağlantılar zaten izinli sayılır ve sormaz. Eski kuralı korurlar: böyle bir bilgisayar, bağlantı kurulmuş ve sürüm el sıkışması tamamlanmışken imleci ona bir kez taşıyana kadar pano metni veya dosya almaz. Ona ilk geçiş her iki yönü de açar ve ana bilgisayar, kaydettiği son pano metnini ona bir kez gönderir.

IP adresiyle eklediğiniz bilgisayarlar ve bilgisayar kendini duyurduğunda ana bilgisayarın devraldığı eski elle bağlantılar engellenmez. Bu kuralı ana bilgisayar uygular; denetlenen bilgisayar onu denetlemez.

## Ana bilgisayarı değiştirme

Ana bilgisayar rolünün devri, eski ana bilgisayar tarafından şifreli bağlantısı üzerinden ve yalnızca kendisine ait bilgisayarlara duyurulur. Denetlenen bir bilgisayar yalnızca kaydettiği yerleşimde bulunan yeni bir ana bilgisayarı izler ve **Bağlantıyı kes** düğmesine bastıysanız izlemez. Devredilen yerleşimde bulunan bilgisayarlar, yeni ana bilgisayarda eklenmiş sayılır. Daha sonra görünen bilgisayarların yine eklenmesi gerekir; **Bağlantıyı kes** ve ardından **Bunu ana bilgisayar yap** yapıldıktan sonra her bilgisayarın da öyle. Bkz. [Başka bir bilgisayarı ana bilgisayar yapın](/docs/changing-the-host/).

## Duvar kâğıdı ve yetkili liste

Bir bilgisayarın duvar kâğıdı o bilgisayardan iki biçimde çıkar. Ağ duyurusundaki 40 ortalama rengi, yerel ağdaki her cihaz okuyabilir. Net, küçültülmüş sürüm (en uzun kenarı 640 piksel) yalnızca bu bilgisayarın bağlı olduğu ana bilgisayara şifreli bağlantı üzerinden gider ve bellekte kalır. Ayrıntılar [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/#wallpaper-on-the-tiles) sayfasındadır.

Bir bilgisayarı yetkili listeden **Ayarlar**’da (Gelen bağlantılar) veya yapılandırma dosyasını düzenleyerek kaldırmak, o bilgisayarın bu bilgisayara açık bağlantısını kapatır ve çalışan dosya aktarımlarını hemen durdurur.

## Bilinen riskler

Katılma, denetlenen tarafta kendiliğinden olur ve bulma, yerel ağdaki her cihazın gönderebileceği duyurulara dayanır. RoamKey böyle bir cihazın yapabileceklerini sınırlar ama riski ortadan kaldırmaz.

- **Ana bilgisayarda.** Ana bilgisayar, “Ben size aitim” diyen bir duyuruya hâlâ inanır; bu yüzden güvenilmeyen bir cihaz **Eklenmeyi bekleyen bilgisayarlar** bölümünde görünebilir. Siz onu ekleyene kadar hiçbir şey almaz. Geriye kalan risk, bir sahtekârı eklemenizdir. Karttaki ad ve adres sahte olabilir: bir sahtekâr bilgisayarlarınızdan biriyle aynı adı kullanabilir. Sertifika parmak izi sahte olamaz, ama kart onu göstermez. Eklendikten sonra cihaz, denetlenen her bilgisayar gibi ele alınır: klavye ve fare girdinizi alır, panoyu ve dosyaları hemen paylaşır ve siz bırakma tuş birleşimine basana veya imleci geri itene kadar imlecinizi üzerinde sıkıştırabilir. Yalnızca tanıdığınız bilgisayarları ekleyin.
- **Bu adımı atlayan bağlantılar.** Önceki bir sürümde IP adresiyle eklenen bağlantılar eklenmeyi beklemez. Bilgisayar kendini ilk duyurduğunda bulmanın devraldığı eski bir elle bağlantı da beklemez, ana bilgisayarın yeni bilgisayarları henüz sormayan bir sürümde oluşturduğu bir bağlantı da. Bu bilgisayarın daha önce ana bilgisayarı olarak katıldığı bir bilgisayar ayrı bir durumdur; bkz. [Sorulmayan bilgisayarlar](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Hiçbir ana bilgisayara ait olmayan bir bilgisayarda.** Hiç ana bilgisayara katılmamış bir bilgisayar, başladıktan sonra gördüğü tek ana bilgisayara katılır. Bir saldırganın ana bilgisayarı önce görünürse veya gerçek ana bilgisayarın görünmesi engellenirse o bilgisayar saldırganın ana bilgisayarına katılır. İki veya daha fazla ana bilgisayar görmesi onu bunun yerine sormaya iter, ama bu yalnızca soruyu fark ettiğinizde korur. Bu açığı kapatmak için o bilgisayarda **Bir ana bilgisayara katılmadan önce sor** seçeneğini (**Ayarlar**, Gelen bağlantılar) açın.
- **Güvenilmeyen bir ağda**, örneğin misafir Wi-Fi veya herkese açık bir ağda. Yukarıdaki denetimler zararı azaltır; bu ağları güvenli yapmaz. Bir cihaz bulmaya yine de müdahale edebilir; örneğin bir bilgisayarı çevrimdışı gösterebilir veya **Eklenmeyi bekleyen bilgisayarlar** bölümünü kartlarla doldurabilir. Bu bir hizmet engelleme saldırısıdır, denetimi ele geçirme değil. RoamKey’i yalnızca güvendiğiniz bir ağda kullanın. Mümkün olmadığında **Bir ana bilgisayara katılmadan önce sor** seçeneğini açın, tanımadığınız bilgisayarların kartlarını kapatın (**Ekleme**) ve yanlışlıkla eklenmiş bir bilgisayarı **Ayarlar**’da (Giden bağlantılar) silin.

Silme kalıcı değildir. Bilgisayarın artık ekli olmadığı anlamına gelir. Ana bilgisayar, bir bilgisayarı sildiğinizi **Bul** düğmesine bastığınızda veya bu bilgisayarı yeniden ana bilgisayar yaptığınızda unutur; yeniden başlatma onu geri getirmez. O cihaz o sırada hâlâ size ait olduğunu duyuruyorsa **Eklenmeyi bekleyen bilgisayarlar** altında yeniden görünür ve yeniden eklenmesi gerekir.
