---
title: "RoamKey’le tanışın: tüm bilgisayarlarınız için tek klavye ve fare"
description: RoamKey’in ne yaptığı, nereden geldiği, bugün neleri içerdiği ve henüz neyin olmadığı. Herkese açık ilk sürüm olan 0.19.0, Aralık 2026’da çıktı.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Bu yazının başlığı, RoamKey logosunun yanında
topic: t007
related: [changelog/0-19-0, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0, 2026-12-22 tarihinde yayımlandı. İlk herkese açık sürümdür. Bu yazı RoamKey’in ne olduğunu, nereden geldiğini, neleri içerdiğini ve nelerin hâlâ eksik olduğunu anlatır. Listeler güncel tutulur: yalnızca ilk sürümü değil, RoamKey’in bugünkü halini anlatırlar.

## RoamKey nedir

RoamKey bir yazılım KVM’dir. Masanızdaki bilgisayarlar arasında tek klavye ve fareyi yerel ağ üzerinden paylaşır. İmleci bir ekranın kenarından geçirirsiniz ve sonraki bilgisayarda devam eder. Klavye onu izler, pano metni ve dosyalar da.

Bir masada iki veya daha fazla bilgisayarla, örneğin bir Mac ve bir Windows PC ile çalışanlar içindir. Terim size yeniyse [Yazılım KVM nedir?](/guides/what-is-a-software-kvm/) yazısını okuyun.

![Bir imleç ortadaki Mac’ten çıkar, sağdaki Windows bilgisayara girer ve orada metin yazılır, ardından soldaki MacBook’a kadar ilerler; hepsi tek klavye ve fareyle](/media/hero.en.webp)

## Ücretsiz ve tamamı

RoamKey, GNU Genel Kamu Lisansı’nın 3. veya sonraki sürümü (GPL-3.0-or-later) kapsamında özgür yazılımdır. Tek bir sürümü vardır. Ücretli bir kademesi, bilgisayar sayısında sınırı, hesabı ve lisans anahtarı yoktur. Şifreleme, pano eşitleme ve dosya kopyalama onun parçasıdır.

## Nereden geliyor

RoamKey, Jon Kinney ve katkıda bulunanların [Mousehop](https://github.com/jondkinney/mousehop) projesinin, o da Ferdinand Schober ve katkıda bulunanların [lan-mouse](https://github.com/feschber/lan-mouse) projesinin çatalı olduğundan, bu projelerin değiştirilmiş bir sürümüdür. Onların emeği sayesinde var. Aralık 2026’dan beri değiştirilmektedir ve işleme geçmişi özgün her işlemi ve yazarı korur. RoamKey, iki projeyle de bağlantılı değildir ve onlar tarafından desteklenmez; onlara bağlanamaz.

Daha önce Mousehop kullandıysanız RoamKey ilk açılışında ayarlarını ve sertifikasını kopyalar; böylece bağlantılarınız çalışmaya devam eder.

## RoamKey neleri içerir

- **Adressiz bir kurulum.** Klavye ve farenin bulunduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine tıklayın. Diğerlerini yerel ağda bulur ve tanıdığınız her birini yerleşime sürüklersiniz. Bkz. [Başlarken](/docs/getting-started/).
- **Masanız gibi bir yerleşim.** Her bilgisayar bir tuvalde bir kutucuktur. Kutucukları istediğiniz yana veya başka iki kutucuğun arasına sürükleyin; imleç art arda birkaç bilgisayardan geçebilir. Her kutucuk, bilgisayarının gerçek duvar kâğıdını gösterir.
- **Değiştirebileceğiniz bir ana bilgisayar.** Başka bir bilgisayarda **Bu bilgisayarı ana bilgisayar yap** düğmesine tıklayın; aynı yerleşimle devralır.
- **Pano metni.** Bir bilgisayarda kopyalayın, diğerinde yapıştırın; kopya başına 100 MiB’a kadar düz metin olarak. Uzun metin kopyalama yenidir ve şimdiye kadar yalnızca macOS’ta sınandı.
- **macOS ve Windows’ta dosyalar.** Dosya veya klasörleri kopyalayın, geçin ve yapıştırın. Yapıştırdığınızda gönderilirler. Bir Mac onları arka planda alır ve küçük bir pencere ne kadar ilerlediklerini gösterir.
- **Şifreleme.** Klavye ve fare girdisi DTLS ile, dosyalar TLS ile iletilir. Bkz. [Varsayılan olarak şifreleme](/blog/encryption-by-default/).
- **18 dil.** Arayüzün tamamı. Bkz. [RoamKey 18 dilde](/blog/eighteen-languages/).
- **İmzalı yükleyiciler.** Apple silicon’lı macOS için, macOS 15 veya üzeri, ve 64 bit Windows 10 veya üzeri için. macOS uygulaması Apple tarafından noter onayından geçirilmiştir. Linux’ta RoamKey kaynaktan derlenir.

![“Bunu ana bilgisayar yap” düğmesine tıklama, ardından iki bilgisayarın kartlarını yerleşime sürükleme; bilgisayarlar orada bağlı kutucuklara dönüşür](/media/setup.en.webp)

0.19.0’da nelerin değiştiği, o sürümün [değişiklik günlüğü sayfasındadır](/changelog/0-19-0/).

## Henüz olmayanlar

- **Linux paketleri.** Linux paketi ve Intel işlemcili Mac’ler için yükleyici yoktur. İkisi de kaynaktan derlenir.
- **Linux’ta dosyalar.** Dosya kopyalama ve sürükleme Linux’ta henüz desteklenmiyor; Windows’a ve Windows’tan dosya kopyalama yenidir ve daha fazla sınanması gerekir.
- **X11 altında Linux ana bilgisayar.** X11 altında bir Linux bilgisayar denetlenebilir ama diğer bilgisayarları denetleyemez. Birden çok bilgisayarı yerleştirme Linux’ta sınanmadı.
- **Panoda düz metinden fazlası.** Görseller ve biçimli metin eşitlenmez.
- **Otomatik güncellemeler.** RoamKey kendini güncellemez. Yeni sürümler elle kurulur.
- **Telefonlar ve tabletler.** Telefonlar veya tabletler için bir sürüm yoktur.
- **Yerel ağ dışında kullanım.** RoamKey yalnızca yerel ağda çalışır.

Bilinen bir sorun: Windows’ta `roamkey cli` ile gönderilen bir komut kaybolabilir.

## Deneyin

[RoamKey’i indirin](/download/), iki bilgisayara kurun ve imleci karşıya geçirin. Yalnızca güvendiğiniz bir ağda kullanın ve yalnızca tanıdığınız bilgisayarları ekleyin. Bir şey çalışmazsa [GitHub’da bir konu açın](https://github.com/xanto-ai/roamkey/issues). Şu anda en çok Windows ve Linux masaüstlerinden gelen bildirimler yardımcı olur.
