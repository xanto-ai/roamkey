---
title: "Mouse Without Borders dan Mac: perbandingannya dengan RoamKey"
description: Mouse Without Borders adalah bagian dari PowerToys, yang daftar persyaratannya hanya menyebut Windows. Perbandingannya dengan RoamKey di macOS, Windows, dan Linux, dengan sumber.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders adalah alat di dalam Microsoft PowerToys, sekumpulan utilitas gratis dan open source dari Microsoft[^pt]. Alat ini mengendalikan hingga empat komputer dari satu keyboard dan mouse[^mwb], dan persyaratan sistem PowerToys hanya menyebut Windows[^ptinstall]. RoamKey berjalan di macOS, Windows, dan Linux. Jika setiap komputer di meja menjalankan Windows dan jumlahnya empat atau kurang, Mouse Without Borders cocok[^mwb]. RoamKey cocok untuk meja yang juga memiliki Mac atau komputer Linux, atau lebih dari empat komputer.

![RoamKey: Kursor berpindah dari Mac ke komputer Windows, teks diketik di sana dengan keyboard yang sama, lalu kursor kembali](/media/mac-windows.webp)

## Berdampingan

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. | Gratis dan open source, sebagai bagian dari Microsoft PowerToys[^pt]. PowerToys berada di bawah MIT License[^ptlicense]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber, untuk desktop Wayland; di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | Windows 11, atau Windows 10 versi 2004 (20H1, build 19041) atau lebih baru, pada prosesor x64 atau ARM64. Daftar persyaratan hanya menyebut Windows; halaman tidak menyebut macOS atau Linux[^ptinstall]. |
| Akun atau perangkat keras khusus | Tanpa akun. Komputer utama adalah komputer yang terpasang keyboard dan mouse. Tanpa batas jumlah komputer. | Apakah akun diperlukan: Belum diverifikasi; halaman tidak menyebutnya. Dua komputer dihubungkan dengan kunci keamanan: kunci dibuat di satu komputer dan dimasukkan di komputer lain, bersama nama komputer pertama. Hingga empat komputer[^mwb]. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder berukuran berapa pun di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Papan klip dibagikan dan file ditransfer antarmesin. File disalin lewat papan klip, dengan batas 100 MB. Salin dan tempel berfungsi dengan satu file, begitu pula seret dan lepas, yang tidak berfungsi dengan file jaringan. Folder dan beberapa file harus dimasukkan ke file zip lebih dulu[^mwb]. Gambar lewat papan klip: Belum diverifikasi. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. | Belum diverifikasi. Dokumentasi menjelaskan kunci keamanan dan tidak menyatakan apakah koneksi dienkripsi[^mwb]. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan, ke posisi yang sesuai dengan letaknya di meja Anda. | Di pengaturan PowerToys. Anda memasukkan nama komputer lain dan kunci keamanan secara manual, lalu menyeret ikon perangkat ke urutannya; tata letaknya satu baris atau kisi 2 kali 2. Dapat diinstal sebagai layanan agar juga mengendalikan layar kunci dan program yang berjalan dengan hak lebih tinggi; Microsoft memperingatkan bahwa ini menambah risiko keamanan[^mwb]. Penemuan otomatis: Belum diverifikasi. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. RoamKey tidak memperbarui dirinya sendiri. | Rilis terbaru PowerToys adalah "Release v0.103.3551", dipublikasikan pada 2026-12-22[^ptlatest]. Repositori tidak diarsipkan, dan push terakhirnya berasal dari 2026-12-24[^ptrepo]. Halaman dokumentasi terakhir diperbarui pada 2026-06-13[^mwb]. |

## Kapan Mouse Without Borders adalah pilihan yang lebih baik

- **Setiap komputer menjalankan Windows.** Mouse Without Borders berasal dari Microsoft, gratis, dan merupakan bagian dari PowerToys[^pt].
- **Anda ingin mengetik di semua komputer sekaligus.** Satu pintasan mengirim input yang sama ke setiap komputer, dan pintasan lain mengunci semuanya[^mwb].
- **Anda memerlukan layar kunci atau program dengan hak lebih tinggi.** Saat diinstal sebagai layanan, Mouse Without Borders mengendalikan layar kunci dan program yang berjalan dengan hak lebih tinggi[^mwb].
- **Anda memiliki PC Windows dengan prosesor ARM64.** PowerToys mencantumkan x64 dan ARM64[^ptinstall]. Penginstal RoamKey untuk Windows adalah build x64.
- **Anda tetap dalam empat komputer dan satu file sekali waktu.** Dalam batas itu, papan klip dan satu file hingga 100 MB tercakup[^mwb].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Ada Mac atau komputer Linux di meja.** RoamKey memiliki penginstal untuk macOS dan Windows dan dibuild dari kode sumber di Linux. Satu keyboard dan mouse lalu berfungsi di ketiga sistem. Panduan [Berbagi keyboard dan mouse antara Mac dan Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) menunjukkan penyiapannya.
- **Anda memiliki lebih dari empat komputer.** RoamKey tidak membatasi jumlah komputer. Anda menempatkannya di kanvas, di sisi mana pun, dan kursor dapat melintasi beberapa komputer berturut-turut.
- **Anda menyalin folder atau banyak file.** Antara macOS dan Windows, RoamKey menyalin satu file atau banyak, dan seluruh folder, berukuran berapa pun; file dikirim saat Anda menempel. Di Windows ini baru dan perlu diuji lebih lanjut. Lihat [Menyalin file](/docs/copying-files/).
- **Anda ingin memastikan koneksi terenkripsi.** RoamKey selalu mengenkripsi input keyboard dan mouse dengan DTLS dan file dengan TLS, dan setiap komputer memiliki sertifikatnya sendiri.
- **Anda tidak ingin mengetik nama dan kunci.** Komputer utama menemukan komputer lain di jaringan lokal sendiri, dan komputer baru tidak mendapat apa pun sampai Anda menyeretnya ke susunan.

RoamKey memiliki batasan sendiri: gambar dan teks berformat tidak disinkronkan, dan menyalin file dari dan ke Windows masih baru.

## Cara beralih

Jika setiap komputer menjalankan Windows dan penyiapan saat ini memenuhi kebutuhan Anda, tidak perlu berganti. Saat Mac bergabung di meja, RoamKey dipasang di setiap komputer, termasuk PC Windows.

1. Unduh penginstal dari [halaman unduhan](/download/). Penginstal Windows tidak memerlukan hak administrator. Pada awal pertama, jika Windows Firewall belum memiliki aturan untuk RoamKey, RoamKey meminta konfirmasi administrator satu kali dan menambahkannya.
2. Klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse, lalu seret setiap komputer lainnya ke susunan. Di Mac, macOS lebih dulu meminta Anda mengizinkan Aksesibilitas dan Pengawasan Input.

![RoamKey: Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

[Memulai](/docs/getting-started/) memiliki setiap langkahnya, dan [ringkasan](/compare/software-kvm-overview/) mencantumkan program lain.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, menginstal PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositori PowerToys, file lisensi, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Antarmuka GitHub, rilis terbaru PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Antarmuka GitHub, repositori PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
