---
title: Kopyaladığım metin neden diğer bilgisayara ulaşmadı?
description: "Kopyalanan metin diğer bilgisayara ulaşmadığında: önce kısa bir deneme, sonra anahtarlardan ve hariç tutulan uygulamalardan uzun metne ve TCP bağlantı noktasına kadar tek tek nedenler."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t010
product: 0.19.5
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Çoğunlukla şu nedenlerden biriyle: kopyaladığınızda bilgisayarlar bağlı değildi, birinde bir pano anahtarı kapalı, uygulama hariç tutulan uygulamalar listesinde ya da metin uzun ve biraz daha fazlasını istiyor. Önce kısa bir satırı yeniden kopyalayın. Ulaşıp ulaşmaması, nereye bakacağınızı söyler.

## Kısa bir satırla başlayın

Düz bir metin düzenleyici açın, birkaç sözcük kopyalayın, imleci diğer bilgisayara taşıyın ve orada yapıştırın.

![Mac’te kopyalanan bir metin satırı, bir Windows bilgisayardaki iletiye yapıştırılıyor](/media/clipboard.en.webp)

| Ne olur | Nereye bakmalı |
| --- | --- |
| Kısa satır ulaşıyor, metniniz de yeniden kopyaladığınızda ulaşıyor | İlk kopya çok erken yapılmıştı. Bkz. “Kopya çok erken yapıldı” |
| Kısa satır ulaşıyor, uzun bir metin ulaşmıyor | Bkz. “Metin uzun” |
| Kısa satır ulaşıyor, belirli bir uygulamadan yapılan kopya ulaşmıyor | Bkz. “Uygulama hariç tutuluyor” ve “Düz metin değildi” |
| Yalnızca bir yönde ulaşıyor | Bkz. “Bir anahtar kapalı” |
| Hiçbir yönde bir şey ulaşmıyor | Önce “Bilgisayarlar bağlı değil”, sonra “Bir anahtar kapalı” bölümüne bakın |

## Bilgisayarlar bağlı değil

Metin yalnızca bağlı bilgisayarlar arasında gider. Ana bilgisayar penceresine bakın: diğer bilgisayarın kutucuğunda “Bağlı” yazmalıdır. “Bağlanıyor…”, “Bağlantı kesildi” veya “Çevrimdışı” yazıyorsa önce bunu çözün; adımlar [Bilgisayarlar birbirini bulmuyor veya bağlanmıyor](/guides/computers-cannot-connect/) sayfasındadır.

![Ana bilgisayar penceresi, ana bilgisayarın çevresinde dört bilgisayarla: biri bağlı, biri bağlanıyor, birinin bağlantısı kesilmiş, biri de çevrimdışı](/media/window-offline.en.webp)

Hâlâ **Eklenmeyi bekleyen bilgisayarlar** altında kart olarak bekleyen bir bilgisayar da metin almaz ve ana bilgisayar orada kopyalananları yok sayar. Kartı yerleşime sürükleyin.

Denetlenen iki bilgisayar arasında kopyaladığınızda metin ana bilgisayardan geçer. İkisinin de ana bilgisayara bağlı olması gerekir.

## Kopya çok erken yapıldı

RoamKey kaçırdığını sonradan göndermez. Şu durumlarda metin yeniden kopyalanmalıdır:

- Metni, diğer bilgisayarı eklemeden önce kopyaladınız.
- Metni, diğer bilgisayar uykudayken, çevrimdışıyken veya bağlantısı kesikken kopyaladınız. Böyle bir kopya hiçbir yönde sonrası için saklanmaz.
- Neredeyse aynı anda iki şey kopyaladınız. RoamKey panoya belirli aralıklarla bakar ve çok hızlı yapılan iki kopya tek sayılabilir.

**Arada başka bir şey kopyalayın.** RoamKey aynı kısa metni art arda iki kez göndermez; ilk kopya hiç ulaşmamış olsa bile. Önce başka herhangi bir sözcük kopyalayın, bir saniye bekleyin, sonra metninizi yeniden kopyalayın. Bu sayfada “yeniden kopyalayın” denen her yerde bu geçerlidir.

Özel bir durum vardır. Ana bilgisayar bir bilgisayara, yeni bilgisayarları henüz sormayan eski bir sürümde kendiliğinden bağlandıysa o bilgisayar, siz imleci bir kez üzerine taşıyana kadar metin almaz.

## Bir anahtar kapalı

Her yönün kendi anahtarı vardır ve iki bilgisayarın da buna izin vermesi gerekir. Hangi tarafta olursa olsun kapalı tek bir anahtar o yönü durdurur, diğerini çalışır bırakır.

![Panonun her yönü için bir anahtarı olan iki bilgisayar: biri kapatıldığında kopya bir engelde durur, diğer yön açık kalır](/media/clipboard-direction.webp)

Bir bilgisayar ana bilgisayarsa ve diğerini denetliyorsa anahtarlar şunlardır:

| Yön | Ana bilgisayarda | Denetlenen bilgisayarda |
| --- | --- | --- |
| Ana bilgisayardan denetlenen bilgisayara | **Panoyu o bilgisayarla paylaş** | **O bilgisayardan gelen panoyu kabul et** |
| Denetlenen bilgisayardan ana bilgisayara | **O bilgisayardan gelen panoyu kabul et** | **Panoyu o bilgisayara geri gönder** |

1. Ana bilgisayarda, bilgisayarın kutucuğundaki menüyü açın ve **Ayrıntılar…** seçeneğini seçin. Ayarlar, o bilgisayarın satırı genişletilmiş olarak açılır.
2. Denetlenen bilgisayarda **Ayarlar**’ı açın ve Gelen bağlantılar altında ana bilgisayarın satırını genişletin.
3. Eksik olanı açın. Hemen geçerli olur. Ardından başka bir sözcük, ondan sonra da metninizi yeniden kopyalayın.

Yeni bağlantılar bunların hepsi açık olarak başlar. Yine de üç şey onları kapalı bırakmış olabilir: biri onları kapatmıştır, bağlantı 0.18.0 öncesi bir sürümden gelmektedir veya `config.toml` içindeki girdi elle yazılmıştır. Böyle bir girdide eksik bir pano anahtarı kapalı sayılır. Bu anahtarlar [Paylaşım varsayılanları](/docs/configuration/#sharing-defaults) bölümünde listelenir.

**Dosya gönder** ve **Dosya al** anahtarlarının metin üzerinde etkisi yoktur.

## Uygulama hariç tutuluyor

RoamKey, seçilen uygulamalardaki kopyaları yapıldıkları bilgisayarda tutabilir. Kopyaladığınız anda hangi uygulamanın önde olduğuna bakar.

1. Kopyaladığınız bilgisayarda **Ayarlar**’ı açın.
2. Pano gizliliği altında **Yönet** seçeneğini seçin.
3. Uygulama listedeyse ve olmaması gerekiyorsa onu kaldırın. Ardından başka bir sözcük, ondan sonra da metninizi yeniden kopyalayın. Liste yalnızca bu bilgisayara aittir; diğerinin kendi listesi vardır.

Mac’te ikinci bir neden daha vardır. Birçok parola yöneticisi kopyalarını gizli olarak işaretler ve RoamKey bunları, uygulama listede olmasa bile asla göndermez. Bu bilerek böyledir ve düzeltilecek bir şey yoktur. Bu işaret, [Mac uygulamaları arasında bir uzlaşımdır](https://nspasteboard.org/).

## Metin uzun

Birkaç kilobayttan uzun metin farklı bir yol izler: diğer bilgisayar onu, dosyaların da kullandığı şifreli TCP bağlantısı üzerinden alır. Kısa metin bunların hiçbirine gerek duymaz; bu yüzden kısa bir satır ulaşırken uzun bir belge ulaşmayabilir. Üç şeyi kontrol edin.

- **Sürüm.** İki bilgisayarda da RoamKey 0.19.2 veya daha yenisi gerekir. Bundan önce uzun metin, hiçbir ileti gösterilmeden kayboluyordu.
- **TCP bağlantı noktası.** TCP, klavye ve fare için kullanılan UDP bağlantı noktasıyla aynı numarayı kullanır; değiştirmediyseniz bu 4252’dir. Bir güvenlik duvarında yalnızca UDP açıksa imleç ve kısa metin çalışır, uzun metin çalışmaz. Bağlantı noktası, iki yön için de denetlenen bilgisayarda açık olmalıdır. Windows’ta RoamKey’in eklediği kural TCP’yi de kapsar. Linux’ta `sudo roamkey firewall` yalnızca UDP’yi açar; bu yüzden TCP bağlantı noktasına kendiniz izin verin. Bkz. [Güvenlik duvarı ve bağlantı noktaları](/docs/command-line/#firewall-and-ports).
- **Boyut.** Bir kopya en fazla 100 MiB metin içerebilir. Daha uzunu gönderilmez. Metni dosya olarak kaydedin; Mac’ler ve Windows bilgisayarlar arasında onun yerine [dosyayı kopyalayabilirsiniz](/docs/copying-files/).

Bildirimler bunları birbirinden ayırmaya yardımcı olur. Hiçbiri TCP bağlantı noktasını belirtmez ve eski sürüm kopyaladığınız bilgisayardaysa hiçbir şey görünmez.

| Bildirim | Nerede görünür | Ne yapmalı |
| --- | --- | --- |
| “Bu metin diğer bilgisayarlarınıza kopyalanamayacak kadar uzun” | Kopyaladığınız yerde | Metni dosya olarak kaydedin |
| “bilgisayarında RoamKey’in daha yeni bir sürümü gerekiyor” | Kopyaladığınız yerde | Adı geçen bilgisayarda RoamKey’i güncelleyin |
| “bilgisayarında kopyalanan uzun metin ulaşmadı. Yeniden kopyalayın.” | Yapıştırmak istediğiniz yerde | Yeniden kopyalayın; bildirim tekrar gelirse TCP bağlantı noktasını kontrol edin |
| “bilgisayarından uzun metin alınıyor” | Yapıştırmak istediğiniz yerde | Bekleyin. Ardından ya “Uzun metin ulaştı. Artık yapıştırabilirsiniz.” ya da metnin ulaşmadığını söyleyen ileti gelir |

Denetlenen iki bilgisayar arasında, ilki dışındaki tüm iletiler bunun yerine ana bilgisayarda görünebilir. Windows ve Linux’ta bu bildirimler yalnızca RoamKey pencere süreci çalışırken görünür; yalnızca arka plan hizmeti çalışırken görünmez.

Uzun metin yenidir ve şimdiye kadar yalnızca macOS’ta sınandı; gerçek bir Windows veya Linux bilgisayarda henüz sınanmadı. Linux’un kendine özgü bazı sınırları vardır: orada aynı uzun metin de art arda iki kez gönderilmez ve X11 altında bazı programlar çok uzun bir metni yapıştıramayabilir. Bkz. [Uzun metin](/docs/clipboard-sync/#long-text).

## Düz metin değildi

RoamKey düz metni, Mac’ler ve Windows bilgisayarlar arasında ayrıca dosyaları eşitler. Görseller, ekran görüntüleri ve biçimlendirme eşitlenmez. Mac’ler ve Windows bilgisayarlar arasında bir görsel göndermek için onu önce kaydedin, sonra kaydedilen dosyayı Finder’da veya Dosya Gezgini’nde kopyalayın.

## Hâlâ ulaşmıyorsa

Hangi sistemleri kullandığınızı, her birindeki sürümü, çalışmayan yönü ve kısa bir satırın ulaşıp ulaşmadığını not edin. RoamKey her bilgisayarda bir günlük tutar; nerede olduğunu [Komut satırı](/docs/command-line/) sayfası söyler. Bu bilgilerle [GitHub’da bir konu açın](https://github.com/xanto-ai/roamkey/issues). Kopyaladığınız metin özelse onu eklemeyin.
