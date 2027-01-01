---
title: Mac ve Windows bilgisayarlar arasında dosya kopyalama ve sürükleme
description: Dosyaları bir bilgisayarda kopyalayıp diğerinde yapıştırın ya da ekran kenarından sürükleyin. Aktarım nasıl çalışır, dosyalar nereye düşer ve sınırlar.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Dosya kopyalamayla ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

macOS’ta Finder’da ya da Windows’ta Dosya Gezgini’nde dosya veya klasörleri kopyalayın, başka bir bilgisayara geçin ve yapıştırın. Dosyalar yalnızca yapıştırdığınızda gönderilir. Onları ekran kenarından sürükleyerek de taşıyabilirsiniz. Bu, Mac’ler ve Windows bilgisayarlar arasında çalışır. Windows’ta yenidir ve daha fazla sınanması gerekir; Linux ise henüz desteklemiyor.

![Bir Mac’te kopyalanan iki dosya, yapıştırdıktan sonra başka bir Mac’teki bir klasörde görünür](/media/files.en.webp)

## Kopyala ve yapıştır

Bir veya çok sayıda, her boyutta dosya ve klasör başka bir bilgisayara yapıştırılabilir. Kopyalama yalnızca dosya listesini duyurur. Baytlar, alan bilgisayarda **⌘V** (macOS) veya **Ctrl+V** (Windows) tuşlarına bastığınızda taşınır.

macOS’ta bir Finder penceresinde veya masaüstünde ⌘V tuşuna bir kez basın ve başka bir işe geçin. RoamKey, Finder’a o anda hangi klasörün açık olduğunu sorar, arka planda indirir ve ne kadar sürerse sürsün dosyaları oraya koyar. İlk seferinde macOS, RoamKey’in Finder’ı denetleyip denetleyemeyeceğini sorar. İzin vermezseniz Finder’da yapıştırma, aşağıda anlatılan diğer uygulamalardaki gibi çalışır; yalnızca bu ilk seferde ⌘V tuşuna bir kez daha basarsınız. Bunu sonradan Sistem Ayarları → Gizlilik ve Güvenlik → Otomasyon bölümünde değiştirebilirsiniz. Son Kullanılanlar, arama sonuçları veya bir etiket gibi gerçek bir klasör göstermeyen bir Finder penceresi dosyaları doğrudan alamaz: orada yapıştırma da diğer uygulamalardaki gibi çalışır.

macOS’ta diğer tüm uygulamalarda:

1. RoamKey ⌘V tuşunu tutar ve dosyaları `~/Library/Caches/RoamKey/received/` içine indirir.
2. Onları panoya normal dosya URL’leri olarak koyar ve ardından ⌘V tuşunu uygulamaya iletir.
3. İndirme 15 saniyeden uzun sürerse RoamKey kendiliğinden yapıştırmaz, çünkü o sırada başka bir şey yapıyor olabilirsiniz. Dosyalar hazır olduğunda size haber verir; yapıştırmak için ⌘V tuşuna yeniden basın.

Windows aynı şekilde Ctrl+V ile çalışır. Dosyalar `%LOCALAPPDATA%\RoamKey\Cache\received\` içine indirilir, panoya bir dosya listesi olarak konur ve ardından Ctrl+V programa iletilir.

Windows’ta 50 MB’tan büyük bir indirme başladığında bir bildirim gösterilir, bir hata olduğunda da öyle. macOS’ta ikisini de küçük bir pencere gösterir; bu pencere sonraki bölümde anlatılır. Hatalar ayrıca günlüğe yazılır.

## Mac’teki aktarım penceresi

Bir saniyeden uzun süren bir aktarım, alan Mac’in ekranının sağ üst köşesindeki küçük bir pencerede görünür: ne geldiği, hangi bilgisayardan geldiği, ne kadarının ulaştığı ve bir iptal düğmesi. Aynı anda birkaç aktarım sürebilir, her birinin kendi satırı olur; sürenler başta olmak üzere en fazla beş satır gösterilir. Pencere dosyaların nereye gittiğini söyler ve birkaç saniye sonra kaybolur; bir hata ise siz kapatana kadar kalır. Pencere RoamKey’in kendisine aittir; bu yüzden Mac’in bildirim ayarlarına bağlı değildir.

![Bir Mac’in köşesindeki küçük pencere: ilerleme çubuğuyla süren bir aktarım ve tamamlanmış bir aktarım](/media/window-transfer.en.webp)

Klasörde hiçbir zaman yarım bir dosya olmaz. Dosyalar önce RoamKey’in kendi önbelleğinde toplanır ve ancak ondan sonra klasöre taşınır; bu yüzden iptal edilen veya kesilen bir aktarım orada hiçbir şey bırakmaz. Klasör bu arada silinir veya yeniden adlandırılırsa ya da diski dolu veya çıkarılmışsa dosyalar bir gün boyunca `~/Library/Caches/RoamKey/drops/` içinde tutulur ve pencere bunu söyler. Başka bir diskteki bir klasör için başlangıç diskinde de yeterli boş yer gerekir ve dosyalar sonunda bir kez daha kopyalanır.

## Dosyalar için anahtarlar

Dosyaları kopyalama ve ekran kenarından sürükleme, her bilgisayar çifti için iki anahtarla yönetilir: **Dosya gönder** (`file_send`) ve **Dosya al** (`file_receive`). Pano metni anahtarlarından bağımsızdırlar; bkz. [Her yön için bir anahtar](/docs/clipboard-sync/#one-switch-for-each-direction).

![Ayarlar penceresinde bir bağlantının dört paylaşım anahtarı: ikisi pano, ikisi dosyalar için, hepsi açık](/media/window-sharing.en.webp)

Dosyalar metinle aynı yolu izler. Buna, denetlenen iki bilgisayar arasında aktarım yapan bir ana bilgisayar da dahildir.

## Aktarım nasıl çalışır

- **Kısayol.** Yalnızca sade ⌘V (macOS) veya Ctrl+V (Windows) tutulur. ⌘⇧V, Ctrl+Shift+V ve bir menüdeki Düzen → Yapıştır her zamanki gibi davranır.
- **Taşıma.** Dosyalar, UDP girdi trafiğiyle aynı bağlantı noktası numarasında (varsayılan olarak `4252`) TCP üzerinden TLS ile gider. Girdi bağlantısını arayan bilgisayar TCP bağlantısını da açar; bu yüzden ek bir eşleştirme gerekmez. Bağlantının kimliği aynı sertifikalarla doğrulanır; sunucu sertifikası, canlı girdi oturumunda görülenle eşleşmelidir.
- **Aktarma.** Aradaki bir bilgisayar dosyaları doğrudan akıtır ve diskine yazmaz.
- **Boyut.** Dosyalar parçalar halinde akıtılır; bu yüzden boyutları bellek kullanımını etkilemez. Aktarımlar kendi iş parçacıklarında çalışır; bu yüzden büyük bir kopyalama sırasında girdi duyarlı kalır.
- **Alınan dosyalar.** Son iki indirme yeniden başlatmaya kadar önbellekte kalır; bu yüzden aynı dosyaları yeniden yapıştırmak ikinci bir indirme olmadan çalışır. macOS’ta Finder’da yapıştırma önbellekte hiçbir şey bırakmaz ve bir sonraki sefer dosyalar yeniden indirilir.
- **Kullanılabilirlik.** Yapıştırdığınızda kaynak bilgisayar hâlâ bağlı olmalı ve kopyalanan dosyaları hâlâ tutmalıdır.

## Hangi bilgisayarlar katılabilir

macOS ve Windows’ta dosya aktarımı vardır, her birleşimde. Karşıdaki bilgisayar bunu bağlandığında duyurur. Linux, dosya tekliflerine veya sürüklemelere katılmaz; bu özellikten önceki bir sürümü çalıştıran Windows bilgisayar da katılmaz. Klavye, fare ve metin panosu onlarla her zamanki gibi çalışır.

Böyle bir bilgisayar için ayarlar penceresi **Dosya gönder** ve **Dosya al** seçeneklerini grileştirir ve “O bilgisayar henüz dosya aktarımını desteklemiyor” yazar; desteklemeyen bu bilgisayar ise “Bu bilgisayar henüz dosya aktarımını desteklemiyor” yazar. Anahtarların değerleri değişmez.

Dosyaları kabul edemeyen bir bilgisayara doğru sürüklerseniz bir bildirim alırsınız (bir macOS bildirimi veya Windows’ta bir tepsi balonu). Bir bilgisayar, dosya kabul edemeyen bir bilgisayara dosya kopyalandığını duyurursa ayarlar penceresinde bir not görünür.

## Dosyaları ekran kenarından sürükleme

Windows’ta dosya kopyalama ve sürükleme yenidir. Aktarımın kendisi bir Mac ile bir Windows bilgisayar arasında sınandı; ancak kopyalama, sürükleme ve yapıştırma gerçek bir Windows masaüstünde henüz baştan sona sınanmadı. Pürüzler bekleyin ve lütfen [bulduklarınızı bildirin](https://github.com/xanto-ai/roamkey/issues).

Windows’ta Dosya Gezgini’nde veya masaüstünde dosya ya da klasörleri seçin, sol düğmeyi basılı tutun ve ayarlanan ekran kenarından geçin. Diğer bilgisayarda, adı ve sayıyı gösteren küçük bir simge imleci izler. Bir Dosya Gezgini penceresinin veya masaüstünün üzerinde bırakırsanız dosyalar oraya kopyalanır. İptal etmek için bırakmadan önce Esc tuşuna basın. Kaynak dosyalar olduğu yerde kalır ve pano değişmez.

Mac’te sürükleme aynı şekilde çalışır. Bir Finder penceresinin, bir klasör simgesinin veya masaüstünün üzerinde bırakın ve işinize devam edin. Tıklamanız, yazmanız, kaydırmanız, uygulama değiştirmeniz veya pencereyi kapatmanız fark etmez: dosyalar tamamlandıklarında orada görünür. Zaten var olan bir ada numara eklenir. Son Kullanılanlar, arama sonuçları veya bir etiket gibi gerçek bir klasör göstermeyen bir Finder penceresine bırakılamaz: bu durumda dosyalar bir gün boyunca alma klasöründe (`~/Library/Caches/RoamKey/drops/`) kalır.

![Dosyalar bir klasöre bırakılıyor, iş başka bir yerde sürüyor ve dosyalar tamamlandıklarında klasörde görünüyor](/media/files-background.webp)

Sürükleme her iki yönde de çalışır: Windows ile macOS arasında ve iki Windows bilgisayar arasında.

![İki Mac arasında: bir dosya bir klasörden ekranın kenarının ötesine sürüklenip diğer bilgisayardaki bir klasöre bırakılır; asıl dosya olduğu yerde kalır](/media/drag-file.webp)

## Bir program penceresine bırakma

Bir tarayıcının yükleme alanı veya bir sohbet penceresi gibi bir program penceresine bırakmak hem macOS’ta hem Windows’ta **deneyseldir**. Programın dosyaların tamamına ihtiyacı vardır; bu yüzden RoamKey onları, hepsi geldikten sonra teslim eder. Bundan önceki yeni bir tıklama, tuşa basma veya kaydırma teslimi iptal eder. Windows’ta önde farklı bir pencere olması ya da imlecin birkaç pikselden fazla uzaklaşması da teslimi iptal eder; bu yüzden pencereyi ve imleci bıraktığınız yerde tutun. macOS’ta imleç bıraktıktan sonra uzaklaştırılabilir, ama bıraktığınız yer görünür kalmalıdır: dosyalar geldiğinde orayı başka bir pencere örtüyorsa teslim yine iptal edilir.

Teslim iptal edilirse dosyalar bir gün saklanır. macOS’ta `~/Library/Caches/RoamKey/drops/` içindedirler ve aktarım penceresi onları Finder’da göstermeyi önerir. Windows’ta `%LOCALAPPDATA%\RoamKey\Cache\drops\` içindedirler ve Dosya Gezgini’nde gösterilirler. Windows’ta aynısı, görev çubuğunun veya dosya kabul edemeyen başka bir yerin üzerinde bıraktığınızda da olur. Yönetici olarak çalışan programlara da bırakılamaz.

## Windows’ta dosya adları ve bağlantılar

- **Dosya adları.** Windows’un izin vermediği adlar varışta değiştirilir: yasak karakterler `_` olur, `CON` gibi ayrılmış adlara bir `_` eklenir, sondaki boşluklar ve noktalar kaldırılır, çok uzun adlar kısaltılır. Zaten var olan bir ada numara eklenir (`report (1).txt`). Bir bildirim nelerin yeniden adlandırıldığını listeler. Son yol 259 karakterden uzun olacaksa aktarım başarısız olur ve bunu söyler.
- **Sembolik bağlantılar** ve kavşaklar (junction) aktarılmaz. Bağlantı içeren sürüklenmiş bir klasör hiç aktarılmaz ve bir bildirim nedenini söyler. Yapıştırırken bağlantılar dışarıda bırakılır, gerisi bir bildirimle gelir.

## Windows’ta sınırlar

- **Bildirimler için pencere veya tepsi simgesi gerekir.** Windows bildirimleri, RoamKey uygulamasının gösterdiği tepsi balonlarıdır. Yalnızca arka plan hizmeti çalışırken (`roamkey daemon`) gösterilmezler; günlük yalnızca bir bildirimin gösterilmediğini yazar, metnini yazmaz.
- **Denetimli klasör erişimi.** Windows Güvenliği’ndeki *Denetimli klasör erişimi* açıksa (varsayılan olarak kapalıdır), Windows RoamKey’in Masaüstü’ne veya Belgeler’e yazmasını engelleyebilir ve kendi istemini gösterebilir. Bu sınanmadı.
- **Dosya Gezgini sekmeleri ve özel yerler.** Sekmeli bir Dosya Gezgini penceresine (Windows 11) bırakmak, yalnızca RoamKey imlecin altındaki sekmeyi ayırt edebildiğinde çalışır. Edemezse veya pencere Giriş, Bu bilgisayar, bir kitaplık, Geri Dönüşüm Kutusu, arama sonuçları ya da bir zip’in içini gösteriyorsa dosyalar alma klasörüne (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) gider ve Dosya Gezgini’nde gösterilir. Bir alt klasör simgesinin üzerinde bırakırsanız dosyalar alt klasöre değil, pencerenin gösterdiği klasöre gider. Masaüstüne bırakılan simgeleri Windows yerleştirir, imlecin olduğu yere değil.
- **Büyük bırakmalarda** “alınıyor” bildirimi 50 MB geldiğinde, toplam boyut olmadan gösterilir.

## Her sistemdeki sınırlar

- **Ana bilgisayarın yanında değilse.** Ana bilgisayarın yanında olmayan denetlenen bir bilgisayardan dosyaları ana bilgisayara doğru sürüklemek desteklenmez; çünkü imlecin başka bir denetlenen bilgisayardan geçmesi gerekir. Bunun yerine kopyalayıp yapıştırın. Sürüklemenin iki sınırı daha [Bilgisayarlarınızı yerleştirin](/docs/arranging-computers/#limits) sayfasındadır.
- **Yavaş ilk veri.** 30 saniye boyunca hiçbir şey almayan bir aktarım, kaybolmuş bir bağlantı sayılır; bu, Mac’ler arasında da geçerlidir. Bir aktarımın ilk verisi, sistemin erişim istemesine zaman tanımak için 2 dakikaya kadar sürebilir. Yalnızca bulutta bulunan (OneDrive, iCloud) ve sistemin bundan daha uzun sürede indirdiği dosyalar kaybolmuş bağlantı olarak bildirilebilir.
- **Metin.** Pano metninin sınırları [Pano eşitleme nasıl çalışır](/docs/clipboard-sync/#limits) sayfasındadır.
