---
title: "Bilgisayar ekleme: sürükleyin, Bul’u kullanın veya IP adresini girin"
description: Yeni bir bilgisayar ana bilgisayardaki yerleşime nasıl sürüklenir veya dışarıda bırakılır, Bul düğmesine ne zaman basılır ve bilgisayar bulunamazsa IP adresiyle nasıl eklenir.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bilgisayar eklemeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Yeni bir bilgisayar ana bilgisayarda **Eklenmeyi bekleyen bilgisayarlar** altında bir kart olarak görünür. Bağlamak için kartı yerleşime sürükleyin, dışarıda bırakmak için kartı kapatın (**Ekleme**). Bir bilgisayar eksikse yeniden aramak için **Bul** düğmesine basın. Bulma onu bulamazsa **Ayarlar**’dan IP adresiyle ekleyin.

![“Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

## Yeni bir bilgisayarı yerleşime sürükleme

Bu ana bilgisayara hiç eklenmemiş ve “Ben size aitim” diye duyuru yapan bir bilgisayar bağlanmaz. Ana bilgisayar penceresinde, tuvalin altındaki **Eklenmeyi bekleyen bilgisayarlar** bölümünde bir kart olarak gösterilir. Kart bir kutucuğa benzer: üzerinde bilgisayarın, eklenene kadar bulanık duran duvar kâğıdı, adı, sistemi ve adresi ile “Eklenmeyi bekliyor” durumu bulunur. Siz ilk bilgisayarı sürükleyene kadar kısa bir animasyon bunun nasıl yapıldığını gösterir.

![Ana bilgisayar penceresi: tuvalde bağlı bir bilgisayar ve altında, eklenmeyi bekleyen iki yeni bilgisayarın kartları](/media/window-allow.en.webp)

Kartı yerleşime sürükleyin ve bırakın. Kesikli bir çerçeve bilgisayarın nereye yerleşeceğini gösterir; bu, iki bilgisayarın arası da olabilir. Kartı zaten orada olan bir bilgisayarın üzerine bırakırsanız yeni bilgisayar en yakın boş yere gider ve başka hiçbir şeyi oynatmaz. Yerleşimin dışında bırakırsanız veya Esc tuşuna basarsanız hiçbir şey eklenmez ve kart kalır.

![Bir kart tuvalde boş bir yere sürükleniyor; kesikli bir çerçeve bilgisayarın nereye yerleşeceğini gösteriyor](/media/window-drag-card.en.webp)

Ana bilgisayar o bilgisayara hemen bağlanır, onu bıraktığınız yere koyar ve hatırlar. Kayıt, ana bilgisayarın yapılandırmasındaki bağlantının kendisidir. O bilgisayar yeniden başladığında veya adresi değiştiğinde, ya da siz ana bilgisayar olmayı bırakıp yeniden olduğunuzda, sormadan yeniden bağlanır. Pano ve dosyalar, bağlandığı andan itibaren olağan anahtarlara göre paylaşılır (bkz. [Paylaşım varsayılanları](/docs/configuration/#sharing-defaults)); imleci önce onun üzerine taşımanız gerekmez. Eklemeden önce kopyaladığınız hiçbir şey sonradan gönderilmez; yeniden kopyalayın.

Bir bilgisayarı eklemek, onun klavye ve fare girdinizi alması, panoyu ve dosyaları bu bilgisayarla paylaşması demektir. Yalnızca tanıdığınız bilgisayarları ekleyin.

## Menüden ekleme veya dışarıda bırakma

Bir kartın menüsü sağ tıklamayla veya kart klavyeyle seçiliyken Enter tuşuyla açılır.

- **Ekle**, aynı işi sürüklemeden yapar. Bilgisayar, [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/#where-a-new-computer-lands) sayfasında anlatılan otomatik yere gider.
- **Ekleme**, bağlanmaz ve kartı kaldırır. İmleç kartın üzerindeyken kartın köşesinde beliren kapatma düğmesi de aynı işi yapar. Dışarıda bıraktığınız bir bilgisayar, çevrimdışı olup geri gelse veya adresi değişse bile, siz **Bul** düğmesine basana ya da bu bilgisayarı yeniden ana bilgisayar yapana kadar sessiz kalır. Seçim yapılandırmaya kaydedilir; bu yüzden RoamKey yeniden başladıktan sonra da geçerlidir.

![Bir kartın açık menüsü: “Ekle” ve “Ekleme” seçenekleri](/media/window-card-menu.en.webp)

Birkaç bilgisayar aynı anda bekleyebilir ve her biri ayrı ayrı eklenir veya dışarıda bırakılır. Ekleme veya dışarıda bırakma için komut satırında bir karşılık yoktur.

## Eklemeden önce

Siz ekleyene kadar ana bilgisayar o bilgisayara bağlanmaz ve ona tuvalde yer vermez. Ona klavye veya fare girdisi, pano metni ya da dosya bildirimi göndermez ve o bilgisayarın yapmaya çalıştığı her pano değişikliğini yok sayar.

Kart, siz işlem yapana kadar kalır; zaman aşımı yoktur. Bilgisayar ağdan ayrıldığında (duyuruları durduktan yaklaşık on saniye sonra) kaybolur ve bilgisayar hâlâ bekliyorsa geri gelir. Görünmeyen bir ana bilgisayar penceresi öne çıkmaz ve bildirim göndermez; kart, pencereyi açtığınızda oradadır. Ana bilgisayar olmayı bırakmak tüm kartları temizler. Dışarıda bıraktığınız bilgisayarlar bir sonraki **Bul** düğmesine kadar dışarıda kalır.

Bu ana bilgisayara zaten katılmış olan ve eklenmeyi bekleyen bilgisayarda pencerede “Ana bilgisayarın bağlanması bekleniyor” yazar. Altında, ana bilgisayarın adının tırnak işaretleri arasında yer aldığı bir satır vardır: ““…” üzerinde bu bilgisayarı yerleşime sürükleyin”. Aynı metin, ana bilgisayar henüz aramadığında da görünür; bu yüzden her zaman bir kartın beklediği anlamına gelmez.

![Bir ana bilgisayara katılmış ve orada yerleşime sürüklenmeyi bekleyen bir bilgisayarın penceresi](/media/window-member-waiting.en.webp)

Katılmayla ilgili kendi sorusu hâlâ açık olduğu için bu ana bilgisayara katılmayı henüz kabul etmemiş bir bilgisayar, ana bilgisayar penceresinde gösterilmez. Kartı, kabul ettiğinde görünür.

## Sorulmayan bilgisayarlar

Bu ana bilgisayarın, yeni bilgisayarları henüz sormayan bir sürümde bağlandığı bilgisayarlar ve IP adresiyle eklediğiniz bilgisayarlar böyle bir kart olmadan bağlanır. Bkz. [RoamKey bağlantıyı nasıl şifreler](/docs/encryption/#known-risks).

Bir bilgisayarı eklemek zorunda olmak, ana bilgisayarın hiç güvenmediği bilgisayarlara karşı koruma sağlar. Bu bilgisayarın daha önce verdiği güveni geri almaz. Bu bilgisayarın bir zamanlar ana bilgisayarı olarak katıldığı bir bilgisayar, siz ondan bağlantıyı kesene veya başka bir ana bilgisayara katılana kadar bu bilgisayarın yetkili bilgisayarlar listesinde (**Ayarlar**, Gelen bağlantılar) kalır. Bu bilgisayarı ana bilgisayar yapmak onu kaldırmaz; bu yüzden o eski ana bilgisayar yeniden eklenmeden yine bağlanabilir. Artık bağlanamamasını istiyorsanız onu o listeden kaldırın.

## Bir bilgisayarı eklemeyi geri alma

Bilgisayarın kutucuğunda **Sil** seçeneğini seçin veya bilgisayarı **Ayarlar**’da Giden bağlantılar altında silin. Bir sonraki **Bul** düğmesinden veya bu bilgisayar bir sonraki sefer ana bilgisayar olduğunda yeniden sorar.

## Bul ile yeniden arama

**Bul** yeniden arar ve “Yakındaki bilgisayarlar aranıyor…” gösterir. Arama 15 saniye sonra veya yeni bilgisayarlar bulunmuşsa ve 4 saniyedir yeni bir şey çıkmamışsa daha erken biter. Ardından şu sonuçlardan birini bildirir:

- “N bilgisayar bulundu” veya “Yakında yeni bilgisayar yok”. İkincisi, bilgisayarlar hâlâ eklenmeyi beklerken gösterilmez; böylece kartlarının yanında durmaz.
- Yeni bilgisayarların hepsi eklenmeyi beklediğinde “N yeni bilgisayar bulundu; eklemek için yerleşime sürükleyin”, yalnızca bazıları beklediğinde ise “N yeni bilgisayar bulundu, M tanesi eklenmeyi bekliyor”. Hepsini eklediğinizde veya dışarıda bıraktığınızda satır “N bilgisayar bulundu” olarak değişir.

Pencerede zaten bulunan bilgisayarlar konumlarını ve bağlantılarını korur. Yerleşim tuvalinden kaldırdığınız veya **Ayarlar**’da sildiğiniz bir bilgisayar kendiliğinden yeniden oluşturulmaz. **Bul** düğmesine bir sonraki basışınızda veya bilgisayarı ana bilgisayar yaptığınızda geri gelir ve yeniden eklenmesi gerekir. **Bul** düğmesine basmak, dışarıda bıraktığınız bilgisayarların kartlarını da geri getirir.

Kart, bıraktığınız anda grileşir. Bilgisayar eklenmediyse kart beş saniye sonra yeniden kullanılabilir.

## Hiçbir bilgisayar bulunmazsa

RoamKey, denetlemeniz gereken üç şeyle birlikte “Başka bilgisayar bulunamadı” iletisini gösterir:

- Bu bilgisayarla aynı ağda olduklarından emin olun.
- Onlarda RoamKey’in açık olduğundan emin olun.
- IP adresiyle de ekleyebilirsiniz.

![Arama başka bilgisayar bulamadığında ana bilgisayar penceresi: kontrol edilecek noktalar ve IP adresiyle bilgisayar eklemek için bir bağlantı](/media/window-not-found.en.webp)

Ayrıca her bilgisayarda **Ayarlar**’da (Ağ keşfi) **mDNS keşfi** seçeneğinin açık olduğunu ve yerel ağda hiçbir şeyin çoklu yayını engellemediğini denetleyin. Her bilgisayarın güvenlik duvarı da RoamKey’e izin vermelidir; bkz. [Güvenlik duvarı ve bağlantı noktaları](/docs/command-line/#firewall-and-ports).

## IP adresiyle bilgisayar ekleme

Bulma bir bilgisayarı bulamadığında başvurulacak yedek yoldur. Önceki sürümlerdeki elle yapılan yöntemdir.

1. Ana bilgisayarda **Ayarlar**’ı açın ve Giden bağlantılar altında **Ekle** düğmesine basın. Diğer bilgisayarın bilgisayar adını veya IP adresini girin (istenirse bağlantı noktasını ve tarafı da).
2. Diğer bilgisayarda **Ayarlar**’ı açın ve Gelen bağlantılar altında **Yetkilendir** düğmesine basın. Ana bilgisayarın Genel bölümünde gösterdiği sertifika parmak izini girin.

Bu şekilde eklenen bir bağlantının kayıtlı parmak izi yoktur; bu yüzden ana bilgisayar hangi bilgisayarın yanıt verdiğini denetlemez ve önceki sürümlerdeki gibi davranır. Bilgisayar, ana bilgisayar penceresinde diğer bilgisayarlar gibi görünür.
