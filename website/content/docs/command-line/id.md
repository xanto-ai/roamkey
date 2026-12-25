---
title: Menjalankan RoamKey dari command line atau sebagai layanan latar belakang
description: Perintah roamkey untuk jendela, antarmuka command line, dan mode daemon, port firewall, layanan systemd, serta lokasi log.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang command line ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Menjalankan `roamkey` membuka jendela. `roamkey cli` memberi akses ke perintah antarmuka command line, dan `roamkey daemon` menjaga RoamKey tetap berjalan di latar belakang tanpa jendela, misalnya sebagai layanan systemd. RoamKey selalu menulis lognya ke file, sehingga ada catatan meskipun dimulai tanpa terminal.

## Membuka jendela

Secara default, frontend GTK terbuka saat Anda menjalankan `roamkey`. Langkah selanjutnya ada di [Cara menyiapkan RoamKey](/docs/getting-started/): buka RoamKey di setiap komputer, tekan **Jadikan ini komputer utama** di komputer yang memiliki keyboard dan mouse, lalu seret setiap komputer yang Anda kenali dari bagian **Komputer yang menunggu ditambahkan** ke susunan.

Jika penemuan otomatis tidak dapat menemukan komputer, tambahkan lewat alamat IP di **Pengaturan**; lihat [Menambahkan komputer](/docs/adding-a-computer/#add-a-computer-by-ip-address). Sidik jari yang diotorisasi dapat disimpan di file konfigurasi; lihat [File konfigurasi](/docs/configuration/).

Untuk memulai tanpa jendela utama, jalankan `roamkey --hidden`; lihat [Buka saat login](/docs/installation/#launch-at-login).

## Antarmuka command line

Berikan `cli` sebagai argumen untuk mengakses antarmuka command line. Untuk menampilkan daftar perintah yang tersedia:

```sh
roamkey cli help
```

![Tiga perintah yang diketik di terminal: roamkey cli help, roamkey firewall, dan roamkey daemon](/media/terminal-commands.webp)

Untuk informasi cara memakai perintah tertentu:

```sh
roamkey cli <cmd> help
```

Tidak ada padanan untuk menambahkan atau menolak komputer baru di command line; itu dilakukan di jendela komputer utama.

Batasan yang diketahui: di Windows, perintah yang dikirim dengan `roamkey cli` dapat hilang.

## Mode daemon

RoamKey dapat dijalankan dalam mode daemon agar tetap berjalan di latar belakang, misalnya dalam layanan systemd. Gunakan subperintah `daemon`:

```sh
roamkey daemon
```

## Di Windows

`roamkey.exe` adalah aplikasi GUI, jadi ia hanya mencetak ke terminal saat Anda memberinya tugas: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. `roamkey.exe` biasa yang diketik di prompt tetap diam dan terlepas, jadi menutup terminal itu tidak membawa aplikasinya ikut tertutup. Setel `ROAMKEY_LOG_LEVEL` (misalnya ke `debug`) agar peluncuran GUI tetap mencatat log ke terminal.

Seperti program GUI Windows lainnya, prompt langsung kembali dan tidak menunggu perintah selesai.

Jika hanya `roamkey daemon` yang berjalan, notifikasi Windows tidak ditampilkan, karena notifikasi itu adalah balon baki dari aplikasi RoamKey.

## Firewall dan port

Jika sebuah komputer masih tidak muncul, pastikan port UDP `4252` (atau port yang Anda pilih) terbuka di firewall Anda. Menyalin file dan teks panjang antarkomputer juga memerlukan nomor port yang sama terbuka untuk TCP. Penemuan otomatis juga memerlukan multicast (mDNS) dapat lewat di jaringan lokal.

Di Windows, RoamKey menambahkan aturan firewall sendiri; lihat [Instal RoamKey](/docs/installation/#windows). Di Linux, jalankan `sudo roamkey firewall`. Dengan ufw atau firewalld, perintah itu menambahkan aturannya sendiri; dengan nftables atau iptables, perintah itu hanya mencetak perintahnya, dan Anda menjalankannya sendiri. Perintah itu hanya membuka UDP. Untuk teks panjang, izinkan juga nomor port yang sama lewat TCP secara manual.

## Layanan systemd

Untuk memulai RoamKey secara otomatis bersama sesi grafis, gunakan [file layanan systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.2/service/roamkey.service) dari kode sumber. Salin file ke `~/.config/systemd/user/` lalu aktifkan layanannya:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Pastikan `ExecStart=/usr/bin/roamkey daemon` di file itu menunjuk ke binary `roamkey` yang sebenarnya. Ubah jika binary tidak berada di `/usr/bin`, misalnya saat Anda menginstalnya secara manual.

Memilih **Tutup RoamKey** dari baki Linux menghentikan layanan pengguna yang sedang berjalan tanpa menonaktifkannya. Layanan yang diaktifkan karena itu dimulai lagi secara otomatis pada sesi grafis berikutnya.

## Log

RoamKey selalu menulis lognya ke file serta ke stderr. Ada catatan yang dapat diperiksa meskipun aplikasi dimulai dari Dock, Finder, item login, atau menu Start, tempat stderr dibuang.

| Sistem | Direktori |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (default `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Layanan latar belakang menulis `roamkey.log` dan jendela menulis `roamkey-gui.log`. Setiap file dirotasi pada 20 MiB dan menyimpan tiga generasi lama (`roamkey.log.1` yang terbaru), sehingga log tidak pernah memakai lebih dari sekitar 160 MiB secara total. Crash dicatat ke `panic.log` di direktori yang sama; di Windows itu adalah `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Dua variabel lingkungan mengubah hal ini:

- `ROAMKEY_LOG_LEVEL` menetapkan filter, dalam sintaks `env_logger`. Defaultnya adalah `info`, ditambah `debug` untuk kode yang menangani penyeberangan tepi dan serah terima (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` mematikan file dan hanya mencatat log ke stderr.
