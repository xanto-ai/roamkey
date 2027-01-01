---
title: RoamKey’i macOS, Windows ve Linux’a kurun ve yükseltin
description: RoamKey’i macOS veya Windows yükleyicisiyle ya da Linux’ta kurun, izinleri ve güvenlik duvarını ayarlayın, oturum açılışında başlatın ve eski sürümlerden yükseltin.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Kurulum ve yükseltmeyle ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

macOS veya Windows yükleyicisini [indirme sayfasından](/download/) edinin ve çalıştırın. Linux için henüz paket yoktur; bu yüzden RoamKey’i kaynaktan derlersiniz. RoamKey kendini güncellemez: yükseltmek için her bilgisayarda RoamKey’den çıkın ve yeni sürümü eskisinin üzerine kurun. Ayarlar, bağlantılar ve yetkilendirmeler korunur.

## macOS

1. `.dmg` dosyasını indirin. Apple silicon ve macOS 15 veya üzeri gerekir. Intel işlemcili bir Mac’te [kaynaktan derleyin](/docs/building-from-source/).
2. `.dmg` dosyasını açın ve `RoamKey.app` uygulamasını `Applications` klasörüne sürükleyin.
3. Uygulamayı başlatın. Sürüm derlemeleri bir Developer ID ile imzalanır ve Apple tarafından noter onayından geçirilir (notarized); bu yüzden macOS uygulamayı, kimliği belirsiz geliştiricilerin uygulamaları için gösterdiği uyarı olmadan açar.
4. RoamKey’in ihtiyaç duyduğu sistem izinlerini verin. Erişilebilirlik izni henüz verilmemişse bir **RoamKey’i ayarla** penceresi açılır. Pencere Erişilebilirlik ve Giriş İzleme izinlerini geçerli durumlarıyla ve her biri için bir **Ayarları aç** düğmesiyle listeler; düğme Sistem Ayarları’nın ilgili bölmesine götürür. Pencere kendiliğinden yenilenir ve her şeye izin verildiğinde RoamKey kendiliğinden yeniden başlar.

![Bir Mac’te RoamKey’in istediği iki izni gösteren kurulum penceresi, “Erişilebilirlik” ve “Giriş İzleme”, ikisine de henüz izin verilmedi](/media/window-permissions.en.webp)

İzinler hakkında:

- Erişilebilirlik açıksa ama Giriş İzleme yaklaşık on saniye sonra hâlâ “İzin verilmedi” yazıyorsa pencere bir **RoamKey’i yeniden başlat** düğmesi sunar. RoamKey’in çalışması için tek başına Erişilebilirlik yeterlidir.
- Pencereyi erken kapatmakta sakınca yoktur. Sonraki açılışta yeniden denetlenir ve Erişilebilirlik hâlâ eksikse pencere yeniden gösterilir.
- Başka bir bilgisayarda kopyalanmış dosyaları Finder’da ilk kez yapıştırdığınızda macOS, RoamKey’in Finder’ı denetleyip denetleyemeyeceğini de sorar; bkz. [Dosyaları kopyalama ve sürükleme](/docs/copying-files/#copy-and-paste).
- Bir `.app` paketinden çalışmayan geliştirme derlemesi, kendiliğinden yeniden başlamak yerine çıkıp yeniden açmanızı ister.

Kurulu uygulama bir menü çubuğu uygulaması olarak çalışır ve Dock’ta görünür bir simge tutmaz. RoamKey penceresini açmak veya RoamKey’den çıkmak için menü çubuğu öğesini kullanın.

### Ekran koruyucu ve kilitli bir Mac

Bu Mac başka bir bilgisayarı denetlerken RoamKey, macOS’un boştayken ekran koruyucuyu başlatmasını veya ekranı kapatmasını engeller. Bu, imleç bu Mac’e döner dönmez sona erer.

Denetlenen bir bilgisayar uykuya geçtikten veya bağlantısı kesildikten sonra Mac yine de kilitlenirse RoamKey yakalamayı bırakır ve o bilgisayarda doğrulanmış kurtarma durumunu gösterir. Mac’e fiziksel olarak bağlı klavyeyi kullanın: Shift zararsız bir uyandırma tuşudur. Ardından durumu bekleyin ve Mac parolasını yalnızca bilgisayar hâlâ **Mac kilitli** bildiriyorken yazın. İletişim kutusunda parola alanı yoktur ve RoamKey parolayı asla okumaz veya iletmez. Durum **Mac’in durumu bilinmiyor** olursa bunun yerine monitörü Mac’e geçirin ya da Touch ID, Apple Watch veya klavye ve fare için donanım değiştiricinizi kullanın.

## Windows

1. `-setup.exe` dosyasını indirin ve çalıştırın. 64 bit Windows 10 veya üzeri gerekir, geçerli kullanıcı için `%LOCALAPPDATA%\Programs\RoamKey` dizinine kurulur ve yönetici hakkı gerektirmez.
2. RoamKey’i yükleyicinin son sayfasından veya Başlat menüsünden başlatın.

Daha yeni bir yükleyici çalıştırmak kurulu sürümün yerini alır ve önce RoamKey’i kapatır. Kaldırma ayarlarınızı korur.

**Bildirim alanı.** RoamKey penceresini kapatmak RoamKey’den çıkmaz. Pencere bildirim alanına (“sistem tepsisi”) gizlenir ve girdi paylaşımı sürer.

- RoamKey penceresini göstermek veya gizlemek için tepsi simgesine sol tıklayın.
- **RoamKey’i aç** ve **RoamKey’den çık** seçenekleri için sağ tıklayın. Girdi paylaşımını durduran tek şey o menüden çıkmaktır.
- Windows 11, yeni tepsi simgelerini varsayılan olarak taşma açılır penceresine (`^` oku) koyar. Simgenin görünür kalması için RoamKey simgesini açılır pencereden görev çubuğuna sürükleyin ya da Ayarlar → Kişiselleştirme → Görev çubuğu → Diğer sistem tepsisi simgeleri altında bulun.

**Windows Güvenlik Duvarı.** RoamKey başladığında ve güvenlik duvarında bu program için henüz bir kural yoksa bir kez yönetici onayı ister ve `roamkey.exe` için TCP ve UDP’ye izin veren bir gelen kuralı ekler. Reddederseniz RoamKey bir daha sormaz. Kuralı daha sonra eklemek için yükseltilmiş bir komut isteminden `roamkey firewall` çalıştırın; `roamkey firewall --remove` kuralı siler, `--dry-run` ise komutları yazdırır.

**Windows ile başlatma.** RoamKey, oturum açtığınızda başlamak üzere kendini kaydeder; elle ayarlanacak bir şey yoktur. Bkz. [Oturum açılışında başlatma](#launch-at-login).

## Linux

RoamKey henüz dağıtım depolarında (Arch, Fedora, nixpkgs) paketlenmedi. Kaynaktan derleyin ya da [flake README](https://github.com/xanto-ai/roamkey/blob/v0.19.5/nix/README.md) dosyasında anlatılan Nix flake’i kullanın. Adımlar [RoamKey’i kaynaktan derleyin](/docs/building-from-source/) sayfasındadır.

Derlemeden sonra aşağıdaki isteğe bağlı komutlar programı, uygulama simgesini, masaüstü girdisini ve firewalld için bir kuralı kurar. Kural yalnızca UDP’yi kapsar; uzun metin için aynı bağlantı noktası numarasına TCP üzerinden de kendiniz izin verin.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Oturum açılışında başlatma

RoamKey oturum açtığınızda arka planda başlar; bu yüzden yalnızca denetlenen bir bilgisayar, yeniden başlatmadan sonra kimse uygulamayı açmadan hazırdır. `--hidden` ile başlar: ana pencere yoktur, yalnızca menü çubuğu veya tepsi simgesi vardır. macOS’ta bir sistem izni eksikse **RoamKey’i ayarla** penceresi yine görünür.

Varsayılan olarak açıktır. Ayarlar penceresinin Genel bölümündeki **Oturum açılışında başlat** ile ya da `config.toml` içindeki `launch_at_login = false` ile kapatın. Arka plan hizmeti her başlangıçta oturum açma öğesini ayar ve geçerli program yoluyla karşılaştırır ve uygulama taşındıysa öğeyi düzeltir.

![Ayarlar penceresinin “Genel” grubu: dil, bilgisayar adı ve bağlantı noktası, sertifika parmak izi ve “Oturum açılışında başlat”](/media/window-general.en.webp)

| Sistem | Oturum açma öğesi nerede |
| --- | --- |
| macOS | `.app` paketini `/usr/bin/open -g -a <bundle> --args --hidden` ile açan LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist` |
| Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` altındaki `RoamKey` değeri; `"<path>\roamkey.exe" --hidden` çalıştırır |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (varsayılan `~/.config/autostart/`); `roamkey --hidden` çalıştırır |

Sınırlar:

- Flatpak derlemesi oturum açılışında başlamak için kendini kaydetmez; çünkü korumalı alan, yapılandırma dizinini ve program yolunu masaüstünden gizler. İstiyorsanız masaüstü ortamınızın otomatik başlatma ayarlarını kullanın.
- `config.toml` içinde `launch_at_login` değerini elle `false` yaparsanız oturum açma öğesi yalnızca RoamKey’in bir sonraki başlayışında kaldırılır. Ayarlar penceresindeki anahtar hemen geçerli olur.
- Windows’ta program yolu ASCII olmayan karakterler içeriyorsa (örneğin Çince bir kullanıcı adı) RoamKey, `reg` ve `netsh` çıktısını güvenilir biçimde okuyamaz. Bu durumda oturum açma öğesini her başlangıçta yeniden yazar ve kural var olsa bile tek seferlik güvenlik duvarı istemi yeniden görünebilir. Her şey çalışmaya devam eder.
- Bir kaynak çıkışından çalıştırılan derleme (`target` dizininin altındaki bir program yolu ya da macOS’ta bir `.app` paketinin dışındaki her yer) asla kaydedilmez.

`--hidden` her başlatmada çalışır (`roamkey --hidden`) ve `ROAMKEY_HIDDEN` ortam değişkeni de aynı etkiye sahiptir. Windows’ta tepsi simgesi oluşturulamazsa ana pencere yine de gösterilir; böylece uygulamaya erişilebilir kalır. Arka plan hizmeti bayrağı yok sayar.

## Yeni bir sürüme yükseltme

RoamKey kendini güncellemez. RoamKey’den çıkın, yeni sürümü eskisinin üzerine kurun ve aynısını diğer bilgisayarlarınızda da yapın. Tüm bilgisayarlarda aynı sürümü kullanın.

### Bağlantıların elle kurulduğu bir sürümden

Zaten sahip olduğunuz bağlantılar ve yetkilendirmeler çalışmaya devam eder ve yeniden kurulması gereken bir şey yoktur. RoamKey ekranı yapılandırmanın içeriğine göre seçer:

- Giden bağlantıları olan bir bilgisayar, yetkili gelen bilgisayarları da olsa **ana bilgisayar** olarak açılır.
- Yalnızca gelen yetkilendirmeleri olan bir bilgisayar **denetlenen** olarak açılır.
- İkisi de olmayan bir bilgisayar ana ekranda açılır.

Yetkili bir bilgisayar, bu bilgisayarın zaten ait olduğu bir ana bilgisayar sayılır: sormadan yeniden bağlanır ve diğer her ana bilgisayarın önce size sorması gerekir. Böyle bir ana bilgisayar göründüğünde, bağlandığında ve kendini ana bilgisayar olarak duyurduğunda RoamKey onu bu bilgisayarın ana bilgisayarı olarak kaydeder.

Bir ana bilgisayar artık, elle eklediğiniz bağlantılar dahil, etkin her bağlantıya etkin olarak bir bağlantı tutar. Önceden bağlantı, imleç o yana ilk kez geçtiğinde kurulurdu. Bu yüzden her kutucuk doğru bir bağlı veya çevrimdışı durumu gösterir. Ana bilgisayar olmayan bir bilgisayar eskisi gibi davranır.

Eski bir sürüme dönmek mümkündür. Eski sürüm yeni yapılandırma anahtarlarını yok sayar ve dosyayı her zamanki gibi okur, ama yapılandırmayı kaydeder kaydetmez onları siler. Sonradan yeniden yükseltirseniz rol yeniden içerikten belirlenir ve bağlantılardaki kayıtlı parmak izleri yeniden öğrenilir. Anahtarlar [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md) dosyasında anlatılır.

### Yerleşim tuvali olmayan bir sürümden

Yeniden kurulması gereken bir şey yoktur. Bir ana bilgisayar ilk kez başladığında RoamKey yerleşimi mevcut olandan oluşturur: ana bilgisayar ortada yer alır ve her bağlantı sahip olduğu yandaki (`position`) hücreye gider. İki bağlantının yanı aynıysa ikincisi kendiliğinden yerleştirilir. Yerleşim hemen kaydedilir.

Zaten var olan bağlantılar eklenmiş sayılır; bu yüzden sürüklenmeleri gerekmeden bağlanır. Dışarıda bıraktığınız ama eklemediğiniz bilgisayarlar bir kez daha sorulur; çünkü bu seçim eskiden yalnızca RoamKey çalışırken tutuluyordu.

RoamKey `position` değerini ana bilgisayarın yanındaki yan olarak yazmayı sürdürür ve ana bilgisayarın yanında olmayan bir bilgisayar için değiştirmeden bırakır. Bu yüzden tuvali olmayan bir sürüm, ana bilgisayara değen bilgisayarları yine bulundukları yanlarda bulur. Böyle bir sürüme dönmenin sonuçları şunlardır:

- Ana bilgisayara değmeyen bilgisayarlar orada yerleştirilemez. Her biri ana bilgisayara en son değdiği yanda, belki başka bir bilgisayarın üzerinde görünür ve aynı yandaki iki bilgisayardan yalnızca biri açıktır.
- `[arrangement]` tablosu ve diğer yeni anahtarlar yok sayılır ve eski sürüm yapılandırmayı kaydettiği anda kaybolur. Yeniden yükselttiğinizde yerleşim yukarıdaki gibi `position` değerinden yeniden oluşturulur; bu yüzden daha uzakta olan bilgisayarların yeniden taşınması gerekir.
- Yeni bilgisayarları **İzin ver** ve **Yoksay** ile soran ama tuvali olmayan bir sürüme dönerseniz dışarıda bıraktığınız bilgisayarlar yeniden başlatmadan sonra yeniden sorulur. Ana bilgisayar değişikliğiyle gelen ve henüz bağlanmamış bilgisayarlar orada “İzninizi bekliyor” gösterir.

## Mousehop’tan yükseltme

RoamKey ve Mousehop farklı protokol tanımlayıcıları kullanır ve birbirine bağlanamaz. Mousehop’u tüm bilgisayarlarınızda birlikte RoamKey ile değiştirin.

RoamKey ayarlarını `$XDG_CONFIG_HOME/roamkey/` dizininde tutar (Windows’ta `%LOCALAPPDATA%\RoamKey\`). Önceki sürüm olan Mousehop `mousehop` dizinini kullanıyordu. Başlarken RoamKey, iki koşul sağlanırsa Mousehop ayarlarını içe aktarır:

- RoamKey’in henüz kendi yapılandırması yoktur: `roamkey.pem` yoktur ve `config.toml` eksik veya boştur.
- Mousehop dizini vardır.

RoamKey bunun üzerine Mousehop’un `config.toml` dosyasını ve `roamkey.pem` olarak yeniden adlandırılmış sertifikasını kopyalar. Mousehop dizinine dokunulmaz. Kopyalama başarısız olursa yarım dosyalar kaldırılır ve içe aktarma bir sonraki başlangıçta yeniden denenir. `--config` verdiğinizde ya da RoamKey’in zaten bir sertifikası veya boş olmayan bir `config.toml` dosyası olduğunda hiçbir şey içe aktarılmaz.

Sertifika taşındığı için parmak izi aynı kalır; bağlantılar ve yetkilendirmeler sahip oldukları ayarları korur. Bkz. [Paylaşım varsayılanları](/docs/configuration/#sharing-defaults).
