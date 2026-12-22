# Turkish: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = RoamKey’i ayarla
perm-accessibility-title = Erişilebilirlik
perm-accessibility-hint = Siz bu Mac’i başka bir bilgisayardan denetlerken RoamKey’in imleci hareket ettirmesini ve yazı yazmasını sağlar.
perm-open-settings = Ayarları aç
perm-input-monitoring-title = Giriş İzleme
perm-input-monitoring-hint = RoamKey’in bu Mac’in klavyesini ve faresini izlemesini sağlar; böylece bunlarla diğer bilgisayarlarınıza geçebilirsiniz.
perm-restart-explain = “Erişilebilirlik” izni açık; RoamKey’in çalışması için gereken tek şey bu. Kullanmaya başlamak için RoamKey’i yeniden başlatın; “Giriş İzleme” iznini daha sonra açabilirsiniz.
perm-restart = RoamKey’i yeniden başlat
perm-headline-missing =
    { $n ->
        [one] RoamKey için { $n } izin daha gerekli
       *[other] RoamKey için { $n } izin daha gerekli
    }
perm-summary-waiting = macOS bunları yalnızca sizin açmanıza izin verir. Henüz izin verilmemiş her öğe için “Ayarları aç” düğmesine tıklayın ve RoamKey’i açın.
perm-footer-waiting = Bu pencere kendiliğinden güncellenir. Her şeye izin verildiğinde RoamKey kendiliğinden yeniden başlar.
perm-headline-all-allowed = Her şeye izin verildi
perm-summary-checking = Yeniden denetleniyor…
perm-headline-all-set = Hazır
perm-summary-relaunching = Tüm izinler verildi. İzinlerin geçerli olması için RoamKey yeniden başlatılıyor…
perm-headline-restarting = RoamKey yeniden başlatılıyor
perm-summary-relaunching-ax = “Erişilebilirlik” izni açık. Geçerli olması için RoamKey yeniden başlatılıyor…
perm-summary-reopen-all = Tüm izinler verildi. İzinlerin geçerli olması için RoamKey’den çıkıp yeniden açın.
perm-footer-cannot-restart = RoamKey’in bu kopyası kendini yeniden başlatamıyor.
perm-headline-almost-done = Neredeyse bitti
perm-summary-reopen-ax = “Erişilebilirlik” izni açık. Geçerli olması için RoamKey’den çıkıp yeniden açın.
perm-allowed = İzin verildi
perm-not-allowed = İzin verilmedi

## Lock recovery window (macOS only)

lock-hide = Gizle
lock-hide-tooltip = Bu yönergeyi gizle; Mac’in kilit durumunu değiştirmez
lock-locked-title = Mac kilitli
lock-locked-instructions = RoamKey aktarmayı duraklattı ve klavyeyi Mac’e geri verdi. Mac’e fiziksel olarak bağlı klavyeyi kullanın: Mac’i karakter girmeden uyandırmak için Shift tuşuna bir kez basın, ardından bekleyin. Bu pencerede hâlâ “Mac kilitli” yazıyorsa Mac parolanızı yazın ve Return tuşuna basın.
lock-locked-assurance = Buraya hiçbir şey girilmez. RoamKey parolanızı hiçbir zaman okumaz, saklamaz veya göndermez.
lock-locked-status = Kilidin açıldığının onaylanması bekleniyor…
lock-unavailable-title = Mac’in durumu bilinmiyor
lock-unavailable-instructions = RoamKey artık Mac’in kilit durumunu doğrulayamıyor. Bu ileti gösterilirken parolanızı yazmayın. Monitörü Mac’e geçirin, Touch ID veya Apple Watch kullanın ya da klavye ve fare için donanım değiştiricinizi (KVM) kullanın.
lock-unavailable-assurance = RoamKey Mac parolanızı hiçbir zaman istemez veya iletmez.
lock-unavailable-status = Mac’in yeniden bağlanması bekleniyor…
lock-unlocked-title = Mac’in kilidi açık
lock-unlocked-instructions = Yeni bir aktarma oturumu başlatmak için imleci ayarlanan ekran kenarından geçirin.
lock-unlocked-assurance = Önceki aktarma otomatik olarak sürdürülmedi.
lock-unlocked-status = Kilidin açık olduğu doğrulandı
lock-peer-source = Kimliği doğrulanmış durum: { $addr }

## Windows for adding and confirming a computer

authorize-title = Yetkisiz bilgisayar
authorize-explain = Yetkisiz bir bilgisayar bağlanmaya çalışıyor. Onu yetkilendirmek istiyor musunuz?
fingerprint-sha256 = SHA-256 parmak izi
fingerprint-title = Sertifika parmak izi ekle
fingerprint-explain = Sertifika parmak izi, bir bilgisayarın benzersiz tanımlayıcısıdır.
fingerprint-where = Bağlanmak istediğiniz bilgisayarda `Genel` bölümünde bulabilirsiniz.
fingerprint-description = Açıklama
fingerprint-confirm = Onayla

## Clipboard privacy window

privacy-suppressed-hint = Bu bilgisayarda en öndeki uygulama aşağıdaki girdilerden biriyle eşleştiğinde, panosunun içeriği diğer bilgisayarlara yayınlanmaz.
privacy-empty = Henüz hariç tutulan uygulama yok — aşağıdan ekleyin.
privacy-add-title = Uygulama ekle
privacy-add-button = Hariç tutma listesine ekle
privacy-app-picker-title = Uygulama
privacy-pick-hint = Panosu paylaşılmayacak, çalışan bir uygulama seçin.
privacy-remove-tooltip = Hariç tutma listesinden kaldır
