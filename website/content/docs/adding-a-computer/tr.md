---
title: İzin ver, Bul veya IP adresiyle bilgisayar ekleme
description: Yeni bir bilgisayar ana bilgisayara nasıl katılır. İzin ver ve Yoksay ne yapar, Bul düğmesine ne zaman basılır ve bilgisayar bulunamazsa IP adresiyle nasıl eklenir.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bilgisayar eklemeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Yeni bir bilgisayar ana bilgisayarda **Yeni bilgisayarlar bulundu** altında görünür. Bağlamak için **İzin ver**, dışarıda bırakmak için **Yoksay** düğmesine tıklayın. Bir bilgisayar eksikse yeniden aramak için **Bul** düğmesine basın. Bulma onu bulamazsa **Ayarlar**’dan IP adresiyle ekleyin.

![“Bunu ana bilgisayar yap” düğmesine tıklama, ardından bulunan iki bilgisayarda “İzin ver” düğmesine tıklama; bilgisayarlar bağlı kutucuklar olarak görünür](/media/setup.en.webp)

## Yeni bir bilgisayara izin verme veya onu yoksayma

Bu ana bilgisayarda hiç izin verilmemiş ve “Ben size aitim” diye duyuru yapan bir bilgisayar bağlanmaz. Ana bilgisayar penceresinin **Yeni bilgisayarlar bulundu** bölümünde listelenir. Bölüm şunu açıklar: “İzin verildiğinde o bilgisayar klavye ve fare girdinizi alır, panoyu ve dosyaları bu bilgisayarla paylaşır. Yalnızca tanıdığınız bilgisayarlara izin verin.” Her satırda bilgisayarın adı, adresi ve iki düğme görünür.

- **İzin ver**, bilgisayara hemen bağlanır, onu yerleşim tuvaline koyar ve hatırlar. Kayıt, ana bilgisayarın yapılandırmasındaki bağlantının kendisidir. O bilgisayar yeniden başladığında veya adresi değiştiğinde, ya da siz ana bilgisayar olmayı bırakıp yeniden olduğunuzda, sormadan yeniden bağlanır. Pano ve dosyalar, bağlandığı andan itibaren olağan anahtarlara göre paylaşılır (bkz. [Paylaşım varsayılanları](/docs/configuration/#sharing-defaults)); imleci önce onun üzerine taşımanız gerekmez. **İzin ver** düğmesine basmadan önce kopyaladığınız hiçbir şey sonradan gönderilmez; yeniden kopyalayın. Kutucuğun nereye yerleştiği [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/) sayfasında anlatılır.
- **Yoksay**, bağlanmaz ve istemi kaldırır. Yoksaydığınız bir bilgisayar, çevrimdışı olup geri gelse veya adresi değişse bile, siz **Bul** düğmesine basana ya da bu bilgisayarı yeniden ana bilgisayar yapana kadar sessiz kalır. Seçim yapılandırmaya kaydedilir; bu yüzden RoamKey yeniden başladıktan sonra da geçerlidir.

Birkaç bilgisayar aynı anda bekleyebilir ve her birine ayrı ayrı izin verilir veya her biri ayrı ayrı yoksayılır. **İzin ver** ve **Yoksay** için komut satırında bir karşılık yoktur.

![Ana bilgisayar penceresi: bağlı bir bilgisayar ve aşağıdaki listede iki yeni bilgisayar, her birinde “Yoksay” ve “İzin ver” düğmesi](/media/window-allow.en.webp)

## İzin ver düğmesine tıklamadan önce

Siz **İzin ver** düğmesine basana kadar ana bilgisayar o bilgisayara bağlanmaz ve ona yerleşim tuvalinde yer vermez. Ona klavye veya fare girdisi, pano metni ya da dosya bildirimi göndermez ve o bilgisayarın yapmaya çalıştığı her pano değişikliğini yok sayar.

İstem, siz işlem yapana kadar kalır; zaman aşımı yoktur. Bilgisayar ağdan ayrıldığında (duyuruları durduktan yaklaşık on saniye sonra) kaybolur ve bilgisayar hâlâ bekliyorsa geri gelir. Görünmeyen bir ana bilgisayar penceresi öne çıkmaz ve bildirim göndermez; istem, pencereyi açtığınızda oradadır. Ana bilgisayar olmayı bırakmak tüm istemleri temizler. Yoksaydığınız bilgisayarlar bir sonraki **Bul** düğmesine kadar yoksayılmış kalır.

Bu ana bilgisayara zaten katılmış olan ve izin verilmekte olan bilgisayarda pencerede “Ana bilgisayarın bağlanması bekleniyor” yazar. Altında, ana bilgisayarın adının tırnak işaretleri arasında yer aldığı bir satır vardır: ““…” bir istem gösterirse orada “İzin ver” düğmesine tıklayın”. Aynı metin, ana bilgisayar henüz aramadığında da görünür; bu yüzden her zaman bir istemin beklediği anlamına gelmez.

![Bir ana bilgisayara katılmış ve orada “İzin ver” düğmesine tıklanmasını bekleyen bir bilgisayarın penceresi](/media/window-member-waiting.en.webp)

## Sorulmayan bilgisayarlar

Bu ana bilgisayarın **İzin ver** düğmesi gelmeden önceki bir sürümde bağlandığı bilgisayarlar ve IP adresiyle eklediğiniz bilgisayarlar için sorulmaz. Bkz. [RoamKey bağlantıyı nasıl şifreler](/docs/encryption/#known-risks).

**İzin ver**, ana bilgisayarın hiç güvenmediği bilgisayarlara karşı koruma sağlar. Bu bilgisayarın daha önce verdiği güveni geri almaz. Bu bilgisayarın bir zamanlar ana bilgisayarı olarak katıldığı bir bilgisayar, siz ondan bağlantıyı kesene veya başka bir ana bilgisayara katılana kadar bu bilgisayarın yetkili bilgisayarlar listesinde (**Ayarlar**, Gelen bağlantılar) kalır. Bu bilgisayarı ana bilgisayar yapmak onu kaldırmaz; bu yüzden o eski ana bilgisayar **İzin ver** gerekmeden yine bağlanabilir. Artık bağlanamamasını istiyorsanız onu o listeden kaldırın.

## Bir İzin ver kararını geri alma

Bilgisayarın kutucuğunda **Sil** seçeneğini seçin veya bilgisayarı **Ayarlar**’da Giden bağlantılar altında silin. Bir sonraki **Bul** düğmesinden veya bu bilgisayar bir sonraki sefer ana bilgisayar olduğunda yeniden sorar.

## Bul ile yeniden arama

**Bul** yeniden arar ve “Yakındaki bilgisayarlar aranıyor…” gösterir. Arama 15 saniye sonra veya yeni bilgisayarlar bulunmuşsa ve 4 saniyedir yeni bir şey çıkmamışsa daha erken biter. Ardından şu sonuçlardan birini bildirir:

- “N bilgisayar bulundu” veya “Yakında yeni bilgisayar yok”. İkincisi, bilgisayarlar hâlâ **İzin ver** düğmenizi beklerken gösterilmez; böylece istemlerinin yanında durmaz.
- Yeni bilgisayarlar **İzin ver** düğmenizi beklediğinde “N yeni bilgisayar bulundu, izninizi bekliyor”, yalnızca bazıları beklediğinde ise “N yeni bilgisayar bulundu, M tanesi izninizi bekliyor”. Hepsine izin verdiğinizde veya hepsini yoksaydığınızda satır “N bilgisayar bulundu” olarak değişir.

Pencerede zaten bulunan bilgisayarlar konumlarını ve bağlantılarını korur. Yerleşim tuvalinden kaldırdığınız veya **Ayarlar**’da sildiğiniz bir bilgisayar kendiliğinden yeniden oluşturulmaz. **Bul** düğmesine bir sonraki basışınızda veya bilgisayarı ana bilgisayar yaptığınızda geri gelir ve yeniden izin verilmesi gerekir. **Bul** düğmesine basmak, yoksaydığınız bilgisayarların istemlerini de geri getirir.

Bir düğmeye basıp beş saniye içinde hiçbir şey olmazsa düğmeler yeniden tıklanabilir olur; böylece seçimi tekrarlayabilirsiniz.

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
