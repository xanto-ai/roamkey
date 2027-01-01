---
title: RoamKey ile iki bilgisayar arasında kopyalayıp yapıştırma
description: RoamKey’in pano eşitlemesinin ne yaptığı, sınırlarının nerede olduğu (100 MiB’a kadar düz metin, macOS ve Windows’ta dosyalar) ve tek bir bilgisayar için nasıl kapatılacağı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu rehberin başlığı, RoamKey logosunun yanında
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Bir bilgisayarda metni kopyalayın, imleci diğerine taşıyın ve yapıştırın: RoamKey metni birlikte gönderir. Kopya başına 100 MiB’a kadar düz metni, macOS ve Windows’ta ayrıca dosya ve klasörleri işler. Paylaşım yeni bağlantılarda açıktır ve her yönün, her bilgisayar için kendi anahtarı vardır; böylece kapatabilirsiniz.

## Metin kopyalama

1. Bir bilgisayarda metni seçin ve her zamanki gibi kopyalayın.
2. İmleci diğer bilgisayara taşıyın.
3. Her zamanki gibi yapıştırın.

![Mac’te kopyalanan metin, bir Windows bilgisayardaki pencereye yapıştırılıyor](/media/clipboard.en.webp)

Her iki yönde ve farklı sistemler arasında çalışır. Ana bilgisayarın yanında olmayan bir bilgisayarla da çalışır. Denetlenen iki bilgisayar arasında metin ana bilgisayardan geçer.

Paylaşım, bir bilgisayar bağlandığında başlar. İmleci önce onun üzerine taşımanız gerekmez. Bir ayrıntı: bir bilgisayarı eklemeden önce kopyaladığınız metin sonradan gönderilmez. Yeniden kopyalayın.

## macOS ve Windows’ta dosya kopyalama

1. Finder’da veya Dosya Gezgini’nde dosya ya da klasörleri kopyalayın.
2. İmleci diğer bilgisayara taşıyın.
3. macOS’ta Komut+V, Windows’ta Ctrl+V tuşlarına basın.

Kopyalama yalnızca dosya listesini duyurur. Dosyaların kendisi, yapıştırdığınızda şifrelenerek gönderilir. Bu, kopyaladığınız bilgisayarın o anda hâlâ bağlı olması ve dosyalara hâlâ sahip olması gerektiği anlamına gelir.

![Bir Mac’te kopyalanan iki dosya, yapıştırdıktan sonra başka bir Mac’teki bir klasörde görünür](/media/files.en.webp)

- Mac’te bir Finder penceresinde veya masaüstünde bir kez yapıştırın ve başka bir işe geçin. Dosyalar tamamlandıklarında o klasörde görünür. İlk seferinde macOS, RoamKey’in Finder’ı denetleyip denetleyemeyeceğini sorar.
- Mac’teki diğer tüm uygulamalarda, indirme 15 saniyeden uzun sürerse RoamKey kendiliğinden yapıştırmaz. Dosyalar hazır olduğunda size haber verir ve siz Komut+V tuşuna yeniden basarsınız.
- Mac’te sağ üst köşedeki küçük bir pencere neyin geldiğini gösterir ve bir iptal düğmesi içerir. Windows’ta 50 MB’tan büyük bir indirme başladığında bir bildirim gösterilir.
- Bu şekilde yalnızca sade yapıştırma kısayolu işlenir. Bir menüden yapıştırma her zamanki gibi davranır.

![Bir Mac’in köşesindeki küçük pencere: ilerleme çubuğuyla süren bir aktarım ve tamamlanmış bir aktarım](/media/window-transfer.en.webp)

Windows’a ve Windows’tan dosya kopyalama yenidir ve daha fazla sınanması gerekir. Linux henüz dosya kopyalamayı desteklemiyor. Ayrıntılar [Dosyaları kopyalama](/docs/copying-files/) sayfasındadır.

## Sınırlar

- **Yalnızca düz metin.** Biçimlendirme korunmaz. Görseller eşitlenmez, biçimli metin de eşitlenmez.
- **Kopya başına en fazla 100 MiB.** Sınır karakterleri değil, UTF-8 bayt sayısını sayar: bir İngilizce harf bir bayt, çoğu Çince karakter üç bayt tutar. Daha uzun metin gönderilmez ve bir bildirim bunu söyler. Kopyaladığınız bilgisayarın panosunda kalır.
- **Uzun metin biraz daha fazlasını ister.** Birkaç kilobayttan uzun metin kopyalama yenidir ve yalnızca macOS’ta sınandı; Windows’ta ve Linux’ta henüz sınanmadı. İki bilgisayarda da uzun metni destekleyen bir sürüm gerekir ve RoamKey’in TCP bağlantı noktası açık olmalıdır. Linux’ta kendine özgü bazı sınırları vardır. Bkz. [Uzun metin](/docs/clipboard-sync/#long-text).
- **Diğer bilgisayar bağlı olmalıdır.** Ana bilgisayar bağlı değilken denetlenen bir bilgisayarda yapılan kopya sonrası için saklanmaz.
- **Çok hızlı kopyalar.** RoamKey panoya kısa aralıklarla bakar. Neredeyse aynı anda yapılan iki kopya tek olarak ulaşabilir.

## Tek bir bilgisayar için kapatma

Her bağlantının dört anahtarı vardır. Metin ve dosyalar ayrıdır, iki yön de öyle.

| Ayarlar’daki anahtar | Neye izin verir |
| --- | --- |
| **Panoyu o bilgisayarla paylaş** | Bu bilgisayarda kopyaladığınız metin o bilgisayara gider |
| **O bilgisayardan gelen panoyu kabul et** | O bilgisayarda kopyalanan metin bu bilgisayarın panosuna konur |
| **Dosya gönder** | Bu bilgisayarda kopyaladığınız veya sürüklediğiniz dosyalar o bilgisayara gidebilir |
| **Dosya al** | O bilgisayarda kopyalanan veya sürüklenen dosyalar bu bilgisayara gelebilir |

Ana bilgisayarda bunları değiştirmek için:

1. Ana bilgisayar penceresinde bilgisayarın kutucuğundaki menüyü açın ve **Ayrıntılar…** seçeneğini seçin. Ayarlar, o bilgisayarın satırı genişletilmiş olarak açılır.
2. İstemediğiniz anahtarları kapatın.

![Ayarlar penceresinde bir bağlantının dört paylaşım anahtarı: ikisi pano, ikisi dosyalar için, hepsi açık](/media/window-sharing.en.webp)

Değişiklik hemen çalışır ve yeniden başlatmadan sonra da korunur. Her yön için iki bilgisayar da denetlenir; bu yüzden ikisinden biri kapattığı anda o yön kapanır. Denetlenen bir bilgisayarda ana bilgisayara ait anahtarlar **Ayarlar**’da, Gelen bağlantılar altındadır.

Metin anahtarlarını kapatmak dosya kopyalamayı açık bırakır, tersi de geçerlidir. Dosya alamayan bir bilgisayar için, örneğin bir Linux bilgisayar için, **Dosya gönder** ve **Dosya al** grileşir.

## Parolaları dışarıda tutma

Bazı kopyalar bilgisayardan asla çıkmamalıdır.

- **Ayarlar**’da Pano gizliliği altında **Yönet** seçeneğini seçin ve kopyaları asla paylaşılmayacak uygulamaları, örneğin bir parola yöneticisini seçin. RoamKey, kopyalama anında hangi uygulamanın önde olduğuna bakar.
- macOS’ta bir uygulamanın gizli olarak işaretlediği kopyalar kendiliğinden dışarıda bırakılır. Çoğu parola yöneticisi kopyalarını bu şekilde işaretler.

![“Pano gizliliği” penceresi: hariç tutulan iki uygulama ve bir tane daha eklemek için bir seçici](/media/window-clipboard-privacy.en.webp)

Liste her bilgisayar için ayrı tutulur; bu yüzden parola kopyaladığınız her bilgisayarda ayarlayın.

## Daha fazlasını nerede okumalı

- [Pano eşitleme](/docs/clipboard-sync/), her anahtarı ve yapılandırma dosyasındaki karşılık gelen anahtarları anlatır.
- [Dosyaları kopyalama](/docs/copying-files/), dosyaları ekran kenarından sürüklemeyi ve Windows’taki sınırları kapsar.
- [Şifreleme](/docs/encryption/), bilgisayarlar arasındaki bağlantının nasıl korunduğunu açıklar.
