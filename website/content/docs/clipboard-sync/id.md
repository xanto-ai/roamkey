---
title: Cara kerja sinkronisasi papan klip antarkomputer Anda
description: Apa yang dikirim sinkronisasi papan klip RoamKey, sakelar untuk setiap arah dan setiap komputer, cara mengecualikan pengelola kata sandi, dan batasannya.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang sinkronisasi papan klip ini, di samping logo RoamKey dengan latar gelap
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Salin teks di satu komputer dan tempel di komputer lain: RoamKey menyinkronkan papan klip ke dua arah antarkomputer yang terhubung. Yang dicakup adalah teks biasa hingga 100 MiB per salinan, dan di macOS serta Windows juga file dan folder. Koneksi baru mengaktifkannya, dan setiap arah dapat dimatikan untuk setiap pasangan komputer.

![Teks yang disalin di Mac ditempel ke jendela di komputer Windows](/media/clipboard.en.webp)

## Yang disinkronkan

- **Teks** di macOS, Windows, dan Linux. Teks dikirim begitu Anda menyalinnya.
- **File dan folder** di macOS dan Windows. File dan folder hanya dikirim saat Anda menempel; lihat [Menyalin dan menyeret file](/docs/copying-files/).

Teks papan klip juga sampai ke komputer yang tidak bersebelahan dengan komputer utama di susunan. Komputer yang masih menunggu ditambahkan tidak menerima apa pun; lihat [Menambahkan komputer](/docs/adding-a-computer/).

## Satu sakelar untuk setiap arah

Setiap arah diatur sendiri, dan kedua ujung harus mengizinkannya agar teks papan klip mengalir ke arah itu.

| Arah | Kunci di `config.toml` | Lokasi | Di jendela pengaturan |
| --- | --- | --- | --- |
| Keluar | `clipboard_send` | setiap entri `[[clients]]` | **Bagikan papan klip ke komputer itu** |
| Masuk | `clipboard_receive` | setiap entri `[authorized_fingerprints]` | **Terima papan klip dari komputer itu** |

Dengan `clipboard_send` aktif, apa yang Anda salin di komputer ini dikirim ke komputer itu. Dengan `clipboard_receive` aktif, teks papan klip dari komputer itu diterapkan ke papan klip komputer ini.

![Setiap arah papan klip punya sakelarnya sendiri: jika salah satunya dimatikan, salinan berhenti mengalir ke arah itu dan tetap sampai ke arah yang lain](/media/clipboard-direction.webp)

File memiliki sepasang sakelar sendiri, `file_send` dan `file_receive`, di dua tempat yang sama. Teks dinilai dari kunci `clipboard_*` dan file dari kunci `file_*`, jadi mematikan file tidak menghentikan sinkronisasi teks, dan sebaliknya. Kedua ujung diperiksa di setiap arah.

Pada `config.toml` yang ditulis manual, kunci papan klip yang tidak ada dianggap mati, dan kunci file yang tidak ada mengikuti kunci papan klip. Nilai bawaan koneksi baru ada di [Pengaturan berbagi bawaan](/docs/configuration/#sharing-defaults).

## Papan klip dari komputer yang dikendalikan

Komputer yang hanya dikendalikan tidak memiliki entri `[[clients]]` untuk komputer yang mengendalikannya. Komputer itu tetap dapat mengirim papan klipnya: salinannya dikirim kembali lewat koneksi masuk yang sudah ada milik pengendali. Satu komputer di tengah karena itu dapat menggerakkan yang lain, dan Anda tidak perlu mengonfigurasi setiap komputer sebagai klien dari setiap komputer lain. Kedua ujung mengizinkannya:

- **Komputer yang dikendalikan**: `clipboard_send = true` pada entri `[authorized_fingerprints]` milik pengendali (di jendela pengaturan: **Kirim balik papan klip ke komputer itu**).
- **Pengendali**: `clipboard_receive = true` pada entri `[[clients]]` komputer itu (di jendela pengaturan: **Terima papan klip dari komputer itu**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Pengendali menerapkan teks itu dan meneruskannya ke komputer lain yang menjadi mitra papan klipnya, sehingga semua komputer berakhir dengan papan klip yang sama. Salinan di komputer yang dikendalikan hanya dikirim selama pengendali terhubung. Salinan yang dibuat saat terputus tidak diantrekan.

## Mengecualikan aplikasi dari papan klip

Daftar pengecualian menandai aplikasi yang isi papan klipnya tidak boleh dikirim, seperti pengelola kata sandi, editor sensitif, atau Apple Messages. RoamKey memeriksa aplikasi yang berada di depan saat penyalinan.

Di jendela pengaturan, buka **Privasi papan klip → Kelola**. Di sana ada pemilih yang dapat dicari untuk aplikasi yang sedang berjalan di komputer ini, lengkap dengan nama dan ikon, serta daftar aplikasi yang saat ini dikecualikan, yang masing-masing dapat dihapus dengan satu klik.

![Jendela “Privasi papan klip” dengan dua aplikasi yang dikecualikan dan pemilih untuk menambahkan yang lain](/media/window-clipboard-privacy.en.webp)

Di `config.toml` daftarnya adalah `clipboard_suppress_apps`, dengan satu slot untuk setiap sistem:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Setiap komputer hanya membaca dan menulis slot sistemnya sendiri dan tidak menyentuh yang lain. Satu file konfigurasi karena itu dapat dipakai di beberapa komputer, misalnya lewat repositori dotfiles, tanpa satu komputer menulis pengenalnya ke slot yang salah.

## Pengecualian otomatis di macOS

Selain daftar Anda, RoamKey di macOS tidak menyertakan isi papan klip yang membawa tipe [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). Ini adalah konvensi komunitas yang dipakai 1Password, Bitwarden, KeePassXC, dan sebagian besar pengelola kata sandi modern, sehingga salinan dari aplikasi-aplikasi itu dikecualikan tanpa entri di daftar.

## Tiga komputer atau lebih

Setiap salinan yang dikirim RoamKey membawa sidik jari sertifikat komputer asalnya. RoamKey mengingat asal dan isi setiap salinan selama 1 detik dan tidak meneruskan salinan yang sama lagi. Dengan tiga komputer atau lebih, salinan karena itu tidak kembali ke tempat asalnya: A ke B ke C tidak kembali ke A.

## Teks panjang

Menyalin teks panjang masih baru. Sejauh ini fitur ini baru diuji di macOS, belum di Windows atau Linux.

Teks pendek dikirim bersama pengumuman penyalinannya. Teks yang lebih panjang dari beberapa kilobyte langsung diambil oleh komputer lain, lewat koneksi TCP terenkripsi yang sama dengan yang dipakai file. Ini berfungsi dengan syarat berikut:

- **Kedua komputer memerlukan versi dengan dukungan teks panjang.** Komputer dengan versi yang lebih lama tetap menerima teks pendek.
- **Port TCP harus dapat dijangkau.** Nomornya sama dengan port UDP untuk input, secara default `4252`; lihat [Firewall dan port](/docs/command-line/#firewall-and-ports).
- **Hanya sakelar papan klip yang berlaku.** Teks panjang mengikuti `clipboard_send` dan `clipboard_receive`, bukan sakelar untuk file.

Notifikasi memberi tahu Anda saat sebuah teks melebihi batas, saat komputer yang terhubung menjalankan versi yang terlalu lama untuk teks panjang, dan saat sebuah teks panjang tidak sampai. Selama transfer yang lambat berjalan, satu notifikasi menyatakan bahwa teks sedang diterima dan notifikasi berikutnya bahwa Anda sudah dapat menempelkannya. Di Windows dan Linux, notifikasi ini memerlukan proses jendela RoamKey yang sedang berjalan; jika hanya layanan latar belakang yang berjalan, notifikasi tidak ditampilkan, dan log hanya mencatat bahwa sebuah pemberitahuan tidak ditampilkan, tanpa isinya.

Di Linux, teks panjang juga memiliki beberapa batasan sendiri:

- Papan klip dibaca seluruhnya dua kali per detik selama berisi teks panjang, karena Linux tidak menyediakan cara yang ringan untuk mengetahui perubahan.
- Menyalin teks panjang yang sama lagi tidak mengirimkannya lagi. Salin sesuatu yang lain di antaranya.
- Daftar pengecualian diperiksa setelah teks dibaca, jadi jangan beralih dari aplikasi dalam daftar tepat setelah menyalin teks panjang.
- Di X11, sebagian program mungkin tidak dapat menempelkan teks yang sangat panjang. Yang menentukan adalah ukuran permintaan maksimum server X, sering kali sekitar 16 MiB.

## Batasan

- **Hanya teks dan file**, dan file hanya di macOS dan Windows. Gambar dan teks berformat (RTF, HTML) tidak disinkronkan, begitu pula papan klip yang menyimpan beberapa format sekaligus.
- **Teks hingga 100 MiB per salinan.** Teks yang lebih panjang tidak dikirim, dan sebuah notifikasi memberitahukannya. Papan klip komputer tempat Anda menyalin tidak terpengaruh.
- **Hanya UTF-8.** Urutan byte yang tidak valid ditolak.
- **Salinan yang sangat cepat dapat dianggap satu.** RoamKey mengetahui perubahan dengan memeriksa papan klip secara berkala, karena macOS tidak punya peristiwa bawaan untuk itu. Dua salinan yang dibuat berturut-turut dengan sangat cepat, dalam satu pemeriksaan, dapat digabung.
- **Koneksi dari versi sebelumnya.** Koneksi yang dibuat komputer utama secara otomatis pada versi yang belum bertanya tentang komputer baru tidak menerima teks papan klip sampai kursor pernah berpindah ke komputer itu satu kali. Lihat [Cara RoamKey mengenkripsi koneksi](/docs/encryption/#connections-from-earlier-versions).
