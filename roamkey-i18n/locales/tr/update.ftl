# Turkish: new versions of RoamKey.

## Card in the main window: titles
update-available = Yeni sürüm var: RoamKey { $version }
update-behind = Bazı bilgisayarlarda eski sürüm var
update-preparing = RoamKey { $version } hazırlanıyor…
update-waiting-files = Dosyaların ulaşması bekleniyor
update-blocked-one = “{ $name }” hazır değil
update-blocked-here = Bu bilgisayar hazır değil
update-blocked-some =
    { $n ->
        [one] { $n } bilgisayar hazır değil
       *[other] { $n } bilgisayar hazır değil
    }
update-countdown =
    { $n ->
        [one] Kurulum { $n } saniye sonra başlayacak
       *[other] Kurulum { $n } saniye sonra başlayacak
    }
update-installing = RoamKey { $version } kuruluyor…
update-done = RoamKey { $version } sürümüne güncellendi
update-one-more-step = Güncellendi, bir adım kaldı
update-not-all = Bazı bilgisayarlar güncellenemedi
update-not-done = Güncelleme yapılamadı

## Card in the main window: explanations below the title
update-this-has = Bu bilgisayarda { $version } sürümü var
update-this-is-new = Bu bilgisayarda zaten { $version } sürümü var
update-count = { $m } bilgisayardan { $n } tanesi güncellenecek
update-on-host = “{ $name }” ana bilgisayarından güncelleyin
update-by-hand = Elle güncelleyeceğiniz bilgisayarlar için yükleyiciyi “İndirme sayfası” düğmesinden alın
update-keep-working = Çalışmaya devam edebilirsiniz. Her şey hazır olunca kurulum başlar
update-keep-working-all = Çalışmaya devam edebilirsiniz. Kurulum ancak tüm bilgisayarlar hazır olunca başlar
update-files-moving = Tüm dosyalar ulaşınca güncelleme devam eder
update-nothing-installed = Henüz hiçbir şey kurulmadı
update-will-reopen = RoamKey kendiliğinden kapanıp yeniden açılır; klavye ve fare kısa bir süre çalışmaz
update-started-by = “{ $name }” ana bilgisayarında başlatıldı
update-all-done =
    { $n ->
        [2] İki bilgisayar da güncel
        [one] { $n } bilgisayar güncel
       *[other] { $n } bilgisayarın tümü güncel
    }

## Card in the main window: list of computers
update-this-computer = Bu bilgisayar
update-plan-update = Güncellenecek
update-plan-current = Güncel
update-plan-offline = Çevrimdışı, bu kez güncellenmeyecek
update-plan-too-old = Sürüm kendiliğinden güncellenemeyecek kadar eski; elle güncelleyin
update-plan-platform = Bu sistemde elle güncelleyin; nasıl yapılacağını “İndirme sayfası” düğmesinden öğrenebilirsiniz
update-plan-disk-image = Önce RoamKey’i “Uygulamalar” klasörüne taşıyın, sonra oradan açın
update-plan-not-writable = RoamKey bulunduğu yerde değiştirilemiyor; elle güncelleyin
update-plan-not-installed = Yükleyiciyle kurulmamış; elle güncelleyin
update-plan-there = O bilgisayarda güncelleyin
update-stage-idle = Bekliyor
update-stage-downloading = İndiriliyor, %{ $n }
update-stage-checking = İndirilen dosya kontrol ediliyor
update-stage-ready = Hazır
update-stage-installing = Kuruluyor
update-stage-done = Güncellendi
update-rolled-back = Güncellenemedi; eski sürüme dönüldü
update-needs-permission = Güncellendi ancak klavye ve fare henüz çalışmıyor. O bilgisayarda RoamKey’in gösterdiği adımları izleyerek yeniden izin verin
update-needs-permission-here = Güncellendi ancak klavye ve fare henüz çalışmıyor. RoamKey’in gösterdiği adımları izleyerek yeniden izin verin

## Why something did not work
update-error-no-info = GitHub, Gitee ve roamkey.ai yanıt vermiyor. İnternet bağlantısını kontrol edin
update-error-bad-info = Yeni sürümlerle ilgili gelen bilgiler güvenilir olmadığından kullanılmadı. Daha sonra yeniden deneyin
update-error-not-offered = Bu sürüm geri çekildi, artık kurulamaz
update-error-download = İndirme tamamlanmadı. İnternet bağlantısını kontrol edin
update-error-corrupt = İndirilen dosya doğru dosya olmadığından kurulmadı
update-error-publisher = İndirilen uygulama RoamKey’in geliştiricilerinden gelmediği için kurulmadı
update-error-no-space = Yeterli boş alan yok
update-error-not-writable = RoamKey’i değiştirme izni yok; elle güncelleyin
update-error-system-too-old = İşletim sistemi bu sürüm için çok eski
update-error-install = Kurulamadı; eski sürüm kullanılmaya devam ediyor
update-error-did-not-start = Yeni sürüm açılmadığından eski sürüme dönüldü
update-error-busy = Başka bir güncelleme zaten sürüyor
update-error-interrupted = Güncelleme sırasında RoamKey veya bilgisayar kapatıldı
update-error-offline = Bilgisayar çevrimdışı oldu
update-error-missing = Güncellemeden sonra yeniden bağlanmadı. Bilgisayarın ve RoamKey’in açık olduğundan emin olun
update-error-other = Beklenmeyen bir sorun oluştu. Yeniden deneyin

## Card in the main window: buttons
update-start = Güncelle
update-start-all = Tümünü güncelle
update-skip = Bu sürümü atla
update-whats-new = Yenilikler
update-details = Ayrıntılar
update-less = Daha az göster
update-page = İndirme sayfası
update-retry = Yeniden dene
update-without-failed = Önce diğerlerini güncelle
update-cancel = İptal
update-dismiss = Anladım

## Settings window, "About" group
update-auto-title = Yeni sürümleri otomatik olarak ara
update-auto-hint = Günde bir kez GitHub, Gitee ve roamkey.ai sitelerini ziyaret eder. Sizinle ilgili hiçbir bilgi gönderilmez.
update-check-title = Yeni sürüm
update-check-button = Şimdi ara
update-view = Göster
update-check-never = Henüz aranmadı
update-checking = Aranıyor…
update-up-to-date = En yeni sürümü kullanıyorsunuz
update-check-failed = Yeni sürüm aranamadı

## System notifications, once per version while the window is closed
update-notify-available = Yeni sürüm var: RoamKey { $version }. Güncellemek için RoamKey’i açın.
update-notify-on-host = Yeni sürüm var: RoamKey { $version }. “{ $name }” ana bilgisayarından güncelleyin.
