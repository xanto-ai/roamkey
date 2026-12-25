---
title: Instal RoamKey di macOS, Windows, dan Linux, lalu perbarui
description: Instal RoamKey dengan penginstal macOS atau Windows atau di Linux, atur izin dan firewall, mulai saat login, dan perbarui dari versi lama.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: Judul halaman tentang instalasi dan pembaruan ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Dapatkan penginstal untuk macOS atau Windows dari [halaman unduhan](/download/) lalu jalankan. Di Linux belum ada paket, jadi Anda membuild RoamKey dari kode sumber. RoamKey tidak memperbarui dirinya sendiri: untuk memperbarui, tutup RoamKey dan instal versi baru di atas versi lama, di setiap komputer. Pengaturan, koneksi, dan otorisasi tetap tersimpan.

## macOS

1. Unduh file `.dmg`. Memerlukan Apple silicon dan macOS 15 atau lebih baru. Di Mac Intel, [build dari kode sumber](/docs/building-from-source/).
2. Buka `.dmg` lalu seret `RoamKey.app` ke `Applications`.
3. Jalankan aplikasinya. Build rilis ditandatangani dengan Developer ID dan dinotarisasi oleh Apple, jadi macOS membuka aplikasi tanpa peringatan yang ditampilkannya untuk aplikasi dari pengembang yang tidak dikenal.
4. Berikan izin sistem yang dibutuhkan RoamKey. Jika Aksesibilitas belum diizinkan, jendela **Siapkan RoamKey** terbuka. Jendela itu mencantumkan Aksesibilitas dan Pengawasan Input beserta statusnya saat ini dan tombol **Buka Pengaturan Sistem** untuk masing-masing, yang membuka panel terkait di Pengaturan Sistem. Jendela diperbarui sendiri, dan setelah semuanya diizinkan, RoamKey memulai ulang secara otomatis.

![Jendela penyiapan di Mac dengan dua izin yang diminta RoamKey, “Aksesibilitas” dan “Pengawasan Input”, keduanya belum diizinkan](/media/window-permissions.en.webp)

Tentang izin:

- Jika Aksesibilitas aktif tetapi Pengawasan Input masih tertulis "Tidak diizinkan" setelah sekitar sepuluh detik, jendela menawarkan tombol **Mulai ulang RoamKey**. Aksesibilitas saja sudah cukup agar RoamKey berfungsi.
- Menutup jendela lebih awal tidak masalah. Peluncuran berikutnya memeriksa lagi dan menampilkan jendela lagi selama Aksesibilitas masih belum ada.
- Saat pertama kali Anda menempelkan di Finder file yang disalin di komputer lain, macOS juga menanyakan apakah RoamKey boleh mengendalikan Finder; lihat [Menyalin dan menyeret file](/docs/copying-files/#copy-and-paste).
- Build pengembangan, yang tidak berjalan dari bundel `.app`, meminta Anda menutup dan membukanya kembali, bukan memulai ulang sendiri.

Aplikasi yang terinstal berjalan sebagai aplikasi bilah menu dan tidak menampilkan ikon di Dock. Gunakan item bilah menu untuk membuka jendela RoamKey atau menutup RoamKey.

### Screen saver dan Mac yang terkunci

Selama Mac ini mengendalikan komputer lain, RoamKey mencegah macOS menjalankan screen saver saat tidak aktif atau mematikan layar. Ini berakhir begitu kursor kembali ke Mac ini.

Jika Mac tetap terkunci setelah komputer yang dikendalikan masuk mode tidur atau terputus, RoamKey melepaskan penangkapan dan menampilkan status pemulihan yang telah dikonfirmasi pada komputer itu. Gunakan keyboard yang terpasang langsung pada Mac: Shift adalah tombol pembangun yang tidak berbahaya. Lalu tunggu statusnya, dan ketik kata sandi Mac hanya selama komputer itu masih melaporkan **terkunci**. Dialog tidak memiliki kolom kata sandi, dan RoamKey tidak pernah membaca atau mengirim kata sandi. Jika status menjadi **tidak tersedia**, alihkan monitor ke Mac, atau gunakan Touch ID, Apple Watch, atau sakelar input perangkat keras Anda.

## Windows

1. Unduh `-setup.exe` lalu jalankan. Memerlukan Windows 10 64-bit atau lebih baru, diinstal untuk pengguna saat ini ke `%LOCALAPPDATA%\Programs\RoamKey`, dan tidak memerlukan hak administrator.
2. Mulai RoamKey dari halaman terakhir penginstal atau dari menu Start.

Menjalankan penginstal yang lebih baru menggantikan versi yang terinstal dan menutup RoamKey terlebih dahulu. Mencopot instalasi tidak menghapus pengaturan Anda.

**Area notifikasi.** Menutup jendela RoamKey tidak menutup RoamKey. RoamKey bersembunyi ke area notifikasi ("system tray") dan terus berbagi input.

- Klik kiri ikon baki untuk menampilkan atau menyembunyikan jendela RoamKey.
- Klik kanan untuk **Buka RoamKey** dan **Tutup RoamKey**. Menutup dari menu itu adalah satu-satunya yang menghentikan berbagi input.
- Windows 11 secara default menaruh ikon baki baru ke flyout luapan (tanda `^`). Seret ikon RoamKey keluar dari flyout ke taskbar agar tetap terlihat, atau temukan di Settings → Personalization → Taskbar → Other system tray icons.

**Windows Firewall.** Saat RoamKey dimulai dan firewall belum memiliki aturan untuk program ini, RoamKey meminta konfirmasi administrator satu kali dan menambahkan aturan masuk yang mengizinkan `roamkey.exe` untuk TCP dan UDP. Jika Anda menolak, RoamKey tidak bertanya lagi. Jalankan `roamkey firewall` dari prompt dengan hak lebih tinggi untuk menambahkan aturan itu nanti; `roamkey firewall --remove` menghapusnya, dan `--dry-run` mencetak perintahnya.

**Mulai bersama Windows.** RoamKey mendaftarkan dirinya untuk dimulai saat Anda login; tidak ada yang perlu diatur manual. Lihat [Buka saat login](#launch-at-login).

## Linux

RoamKey belum dikemas di repositori distribusi (Arch, Fedora, nixpkgs). Build dari kode sumber, atau gunakan flake Nix, yang dijelaskan di [README flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). Langkahnya ada di [Build RoamKey dari kode sumber](/docs/building-from-source/).

Setelah build, perintah opsional di bawah ini menginstal program, ikon aplikasi, entri desktop, dan aturan untuk firewalld. Aturan itu hanya mencakup UDP; untuk teks panjang, izinkan juga nomor port yang sama lewat TCP secara manual.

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

## Buka saat login

RoamKey dimulai di latar belakang saat Anda login, jadi komputer yang hanya dikendalikan siap setelah reboot tanpa ada yang membuka aplikasi. RoamKey dimulai dengan `--hidden`: tanpa jendela utama, hanya ikon bilah menu atau baki. Di macOS, jendela **Siapkan RoamKey** tetap muncul jika ada izin sistem yang belum diberikan.

Fitur ini aktif secara default. Matikan dengan **Buka saat login** di bagian Umum pada jendela pengaturan, atau dengan `launch_at_login = false` di `config.toml`. Pada setiap awal, layanan latar belakang membandingkan item login dengan pengaturan dan path program saat ini, lalu memperbaiki item jika aplikasi dipindahkan.

![Grup “Umum” di jendela Pengaturan: bahasa, nama host dan port, sidik jari sertifikat, serta “Buka saat login”](/media/window-general.en.webp)

| Sistem | Lokasi item login |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, yang membuka bundel `.app` dengan `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Nilai `RoamKey` di bawah `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, menjalankan `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (default `~/.config/autostart/`), menjalankan `roamkey --hidden` |

Batasan:

- Build Flatpak tidak mendaftarkan dirinya untuk dimulai saat login, karena sandbox menyembunyikan direktori konfigurasi dan path programnya dari desktop. Gunakan pengaturan autostart lingkungan desktop Anda jika Anda menginginkannya.
- Jika Anda menyetel `launch_at_login` ke `false` di `config.toml` secara manual, item login baru dihapus saat RoamKey dimulai berikutnya. Sakelar di jendela pengaturan berlaku seketika.
- Di Windows, jika path program mengandung karakter non-ASCII (misalnya nama pengguna dalam bahasa Mandarin), RoamKey tidak dapat membaca keluaran `reg` dan `netsh` dengan andal. RoamKey lalu menulis ulang item login pada setiap awal, dan permintaan firewall satu kali dapat muncul lagi meskipun aturannya sudah ada. Semuanya tetap berfungsi.
- Build yang dijalankan dari checkout kode sumber (path program di bawah direktori `target`, atau di macOS di mana pun di luar bundel `.app`) tidak pernah didaftarkan.

`--hidden` berfungsi pada setiap peluncuran (`roamkey --hidden`), dan variabel lingkungan `ROAMKEY_HIDDEN` memiliki efek yang sama. Di Windows, jika ikon baki tidak dapat dibuat, jendela utama tetap ditampilkan, sehingga aplikasi tetap dapat dijangkau. Layanan latar belakang mengabaikan flag ini.

## Memperbarui ke versi baru

RoamKey tidak memperbarui dirinya sendiri. Tutup RoamKey, instal versi baru di atas versi lama, dan lakukan hal yang sama di komputer Anda yang lain. Gunakan versi yang sama di semua komputer.

### Dari versi dengan koneksi yang diatur manual

Koneksi dan otorisasi yang sudah Anda miliki tetap berfungsi, dan tidak ada yang perlu diatur ulang. RoamKey memilih layar berdasarkan isi konfigurasi:

- Komputer dengan koneksi keluar terbuka sebagai **komputer utama**, meskipun juga memiliki komputer masuk yang diotorisasi.
- Komputer yang hanya memiliki otorisasi masuk terbuka sebagai **dikendalikan**.
- Komputer yang tidak memiliki keduanya terbuka di layar utama.

Komputer yang diotorisasi dianggap sebagai komputer utama yang sudah menjadi tempat komputer ini bergabung: komputer itu tersambung kembali tanpa bertanya, dan komputer utama lain harus bertanya kepada Anda lebih dulu. Saat komputer utama seperti itu muncul, terhubung, dan mengumumkan dirinya sebagai komputer utama, RoamKey mencatatnya sebagai komputer utama komputer ini.

Komputer utama kini secara aktif menjaga koneksi ke setiap koneksi yang diaktifkan, termasuk yang Anda tambahkan secara manual. Sebelumnya, koneksi dibuat saat kursor pertama kali berpindah ke sisi itu. Setiap ubin karena itu menampilkan status terhubung atau offline yang akurat. Komputer yang bukan komputer utama berperilaku seperti sebelumnya.

Kembali ke versi lama dimungkinkan. Versi lama mengabaikan kunci konfigurasi yang baru dan membaca file seperti biasa, tetapi begitu menyimpan konfigurasi, kunci itu dibuang. Jika Anda memperbarui lagi setelahnya, peran dihitung ulang dari isinya, dan sidik jari yang tercatat pada koneksi dipelajari lagi. Kunci-kuncinya dijelaskan di [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Dari versi tanpa kanvas susunan

Tidak ada yang perlu diatur ulang. Saat komputer utama pertama kali dimulai, RoamKey membangun susunan dari yang ada: komputer utama berada di tengah, dan setiap koneksi menuju sel di sisi yang dimilikinya (`position`). Jika dua koneksi memiliki sisi yang sama, yang kedua ditempatkan secara otomatis. Susunan langsung disimpan.

Koneksi yang sudah ada dianggap sudah ditambahkan, jadi terhubung tanpa diseret masuk. Komputer yang sebelumnya Anda tolak dan belum Anda tambahkan ditanyakan lagi satu kali, karena pilihan itu dulu hanya disimpan selama RoamKey berjalan.

RoamKey terus menulis `position` sebagai sisi di sebelah komputer utama, dan membiarkannya tidak berubah untuk komputer yang tidak bersebelahan dengan komputer utama. Versi tanpa kanvas karena itu tetap menemukan komputer yang menyentuh komputer utama di sisi tempat komputer itu berada. Kembali ke versi seperti itu memiliki konsekuensi berikut:

- Komputer yang tidak menyentuh komputer utama tidak dapat ditempatkan di sana. Masing-masing muncul di sisi tempat terakhir kali menyentuh komputer utama, mungkin di atas komputer lain, dan hanya satu dari dua komputer di sisi yang sama yang diaktifkan.
- Tabel `[arrangement]` dan kunci baru lainnya diabaikan, dan hilang begitu versi lama menyimpan konfigurasi. Saat Anda memperbarui lagi, susunan dibangun ulang dari `position` seperti di atas, jadi komputer yang lebih jauh harus dipindahkan lagi.
- Jika Anda kembali ke versi yang bertanya tentang komputer baru dengan **Izinkan** dan **Abaikan** tetapi belum memiliki kanvas, komputer yang Anda tolak ditanyakan lagi setelah dimulai ulang. Komputer yang ikut dalam pergantian komputer utama dan belum terhubung menampilkan "Menunggu izin Anda" di sana.

## Memperbarui dari Mousehop

RoamKey dan Mousehop memakai pengenal protokol yang berbeda dan tidak dapat saling terhubung. Ganti Mousehop dengan RoamKey di semua komputer Anda sekaligus.

RoamKey menyimpan pengaturannya di `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` di Windows). Mousehop, rilis sebelumnya, memakai direktori `mousehop`. Saat dimulai, RoamKey mengimpor pengaturan Mousehop jika dua syarat terpenuhi:

- RoamKey belum memiliki konfigurasi sendiri: tidak ada `roamkey.pem`, dan `config.toml` tidak ada atau kosong.
- Direktori Mousehop ada.

RoamKey lalu menyalin `config.toml` Mousehop dan sertifikatnya, yang diganti namanya menjadi `roamkey.pem`. Direktori Mousehop dibiarkan apa adanya. Jika penyalinan gagal, file sebagian dihapus dan impor dicoba lagi saat dimulai berikutnya. Tidak ada yang diimpor jika Anda memberikan `--config`, atau jika RoamKey sudah memiliki sertifikat atau `config.toml` yang tidak kosong.

Karena sertifikat dibawa serta, sidik jari tetap sama, dan koneksi serta otorisasi mempertahankan pengaturan yang dimilikinya. Lihat [Pengaturan berbagi bawaan](/docs/configuration/#sharing-defaults).
