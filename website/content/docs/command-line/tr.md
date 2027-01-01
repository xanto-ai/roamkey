---
title: RoamKey’i komut satırından veya arka plan hizmeti olarak çalıştırma
description: Pencere, komut satırı arayüzü ve arka plan modu için roamkey komutları, güvenlik duvarı bağlantı noktaları, systemd hizmeti ve günlüklerin nerede olduğu.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Komut satırıyla ilgili bu sayfanın başlığı, koyu arka planda RoamKey logosunun yanında
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

`roamkey` komutunu çalıştırmak pencereyi açar. `roamkey cli` komut satırı arayüzünün komutlarına erişim verir; `roamkey daemon` ise RoamKey’i, örneğin bir systemd hizmeti olarak, pencere olmadan arka planda çalışır durumda tutar. RoamKey günlüğünü her zaman bir dosyaya yazar; bu yüzden bir terminal olmadan başlatılsa bile bir kayıt bulunur.

## Pencereyi açma

Varsayılan olarak `roamkey` komutunu çalıştırdığınızda GTK arayüzü açılır. Buradan sonraki adımlar [RoamKey nasıl kurulur](/docs/getting-started/) sayfasındadır: RoamKey’i her bilgisayarda açın, klavye ve farenin bağlı olduğu bilgisayarda **Bunu ana bilgisayar yap** düğmesine basın ve tanıdığınız her bilgisayarı **Eklenmeyi bekleyen bilgisayarlar** bölümünden yerleşime sürükleyin.

Bulma bir bilgisayarı bulamazsa onu **Ayarlar**’dan IP adresiyle ekleyin; bkz. [Bilgisayar ekleyin](/docs/adding-a-computer/#add-a-computer-by-ip-address). Yetkili parmak izleri yapılandırma dosyasında tutulabilir; bkz. [Yapılandırma dosyası](/docs/configuration/).

Ana pencere olmadan başlatmak için `roamkey --hidden` komutunu çalıştırın; bkz. [Oturum açılışında başlatma](/docs/installation/#launch-at-login).

## Komut satırı arayüzü

Komut satırı arayüzüne ulaşmak için `cli` bağımsız değişkenini verin. Kullanılabilir komutları listelemek için:

```sh
roamkey cli help
```

![Bir terminale yazılan üç komut: roamkey cli help, roamkey firewall ve roamkey daemon](/media/terminal-commands.webp)

Belirli bir komutun nasıl kullanılacağı hakkında bilgi için:

```sh
roamkey cli <cmd> help
```

Yeni bir bilgisayarı ekleme veya dışarıda bırakma için komut satırında bir karşılık yoktur; bu, ana bilgisayar penceresinde yapılır.

Bilinen bir sınır: Windows’ta `roamkey cli` ile gönderilen bir komut kaybolabilir.

## Arka plan modu

RoamKey, arka planda çalışır durumda tutmak için, örneğin bir systemd hizmetinde, arka plan modunda başlatılabilir. `daemon` alt komutunu kullanın:

```sh
roamkey daemon
```

## Windows’ta

`roamkey.exe` bir GUI uygulamasıdır; bu yüzden terminale yalnızca ona yapacak bir iş verdiğinizde yazar: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Bir komut isteminde yazılan sade bir `roamkey.exe` sessiz ve ayrık kalır; bu yüzden o terminali kapatmak uygulamayı da kapatmaz. Bir GUI başlatmasının yine de terminale günlük yazmasını sağlamak için `ROAMKEY_LOG_LEVEL` değişkenini (örneğin `debug` olarak) ayarlayın.

Her Windows GUI programında olduğu gibi komut istemi hemen döner ve komutun bitmesini beklemez.

Yalnızca `roamkey daemon` çalışırken Windows bildirimleri gösterilmez; çünkü bunlar RoamKey uygulamasının tepsi balonlarıdır.

## Güvenlik duvarı ve bağlantı noktaları

Bir bilgisayar hâlâ görünmüyorsa UDP `4252` numaralı bağlantı noktasının (veya seçtiğiniz bağlantı noktasının) güvenlik duvarınızda açık olduğundan emin olun. Bilgisayarlar arasında dosya ve uzun metin kopyalamak için aynı bağlantı noktası numarasının TCP için de açık olması gerekir. Otomatik bulma ayrıca çoklu yayının (mDNS) yerel ağdan geçmesini gerektirir.

Windows’ta RoamKey güvenlik duvarı kuralını kendisi ekler; bkz. [RoamKey’i kurun](/docs/installation/#windows). Linux’ta `sudo roamkey firewall` komutunu çalıştırın. ufw veya firewalld varsa kuralı kendisi ekler; nftables veya iptables varsa yalnızca komutu yazdırır ve onu siz çalıştırırsınız. Yalnızca UDP’yi açar. Uzun metin için aynı bağlantı noktası numarasına TCP üzerinden de kendiniz izin verin.

## Systemd hizmeti

RoamKey’i grafik oturumuyla birlikte kendiliğinden başlatmak için kaynaktaki [systemd hizmet dosyasını](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) kullanın. Dosyayı `~/.config/systemd/user/` dizinine kopyalayın ve hizmeti etkinleştirin:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Dosyadaki `ExecStart=/usr/bin/roamkey daemon` satırının gerçek `roamkey` ikili dosyasını gösterdiğinden emin olun. İkili dosya `/usr/bin` altında değilse, örneğin elle kurduysanız, değiştirin.

Linux tepsisinden **RoamKey’den çık** seçeneğini seçmek, çalışan kullanıcı hizmetini devre dışı bırakmadan durdurur. Bu yüzden etkinleştirilmiş bir hizmet, sonraki grafik oturumuyla kendiliğinden yeniden başlar.

## Günlükler

RoamKey günlüğünü stderr’e olduğu gibi her zaman bir dosyaya da yazar. Uygulama Dock’tan, Finder’dan, bir oturum açma öğesinden veya Başlat menüsünden başlatıldığında, yani stderr atıldığında bile incelenecek bir kayıt vardır.

| Sistem | Dizin |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (varsayılan `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Arka plan hizmeti `roamkey.log`, pencere ise `roamkey-gui.log` dosyasını yazar. Her dosya 20 MiB’ta döner ve üç eski nesli tutar (`roamkey.log.1` en yenisidir); bu yüzden günlükler toplamda yaklaşık 160 MiB’tan fazlasını asla kullanmaz. Çökmeler aynı dizindeki `panic.log` dosyasına gider; Windows’ta bu `%LOCALAPPDATA%\RoamKey\logs\panic.log` dosyasıdır.

İki ortam değişkeni bunu değiştirir:

- `ROAMKEY_LOG_LEVEL`, süzgeci `env_logger` söz diziminde ayarlar. Varsayılan `info` değeridir; bir kenardan geçmeyi ve devretmeyi işleyen kod için (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`) ayrıca `debug` eklenir.
- `ROAMKEY_LOG_FILE=0` dosyayı kapatır ve yalnızca stderr’e günlük yazar.
