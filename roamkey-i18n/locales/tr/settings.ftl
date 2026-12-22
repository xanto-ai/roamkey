# Turkish: settings window, release shortcut and language setting.

language-save-failed = Dil ayarı kaydedilemedi
language-title = Dil
language-follow-system = Sistemle aynı

## Settings window, warnings at the top

settings-capture-status-title = Girdiyi okuma ve uygulama durumu
settings-capture-disabled-title = Girdiyi okuma kapalı
settings-capture-disabled-hint = Giden ve gelen bağlantılar için gereklidir.
settings-emulation-disabled-title = Girdiyi uygulama kapalı
settings-emulation-disabled-hint = Gelen bağlantılar için gereklidir.
settings-reenable = Yeniden etkinleştir
settings-relaunch-required-title = Yeniden başlatma gerekli
settings-relaunch-required-hint = “Erişilebilirlik” izni verildi — girdiyi okumayı ve uygulamayı etkinleştirmek için yeniden başlatın.
settings-relaunch = Yeniden çalıştır
settings-grant-hint = Etkinleştirmek için “Erişilebilirlik” iznini verin.
settings-grant = İzin ver
settings-relaunch-manually = RoamKey’den çıkıp yeniden açın.

## Settings window, "General" group

settings-general-title = Genel
settings-hostname-port-title = Bilgisayar adı ve bağlantı noktası
settings-hostname-unknown = Bilgisayar adı belirlenemedi
settings-fingerprint-title = Sertifika parmak izi
settings-launch-at-login = Oturum açılışında başlat
settings-launch-at-login-hint = Oturum açtığınızda RoamKey’i arka planda başlat
settings-port-failed = Bağlantı noktası değiştirilmedi: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Denetlerken otomatik bırakma
settings-auto-release-hint = Karşıdaki bilgisayar, imlecin ekran kenarına ulaştığını bildiremediğinde (genellikle ekranı kilitli olduğundan) devreye giren yedek bırakma yöntemi. Kendi kendine bırakan bilgisayarlara etkisi yoktur; imleç bırakma kısayolu her iki durumda da çalışır.
settings-release-threshold-title = Bırakma eşiği
settings-release-threshold-hint = Otomatik bırakmanın devreye girmesi için imlecin, girdiği ekran kenarına doğru kaç piksel itilmesi gerektiği.
settings-threshold-disabled = Kapalı
settings-threshold-px = { $n } px
settings-threshold-off = kapalı

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Giden bağlantılar
settings-add = Ekle
settings-no-connections-title = Bağlantı yok
settings-no-connections-hint = + düğmesiyle yeni bir bilgisayar ekleyin.

## Settings window, "Incoming Connections" group

settings-incoming-title = Gelen bağlantılar
settings-authorize = Yetkilendir
settings-no-devices-title = Kayıtlı bilgisayar yok
settings-no-devices-hint = “Yetkilendir” düğmesiyle yeni bir bilgisayarı yetkilendirin.

## Settings window, "Network Discovery" group

settings-discovery-title = Ağ keşfi
settings-discovery-hint = Bilgisayarların, birden çok ağ bağlantısı olan bilgisayarlarda sistemin tercih ettiği arayüzü seçebilmesi için Bonjour kayıtlarını duyurur (ve kullanır). mDNS çoklu yayınının güvenlik duvarıyla engellendiği ağlarda kapatın.
settings-mdns-title = mDNS keşfi
settings-mdns-hint = Hizmet sırası ipuçları için _roamkey._udp.local. kullanılır.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Pano gizliliği
settings-clipboard-privacy-hint = Bu listedeki uygulamalar panolarını diğer bilgisayarlarla asla paylaşmaz — parola yöneticileri ve panosunun eşitlenmesini istemediğiniz diğer araçlar için kullanışlıdır.
settings-suppressed-apps = Hariç tutulan uygulamalar
settings-apps-count =
    { $n ->
        [one] { $n } uygulama
       *[other] { $n } uygulama
    }
settings-manage = Yönet

## Settings window, "Release Shortcut" group

shortcut-title = Bırakma kısayolu
shortcut-hint = Başka bir bilgisayar imleci yakalamışken imleci bu bilgisayara geri bırakmak için bu kısayolu basılı tutun. Değiştirmek için düğmeye tıklayıp yeni bir tuş birleşimine basın.
shortcut-release-title = Fareyi bırak
shortcut-release-hint = Varsayılan: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Bırakma kısayolunu ayarlamak için tıklayıp bir tuş birleşimine basın. Esc iptal eder.
shortcut-click-to-set = Ayarlamak için tıklayın
shortcut-press = Bir kısayola basın…

## Settings window, "About" group

settings-about-title = Hakkında
settings-version-title = Sürüm
settings-version-value = { $version } · derleme { $commit }
settings-copy-version-tooltip = Tam sürüm ayrıntılarını kopyala
settings-built-title = Derleme tarihi
settings-source-title = Kaynak kodu

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac’in kilidi açıldı. Aktarmaya devam etmek için imleci ayarlanan ekran kenarından geçirin.
settings-local-unsupported = “{ $name }” bilgisayarında dosya kopyalandı ama bu bilgisayar henüz dosya aktarımını desteklemiyor.
settings-local-unsupported-no-name = Başka bir bilgisayar dosya kopyaladı ama bu bilgisayar henüz dosya aktarımını desteklemiyor.
