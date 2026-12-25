# Turkish: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] “{ $name }” bilgisayarından dosyalar alınıyor…
        [1] “{ $what }”, “{ $name }” bilgisayarından alınıyor…
       *[other] “{ $name }” bilgisayarından { $count } dosya alınıyor…
    }
notify-receiving-no-name =
    { $count ->
        [0] Başka bir bilgisayardan dosyalar alınıyor…
        [1] “{ $what }”, başka bir bilgisayardan alınıyor…
       *[other] Başka bir bilgisayardan { $count } dosya alınıyor…
    }
notify-receiving-sized =
    { $count ->
        [0] “{ $name }” bilgisayarından dosyalar alınıyor ({ $size })…
        [1] “{ $what }”, “{ $name }” bilgisayarından alınıyor ({ $size })…
       *[other] “{ $name }” bilgisayarından { $count } dosya alınıyor ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Başka bir bilgisayardan dosyalar alınıyor ({ $size })…
        [1] “{ $what }”, başka bir bilgisayardan alınıyor ({ $size })…
       *[other] Başka bir bilgisayardan { $count } dosya alınıyor ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Dosyalar hazır. Yapıştırmak için yapıştırma tuşlarına yeniden basın
        [1] “{ $what }” hazır. Yapıştırmak için yapıştırma tuşlarına yeniden basın
       *[other] { $count } dosya hazır. Yapıştırmak için yapıştırma tuşlarına yeniden basın
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Dosyalar alınamadı: “{ $name }” bilgisayarıyla bağlantı koptu
        [1] “{ $what }” alınamadı: “{ $name }” bilgisayarıyla bağlantı koptu
       *[other] { $count } dosya alınamadı: “{ $name }” bilgisayarıyla bağlantı koptu
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Dosyalar alınamadı: başka bir bilgisayarla bağlantı koptu
        [1] “{ $what }” alınamadı: başka bir bilgisayarla bağlantı koptu
       *[other] { $count } dosya alınamadı: başka bir bilgisayarla bağlantı koptu
    }
notify-failed-no-space =
    { $count ->
        [0] Dosyalar alınamadı: bu bilgisayarda yer kalmadı
        [1] “{ $what }” alınamadı: bu bilgisayarda yer kalmadı
       *[other] { $count } dosya alınamadı: bu bilgisayarda yer kalmadı
    }
notify-failed-not-writable = Bu klasöre bırakılamıyor: oraya yazma izni yok
notify-failed-path-too-long =
    { $count ->
        [0] Dosyalar alınamadı: hedef yolu çok uzun
        [1] “{ $what }” alınamadı: hedef yolu çok uzun
       *[other] { $count } dosya alınamadı: hedef yolu çok uzun
    }
notify-failed-contains-link =
    { $count ->
        [0] Dosyalar aktarılamadı: sembolik bağlantı içeriyor ve sürükleme bunları taşıyamaz. Bunun yerine kopyalayıp yapıştırın
        [1] “{ $what }” aktarılamadı: sembolik bağlantı içeriyor ve sürükleme bunları taşıyamaz. Bunun yerine kopyalayıp yapıştırın
       *[other] { $count } dosya aktarılamadı: sembolik bağlantı içeriyorlar ve sürükleme bunları taşıyamaz. Bunun yerine kopyalayıp yapıştırın
    }
notify-failed-return-lost =
    { $count ->
        [0] Bu bilgisayara geri sürüklenen dosyalar alınamadı. Yeniden sürükleyin veya kopyalayıp yapıştırın
        [1] Bu bilgisayara geri sürüklenen “{ $what }” alınamadı. Yeniden sürükleyin veya kopyalayıp yapıştırın
       *[other] Bu bilgisayara geri sürüklenen { $count } dosya alınamadı. Yeniden sürükleyin veya kopyalayıp yapıştırın
    }
notify-failed-not-sent =
    { $count ->
        [0] Dosyalar “{ $name }” bilgisayarına gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
        [1] “{ $what }”, “{ $name }” bilgisayarına gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
       *[other] { $count } dosya “{ $name }” bilgisayarına gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Dosyalar başka bir bilgisayara gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
        [1] “{ $what }” başka bir bilgisayara gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
       *[other] { $count } dosya başka bir bilgisayara gönderilemedi: o bilgisayar bağlı değil veya ona dosya gönderme kapalı
    }
notify-send-failed =
    { $count ->
        [0] Dosyalar gönderilemedi: bir dosya okunamadı veya gönderilirken değişti
        [1] “{ $what }” gönderilemedi: dosya okunamadı veya gönderilirken değişti
       *[other] { $count } dosya gönderilemedi: bir dosya okunamadı veya gönderilirken değişti
    }
notify-failed-other =
    { $count ->
        [0] Dosyalar alınamadı: ayrıntılar için RoamKey günlüğüne bakın
        [1] “{ $what }” alınamadı: ayrıntılar için RoamKey günlüğüne bakın
       *[other] { $count } dosya alınamadı: ayrıntılar için RoamKey günlüğüne bakın
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Dosyalar buraya bırakılamaz. Dosyalar alma klasörüne kaydedildi
notify-failed-moved-away = İmleç bırakma konumundan ayrıldığı için uygulamaya hiçbir şey eklenmedi. Dosyalar alma klasörüne kaydedildi
notify-failed-input-changed = Aktarım sırasında bir tıklama, tuşa basma veya pencere değişikliği oldu; bu yüzden uygulamaya hiçbir şey eklenmedi. Dosyalar alma klasörüne kaydedildi
notify-failed-not-accepted = Uygulama dosyaların alındığını onaylamadı. Dosyalar alma klasörüne kaydedildi. Uygulamayı kontrol edin, gerekirse dosyaları yeniden sürükleyin
notify-failed-elevated = Bu pencere yönetici olarak çalışıyor ve bırakılanı kabul edemiyor. Dosyalar alma klasörüne kaydedildi
notify-failed-folder-gone = Özgün klasör artık yok, bu yüzden hiçbir şey yerleştirilmedi. Dosyalar alma klasörüne kaydedildi
notify-failed-not-placed = Dosyalar özgün klasöre yerleştirilemedi. Dosyalar alma klasörüne kaydedildi
notify-failed-no-room = O klasörün bulunduğu diskte yeterli yer yok, bu yüzden dosyalar oraya yerleştirilemedi. Dosyalar alma klasörüne kaydedildi

## The transfer window (macOS)

notify-window-waiting = Diğer bilgisayarın göndermesi bekleniyor…
notify-window-received = { $done } alındı
notify-window-received-of = { $done } alındı, toplam { $total }
notify-window-placing = “{ $folder }” klasörüne yerleştiriliyor…
notify-window-done-folder =
    { $count ->
        [0] Dosyalar “{ $folder }” klasörüne yerleştirildi
        [1] “{ $what }”, “{ $folder }” klasörüne yerleştirildi
       *[other] { $count } dosya “{ $folder }” klasörüne yerleştirildi
    }
notify-window-done-app =
    { $count ->
        [0] Dosyalar uygulamaya eklendi
        [1] “{ $what }” uygulamaya eklendi
       *[other] { $count } dosya uygulamaya eklendi
    }
notify-window-pasted =
    { $count ->
        [0] Dosyalar alındı ve yapıştırıldı
        [1] “{ $what }” alındı ve yapıştırıldı
       *[other] { $count } dosya alındı ve yapıştırıldı
    }
notify-window-cancelled =
    { $count ->
        [0] Dosyaları alma işlemi iptal edildi
        [1] “{ $what }” alma işlemi iptal edildi
       *[other] { $count } dosyayı alma işlemi iptal edildi
    }
notify-window-cancel = İptal
notify-window-reveal = Finder'da Göster
notify-window-close = Kapat

## Links that were left out

notify-links-skipped =
    { $count ->
        [one] { $count } bağlantı aktarılmadı (sembolik bağlantılar Windows’a gönderilemez)
       *[other] { $count } bağlantı aktarılmadı (sembolik bağlantılar Windows’a gönderilemez)
    }
notify-links-skipped-rest =
    { $count ->
        [one] { $count } bağlantı aktarılmadı (sembolik bağlantılar Windows’a gönderilemez); diğer dosyalar alındı
       *[other] { $count } bağlantı aktarılmadı (sembolik bağlantılar Windows’a gönderilemez); diğer dosyalar alındı
    }
notify-links-not-sent =
    { $count ->
        [one] { $count } bağlantı gönderilmedi (sembolik bağlantılar ve junction’lar diğer bilgisayarlara gönderilemez)
       *[other] { $count } bağlantı gönderilmedi (sembolik bağlantılar ve junction’lar diğer bilgisayarlara gönderilemez)
    }
notify-links-not-sent-rest =
    { $count ->
        [one] { $count } bağlantı gönderilmedi (sembolik bağlantılar ve junction’lar diğer bilgisayarlara gönderilemez); diğer dosyalar gönderildi
       *[other] { $count } bağlantı gönderilmedi (sembolik bağlantılar ve junction’lar diğer bilgisayarlara gönderilemez); diğer dosyalar gönderildi
    }

## Files that were renamed

notify-renamed-head =
    { $count ->
        [one] { $count } ad bu bilgisayarda kullanılamıyor, değiştirildi:
       *[other] { $count } ad bu bilgisayarda kullanılamıyor, değiştirildi:
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
        [one] ve { $count } tane daha; liste RoamKey günlüğünde
       *[other] ve { $count } tane daha; liste RoamKey günlüğünde
    }
notify-renamed-more-short =
    { $count ->
        [one] ve { $count } tane daha
       *[other] ve { $count } tane daha
    }

## Long text

notify-text-too-long = Bu metin diğer bilgisayarlarınıza kopyalanamayacak kadar uzun ({ $size }, sınır { $limit }). Metni dosya olarak kaydedin ve onun yerine dosyayı kopyalayın.
notify-text-peer-outdated = Uzun metin alabilmesi için “{ $name }” bilgisayarında RoamKey’in daha yeni bir sürümü gerekiyor. Kısa metinler çalışmaya devam ediyor.
notify-text-peer-outdated-no-name = Uzun metin alabilmesi için diğer bilgisayarda RoamKey’in daha yeni bir sürümü gerekiyor. Kısa metinler çalışmaya devam ediyor.
notify-text-failed = “{ $name }” bilgisayarında kopyalanan uzun metin ulaşmadı. Yeniden kopyalayın.
notify-text-failed-no-name = Başka bir bilgisayarda kopyalanan uzun metin ulaşmadı. Yeniden kopyalayın.
notify-text-receiving = “{ $name }” bilgisayarından uzun metin alınıyor ({ $size })…
notify-text-receiving-no-name = Başka bir bilgisayardan uzun metin alınıyor ({ $size })…
notify-text-ready = Uzun metin ulaştı. Artık yapıştırabilirsiniz.

## Other

notify-peer-unsupported = “{ $name }” bilgisayarı henüz dosya aktarımını desteklemiyor. Klavye, fare ve metin panosu çalışmaya devam ediyor.
notify-peer-unsupported-no-name = Diğer bilgisayar henüz dosya aktarımını desteklemiyor. Klavye, fare ve metin panosu çalışmaya devam ediyor.
notify-unnamed-files = Dosya

## Keys not delivered
notify-keys-undelivered =
    { $count ->
        [one] “{ $name }” bilgisayarına ulaşmayan { $count } tuş vuruşu var. Orada yazdıklarınızı kontrol edin.
       *[other] “{ $name }” bilgisayarına ulaşmayan { $count } tuş vuruşu var. Orada yazdıklarınızı kontrol edin.
    }
notify-keys-undelivered-no-name =
    { $count ->
        [one] Diğer bilgisayara ulaşmayan { $count } tuş vuruşu var. Orada yazdıklarınızı kontrol edin.
       *[other] Diğer bilgisayara ulaşmayan { $count } tuş vuruşu var. Orada yazdıklarınızı kontrol edin.
    }
