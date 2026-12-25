---
title: "Bilgisayarlar birbirini bulmuyor veya bağlanmıyor: nelere bakılmalı"
description: "RoamKey bir bilgisayarı bulmadığında veya ona bağlanmadığında sırayla nelere bakılacağı: İzin ver istemi, ağ, güvenlik duvarı, IP adresiyle ekleme."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t002
product: 0.19.0
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Şunlara sırayla bakın: RoamKey her bilgisayarda açık ve bunlardan tam olarak biri ana bilgisayar; ana bilgisayarda **İzin ver** düğmesine tıkladınız; tüm bilgisayarlar aynı yerel ağda; güvenlik duvarı RoamKey’e 4252 numaralı bağlantı noktasında izin veriyor. Ağ cihazların birbirini görmesini engelliyorsa bilgisayarı IP adresiyle ekleyin.

![Sırayla kontrol edilecek dört şey: RoamKey açık, bilgisayara izin verilmiş, ikisi de aynı ağda ve güvenlik duvarı RoamKey’in geçmesine izin veriyor](/media/check-connection.webp)

## Pencerenin ne dediğini okuyun

RoamKey penceresindeki metin genellikle hangi adımın eksik olduğunu söyler.

| Ne görürsünüz | Ne anlama gelir |
| --- | --- |
| “Ana bilgisayar bekleniyor…” | Henüz hiçbir ana bilgisayar bu bilgisayara bağlanmadı. Çoğunlukla hiçbir bilgisayar ana bilgisayar değildir ya da bu bilgisayar onu göremiyordur. 1. ve 3. adım. |
| Ana bilgisayarda “Başka bilgisayar bulunamadı” | Bulma hiçbir şey bulamadı. 1. ve 3. adım. |
| Ana bilgisayarda “İzninizi bekliyor” | Bilgisayar bulundu. 2. adım. |
| “Ana bilgisayarın bağlanması bekleniyor” | Çoğunlukla ana bilgisayarda bir istem bekliyordur. 2. adım. |
| “Çevrimdışı” yazan gri bir kutucuk | Bilgisayar tanınıyor ama şu an ulaşılamıyor. 3. ve 4. adım. |
| “Ana bilgisayar çevrimdışı” | Ana bilgisayar çıktı, uykuya geçti veya ağdan ayrıldı. Son bölüme bakın. |

## 1. adım: RoamKey açık ve bir bilgisayar ana bilgisayar

1. RoamKey’i her bilgisayarda açın. Pencerenin kapatılması RoamKey’den çıkmaz: macOS’ta menü çubuğunda, Windows’ta bildirim alanında kalır.
2. Klavye ve farenin bağlı olduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın.
3. Başka hiçbir bilgisayarın ana bilgisayar olmadığından emin olun; çünkü bir ana bilgisayar başka bir ana bilgisayara asla katılmaz. Yanlışlıkla ana bilgisayar olmuş bir bilgisayarda **Ana bilgisayar olmayı bırak** düğmesine tıklayın.
4. Ana bilgisayarda **Bul** düğmesine tıklayın. Arama en geç 15 saniye sonra biter ve ardından ne bulduğunu söyler.
5. Tüm bilgisayarlarda aynı RoamKey sürümünü kullanın.

![Henüz hiçbir şey bağlanmadan önce RoamKey penceresi: bilgisayarın adı ve adresi ile “Bunu ana bilgisayar yap” düğmesi](/media/window-home.en.webp)

## 2. adım: Ana bilgisayarda İzin ver düğmesine tıklayın

Ana bilgisayar yeni bir bilgisayara kendiliğinden bağlanmaz. Bilgisayar, bir **İzin ver** ve bir **Yoksay** düğmesiyle **Yeni bilgisayarlar bulundu** altında listelenir. **İzin ver** düğmesine tıklayana kadar bağlı değildir.

![Ana bilgisayar penceresi: bağlı bir bilgisayar ve aşağıdaki listede iki yeni bilgisayar, her birinde “Yoksay” ve “İzin ver” düğmesi](/media/window-allow.en.webp)

- İstem bildirim vermez. Ana bilgisayar penceresi kapalıysa açın ve bakın.
- **Yoksay** düğmesine tıkladıysanız veya bir kutucukta **Sil** seçeneğini seçtiyseniz bilgisayar kendiliğinden geri gelmez. **Bul** düğmesine tıklayın; istem geri gelir ve izin verebilirsiniz.

Karşı taraf da sorabilir. Zaten başka bir ana bilgisayara ait olan veya **Bir ana bilgisayara katılmadan önce sor** seçeneği açık olan bir bilgisayar, **Katıl** ve **Katılma** düğmeleriyle bir soru gösterir. Onu o bilgisayarda yanıtlayın. **Bağlantıyı kes** düğmesine bastığınız bir bilgisayar, ana ekranında “yeniden bağlan” ve ana bilgisayarın adına tıklayana kadar bekler. Kurallar [Bir bilgisayarı kim denetleyebilir](/docs/who-may-control/) sayfasındadır.

## 3. adım: Tüm bilgisayarlar aynı ağda

Otomatik bulma tek bir yerel ağ içinde çalışır.

- Tüm bilgisayarların aynı ağda olduğundan emin olun.
- Bazı ağlar, örneğin bazı misafir Wi-Fi ağları, cihazların birbirini görmesini engeller. Bulma orada çalışamaz. 5. adıma geçin.
- Bulma, çoklu yayının bir biçimi olan mDNS’i kullanır. **Ayarlar**’da Ağ keşfi altında **mDNS keşfi** her bilgisayarda açık olmalıdır. Ağdaki bir şey çoklu yayını engelliyorsa 5. adıma geçin.

![Arama başka bilgisayar bulamadığında ana bilgisayar penceresi: kontrol edilecek noktalar ve IP adresiyle bilgisayar eklemek için bir bağlantı](/media/window-not-found.en.webp)

## 4. adım: Güvenlik duvarı RoamKey’e izin veriyor

RoamKey, Ayarlar’da başka bir bağlantı noktası seçmediyseniz klavye ve fare için UDP 4252 numaralı bağlantı noktasını kullanır. Dosya kopyalama aynı bağlantı noktası numarasını TCP üzerinden kullanır.

- **Windows.** RoamKey başladığında ve Windows Güvenlik Duvarı’nda bunun için henüz bir kural yoksa RoamKey bir kez yönetici onayı ister ve kuralı ekler. Reddettiyseniz bir daha sormaz. Yönetici olarak bir komut istemi açın ve `roamkey firewall` komutunu çalıştırın.
- **Linux.** `roamkey firewall` komutunu çalıştırın. Algıladığı güvenlik duvarı için bir kural ekler.
- **Başka herhangi bir güvenlik duvarı.** UDP 4252 numaralı bağlantı noktasının veya seçtiğiniz bağlantı noktasının, dosya kopyalama için de aynı bağlantı noktası numarasının TCP için açık olduğundan emin olun.

## 5. adım: Bilgisayarı IP adresiyle ekleyin

Bulma bir bilgisayarı bulamadığında onu kendiniz adlandırabilirsiniz. Her bilgisayar, ilk RoamKey penceresinde adını ve yerel ağdaki adresini gösterir.

1. Ana bilgisayarda **Ayarlar**’ı açın. Giden bağlantılar altında **Ekle** düğmesine tıklayın. Diğer bilgisayarın bilgisayar adını veya IP adresini girin, örneğin `192.168.1.20` ya da `office-pc.local`; istenirse bağlantı noktasını ve tarafı da girin.
2. Diğer bilgisayarda **Ayarlar**’ı açın. Gelen bağlantılar altında **Yetkilendir** düğmesine tıklayın. Ana bilgisayarın, Ayarlar’da Genel altında gösterdiği sertifika parmak izini girin.

Bu şekilde eklenen bir bilgisayar ana bilgisayar penceresinde diğerleri gibi görünür. İki şey farklıdır: ana bilgisayar sizden ona **İzin ver** demenizi istemez ve o adreste hangi bilgisayarın yanıt verdiğini denetlemez. Bunu yalnızca güvendiğiniz bir ağda kullanın. Daha fazla ayrıntı [Bilgisayar ekleme](/docs/adding-a-computer/) sayfasındadır.

## Uykudan, yeniden başlatmadan veya ağ değişikliğinden sonra

- İzin verdiğiniz bir bilgisayar, yeniden başladıktan veya uyandıktan sonra kendiliğinden yeniden bağlanır. **Oturum açılışında başlat** seçeneğini kapatmadıysanız RoamKey oturum açtığınızda arka planda başlar.
- Ana bilgisayar uykuya geçtiğinde veya çıktığında diğer bilgisayarlar “Ana bilgisayar çevrimdışı” gösterir ve ana bilgisayar döndüğünde kendiliğinden toparlanır.
- Güncel sürümde bir istisna var: bir bilgisayar başka bir ağa geçtikten veya bir ağdan döndükten sonra kendiliğinden yeniden bağlanmayabilir. O bilgisayarda RoamKey’den çıkıp yeniden açın.

## Hâlâ çalışmıyorsa

RoamKey her bilgisayarda bir günlük yazar; nerede olduğunu [Komut satırı](/docs/command-line/) sayfası söyler. [GitHub’da bir konu açın](https://github.com/xanto-ai/roamkey/issues) ve hangi sistemleri kullandığınızı ve her pencerenin ne gösterdiğini yazın.
