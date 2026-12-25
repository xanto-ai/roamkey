---
title: Perbandingan RoamKey dan Deskflow
description: RoamKey dan Deskflow sama-sama gratis dan open source. Halaman ini membandingkan sistem, papan klip, enkripsi, penyiapan, dan pemeliharaan, dengan sumber untuk Deskflow.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey dan Deskflow sama-sama program gratis dan open source yang membagikan satu keyboard dan mouse, dan Deskflow, seperti RoamKey, mengenkripsi koneksi secara default[^dreadme]. Perbedaan utamanya adalah jangkauan berbanding penyiapan. Deskflow mencantumkan lebih banyak sistem, termasuk FreeBSD dan Mac Intel, dan menyatakan kompatibilitas jaringan dengan Input Leap, Barrier, dan Synergy 1[^dreadme]. RoamKey menemukan komputer lain sendiri dan memiliki penginstal bertanda tangan untuk macOS dan Windows. Deskflow cocok bagi orang yang memerlukan sistem atau kompatibilitas itu. RoamKey cocok bagi orang dengan Mac, PC Windows, dan desktop Linux Wayland yang tidak ingin mengetik alamat.

![RoamKey: Kursor berpindah dari Mac ke komputer Windows, teks diketik di sana dengan keyboard yang sama, lalu kursor kembali](/media/mac-windows.webp)

## Berdampingan

| | RoamKey | Deskflow |
| --- | --- | --- |
| Harga dan lisensi | Gratis. GPL-3.0-or-later. Tanpa tingkat berbayar. | Gratis dan open source, di bawah GPL-2.0 dengan pengecualian OpenSSL[^dreadme]. |
| Sistem operasi | Penginstal untuk macOS 15 atau lebih baru di Apple silicon dan untuk Windows 10 64-bit atau lebih baru. Linux dibuild dari kode sumber: GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots. Di X11 komputer Linux dapat dikendalikan tetapi tidak dapat mengendalikan komputer lain. | Windows 10 v1809 atau lebih tinggi. macOS 13 atau lebih tinggi untuk build proyek untuk Apple silicon; macOS 12 atau lebih tinggi untuk Mac Intel atau build lokal. Linux memerlukan libei 1.3+ dan libportal 0.8+ untuk server dan klien, dan Qt 6.7+ untuk antarmuka; untuk sistem yang tidak memenuhinya, README menyarankan Flatpak. FreeBSD didukung secara resmi. Wayland didukung, dengan catatan "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| Akun atau perangkat keras khusus | Tanpa akun. Komputer utama adalah komputer yang terpasang keyboard dan mouse. | Belum diverifikasi. Halaman yang kami baca tidak menyebut akun maupun perangkat keras khusus. |
| Papan klip dan file | Teks biasa, hingga 100 MiB per salinan. File dan folder di macOS dan Windows (baru di Windows, perlu diuji lebih lanjut; belum di Linux). Gambar dan teks berformat tidak disinkronkan. | Berbagi papan klip didukung[^dreadme]. Satu pengaturan membatasi ukuran papan klip, dalam megabyte, dan pengaturan lain mematikan berbagi papan klip[^dconfig]. Catatan v1.27.0 mencantumkan dukungan papan klip untuk Wayland[^d127]. Format apa saja, seperti teks dan gambar: Belum diverifikasi. Menyalin atau menyeret file: Belum diverifikasi. |
| Enkripsi | Selalu aktif: DTLS untuk input keyboard dan mouse, TLS untuk file. Setiap komputer memiliki sertifikatnya sendiri. | Enkripsi TLS diaktifkan secara default[^dreadme]. Pengaturan `tlsEnabled` bernilai default `true`[^dconfig]. |
| Penyiapan | Buka RoamKey di setiap komputer dan klik **Jadikan ini komputer utama** di komputer dengan keyboard dan mouse. Yang lain ditemukan sendiri; seret masing-masing ke susunan. Penginstalnya bertanda tangan, dan aplikasi macOS dinotarisasi oleh Apple. | Antarmuka dan file konfigurasi teks biasa; klien diberi alamat IP atau nama host server[^dconfig]. Tanpa penemuan otomatis, dan proyek tidak berniat mengembangkannya, menurut halaman wiki yang ditandai akurat per Oktober 2024[^forks]. Dapat dijalankan dari command line tanpa antarmuka[^dwiki]. README menyatakan bahwa macOS melaporkan aplikasi tanpa tanda tangan sebagai rusak, karena proyek tidak memakai sertifikat Apple untuk notarisasi, dan bahwa Windows memerlukan Microsoft Visual C++ Redistributable yang diinstal terpisah[^dreadme]. Menyusun komputer dengan menyeret: Belum diverifikasi. |
| Pemeliharaan | Versi 0.19.2, dirilis pada 2026-12-25. Rilis publik pertama adalah 0.19.0, pada 2026-12-22. RoamKey tidak memperbarui dirinya sendiri. | Rilis terbaru v1.27.0, dipublikasikan pada 2026-10-01[^dlatest]. Build pra-rilis berkelanjutan, "Continuous v1.27.0.38", bertanggal 2026-12-23[^dreleases]. Repositori tidak diarsipkan, dan push terakhirnya berasal dari 2026-12-23[^drepo]. |

## Kapan Deskflow adalah pilihan yang lebih baik

- **Anda memerlukan sistem yang tidak dicakup RoamKey.** Deskflow menyebut Windows, macOS, Linux, dan sistem turunan BSD, mendukung FreeBSD secara resmi, dan mendukung Mac Intel mulai macOS 12[^dreadme]. RoamKey hanya memiliki penginstal untuk Mac Apple silicon dan Windows 64-bit.
- **Sebagian komputer Anda sudah menjalankan program terkait.** Deskflow sejak v1.17.0.96 kompatibel jaringan dengan Input Leap, Barrier, dan Synergy 1; Synergy 3 belum kompatibel[^dreadme]. Dengan RoamKey, setiap komputer harus menjalankan RoamKey.
- **Anda tidak ingin build dari kode sumber di Linux.** Untuk sistem Linux yang tidak memenuhi persyaratan pustakanya, README Deskflow menyarankan Flatpak[^dreadme]. RoamKey belum memiliki paket Linux.
- **Anda ingin menetapkan batas papan klip sendiri.** Deskflow memiliki pengaturan untuk batas ukuran papan klip, dihitung dalam megabyte[^dconfig]. Di RoamKey batas teks tetap 100 MiB per salinan, dan teks yang lebih panjang tidak dikirim.
- **Anda menghargai sejarah yang panjang.** Deskflow pertama kali dibuat sebagai Synergy pada 2001 oleh Chris Schoeneman[^dreadme]. Deskflow adalah proyek upstream resmi Synergy, yang mensponsorinya dengan menyumbangkan kode dan memberikan dukungan finansial[^drel].

## Kapan RoamKey adalah pilihan yang lebih baik

- **Anda tidak ingin mengetik alamat.** Di RoamKey, komputer utama menemukan komputer lain di jaringan lokal sendiri, dan komputer baru tidak mendapat apa pun sampai Anda menyeretnya ke susunan. Menurut wikinya, Deskflow tidak memiliki penemuan otomatis[^forks].
- **Anda menginginkan penginstal yang terbuka tanpa langkah tambahan.** Aplikasi RoamKey untuk macOS ditandatangani dengan Developer ID dan dinotarisasi oleh Apple, dan penginstal Windows ditandatangani dan tidak memerlukan hak administrator. Untuk Deskflow, lihat catatan tentang notarisasi dan tentang Visual C++ Redistributable di README-nya[^dreadme].
- **Desktop Linux Anda menjalankan Wayland.** RoamKey dapat mengendalikan dan dikendalikan di Wayland pada GNOME 45 atau lebih baru, KDE Plasma 6.1 atau lebih baru, dan sebagian besar compositor berbasis wlroots, dan teks papan klip berfungsi di sana. README Deskflow menyatakan bahwa Wayland didukung dan bahwa sebagian fitur mungkin tidak tersedia atau rusak di Wayland[^dreadme]. RoamKey memiliki batasannya sendiri di Linux: belum ada penyalinan file, dan baik teks panjang maupun penyusunan beberapa komputer belum diuji di sana.

![RoamKey: Jendela komputer utama dengan satu komputer yang terhubung di kanvas, dan di bawahnya kartu dua komputer baru yang menunggu ditambahkan](/media/window-allow.en.webp)

## Cara beralih

Deskflow disiapkan dengan server dan klien, dan setiap klien diberi alamat server[^dconfig]. RoamKey tidak memiliki alamat untuk dimasukkan: Anda memilih komputer utama, yaitu komputer dengan keyboard dan mouse, dan komputer itu menemukan yang lain.

1. Instal RoamKey di setiap komputer, dari [halaman unduhan](/download/) atau, di Linux, dengan [build dari kode sumber](/docs/building-from-source/).
2. Ikuti [Memulai](/docs/getting-started/): **Jadikan ini komputer utama**, lalu seret komputer lainnya masuk.

Jika sebuah komputer tidak ditemukan, RoamKey juga dapat menambahkannya lewat alamat IP; lihat [Menambahkan komputer](/docs/adding-a-computer/). Program lain ada di [ringkasan](/compare/software-kvm-overview/).

[^dreadme]: Repositori Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositori Deskflow, dokumentasi konfigurasi, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, catatan rilis v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki Deskflow, beranda, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki Deskflow, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Antarmuka GitHub, rilis terbaru Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Antarmuka GitHub, rilis Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Antarmuka GitHub, repositori Deskflow, <https://api.github.com/repos/deskflow/deskflow>.
