---
title: KVM software gratis yang berfungsi antara Mac dan PC Windows
description: Program gratis mana yang membagi satu keyboard dan mouse antara Mac dan PC Windows, apa yang disalin dan dienkripsi masing-masing, dan nama mana yang tidak cocok, lengkap dengan sumber.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul perbandingan ini di samping logo RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme], dan Lan Mouse[^lmreadme] gratis, open source, dan berjalan di macOS maupun Windows. ShareMouse juga punya edisi gratis untuk pasangan ini, untuk penggunaan pribadi, tanpa papan klip bersama[^smshop]. RoamKey menyalin teks biasa dan file di antara kedua komputer; penginstal Mac-nya memerlukan Apple silicon dan macOS 15 atau lebih baru. Deskflow juga berbagi papan klip dan mendukung Mac Intel[^dreadme]. Lan Mouse belum berbagi papan klip[^lmreadme].

![RoamKey: Kursor berpindah dari Mac ke komputer Windows, teks diketik di sana dengan keyboard yang sama, lalu kursor kembali](/media/mac-windows.webp)

## Program gratis untuk pasangan ini

Tabel hanya melihat hal yang penting untuk satu Mac dan satu PC Windows di meja yang sama. “Belum diverifikasi” berarti halaman yang kami baca pada 2026-12-24 tidak menjawab pertanyaan tersebut.

| Program | Arti gratis | Di Mac | Di PC | Salin dan tempel | Enkripsi |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Semuanya, berlisensi GPL-3.0-or-later, di rumah maupun di tempat kerja | macOS 15 atau lebih baru di Apple silicon; penginstal bertanda tangan dan dinotarisasi | Windows 10 64-bit atau lebih baru; penginstal bertanda tangan | Teks biasa hingga 100 MiB per salinan, dan file; tanpa gambar | Selalu aktif[^rk] |
| [Deskflow](/compare/deskflow/) | Semuanya, berlisensi GPL-2.0 dengan pengecualian OpenSSL[^dreadme] | macOS 13 ke atas di Apple silicon, macOS 12 ke atas di Intel; aplikasinya tidak dinotarisasi[^dreadme] | Windows 10 v1809 ke atas, ditambah Visual C++ Redistributable[^dreadme] | Berbagi papan klip[^dreadme]; file: Belum diverifikasi | TLS, aktif secara default[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Semuanya, berlisensi GNU GPL versi 3[^lmlicense] | Paket untuk Intel dan ARM; aplikasinya tidak dinotarisasi[^lmreadme]; versi macOS terendah: Belum diverifikasi | Penginstal, atau `winget install lan-mouse`[^lmreadme]; versi Windows terendah: Belum diverifikasi | Belum[^lmreadme] | Semua lalu lintas, dengan DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), edisi Gratis | Penggunaan pribadi, 2 komputer dengan satu layar masing-masing[^smshop] | macOS 14-15 dan 26-27[^smdl] | Windows 10 dan 11[^smdl] | Tidak ada di edisi Gratis[^smshop] | Tidak ada di edisi Gratis: enkripsi aktif setelah kata sandi ditetapkan[^smnet], dan hanya edisi berbayar yang memiliki perlindungan kata sandi[^smshop] |

Input Leap dan Barrier gratis[^illicense][^blicense] dan juga menyebut kedua sistem[^ilreadme][^breadme], tetapi keduanya tidak dikembangkan lagi: repositori Input Leap diarsipkan pada 26 Jul 2026[^ilreadme], dan catatan rilis terakhir Barrier menyebutnya tidak lagi dipelihara[^b240]. Kami tidak akan memulai penyiapan baru dengan keduanya. [Halaman mereka](/compare/input-leap-and-barrier/) membahas apa yang bisa dilakukan jika Anda sudah memakai salah satunya.

## Nama yang sering muncul, tetapi tidak cocok

Anda mungkin menemukan keempat nama ini dalam pencarian yang sama. Masing-masing punya tugasnya sendiri, tetapi tidak ada yang merupakan program gratis yang menghubungkan Mac dan PC Windows dengan mouse apa pun yang Anda miliki.

- **Mouse Without Borders** gratis[^ptlicense], tetapi persyaratan sistemnya hanya mencantumkan Windows[^ptinstall]. Untuk dua PC Windows, ini [kandidat yang baik](/compare/mouse-without-borders/).
- **Universal Control** menghubungkan Mac dan iPad[^uc]. PC Windows tidak bisa ikut serta.
- **Synergy** berjalan di kedua sistem dan bisa dicoba gratis selama 30 hari; setelah itu berbayar. Synergy 3 Lite, misalnya, berharga $49, dibayar sekali[^spurchase].
- **Logitech Flow** bekerja antara Windows dan macOS, tetapi memerlukan mouse yang mendukung Flow[^flow]. Jika Anda sudah memilikinya, lihat dulu yang itu.

## Mana yang cocok untuk kedua komputer Anda

- **Mac Apple silicon, dan Anda menyalin file di antara keduanya:** RoamKey. Ia menyalin file dan folder ke dua arah dengan salin dan tempel yang biasa. Ini baru di Windows dan perlu diuji lebih lanjut.
- **Mac Intel, atau macOS yang lebih lama dari 15:** Deskflow, mulai macOS 12 di Intel dan macOS 13 di Apple silicon[^dreadme]. RoamKey tidak punya penginstal untuk Mac ini. Lan Mouse juga punya paket untuk Mac Intel[^lmreadme].
- **Anda sering menyalin teks panjang:** Deskflow. Batas papan klipnya adalah pengaturan yang dihitung dalam megabyte[^dconfig]. RoamKey menerima teks biasa hingga 100 MiB per salinan, tetapi menyalin teks panjang masih baru di sana dan belum diuji di Windows.
- **Hanya penunjuk dan tombol yang penting:** Lan Mouse melakukannya tanpa papan klip[^lmreadme], begitu juga edisi Gratis ShareMouse, untuk penggunaan pribadi[^smshop].
- **Komputer kerja:** RoamKey, Deskflow, atau Lan Mouse. ShareMouse gratis tidak dimaksudkan untuk dipakai di perusahaan atau untuk pekerjaan yang menghasilkan uang bagi Anda[^smfreeware].

## Yang bisa diharapkan dari RoamKey di sini

RoamKey adalah program kami sendiri. Ia adalah versi modifikasi dari Mousehop, yang sendiri adalah fork dari lan-mouse[^rk]. Berikut batasannya untuk pasangan ini. Gambar dan teks berformat tidak disinkronkan. Ia tidak memperbarui dirinya sendiri: Anda mengunduh setiap versi baru. Versi 0.19.0 dari 2026-12-22 adalah rilis publik pertamanya, sehingga riwayatnya jauh lebih pendek daripada Deskflow, yang sudah ada sejak 2001[^dreadme].

Sebagai gantinya, hampir tidak ada yang perlu diatur. Anda membukanya di kedua komputer, memilih komputer yang memegang keyboard dan mouse sebagai host, lalu menyeret komputer yang lain ke susunan. Biasanya tidak ada alamat yang perlu diketik, tidak ada akun, dan tidak ada tingkat berbayar.

![RoamKey: Mengklik “Jadikan ini komputer utama”, lalu menyeret kartu dua komputer ke susunan, tempat keduanya menjadi ubin yang terhubung](/media/setup.en.webp)

[Membagi keyboard dan mouse antara Mac dan PC Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) membahas langkah-langkahnya, termasuk izin yang diminta macOS. Penginstal ada di [halaman unduhan](/download/).

[^rk]: README RoamKey untuk versi 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; enkripsi dijelaskan di panduan, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>.
[^dreadme]: Repositori Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Repositori Deskflow, dokumentasi konfigurasi, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Repositori Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Repositori Lan Mouse, file lisensi, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Situs web ShareMouse, halaman toko dengan tabel edisi, <https://www.sharemouse.com/shop/>.
[^smdl]: Situs web ShareMouse, halaman unduhan, <https://www.sharemouse.com/download/>.
[^smnet]: Dokumentasi ShareMouse, pengaturan jaringan, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Situs web ShareMouse, kebijakan freeware, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Repositori Input Leap, README dan pemberitahuan pengarsipan, <https://github.com/input-leap/input-leap>.
[^illicense]: Repositori Input Leap, file lisensi, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Repositori Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Repositori Barrier, file lisensi, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, catatan rilis v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, menginstal PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Repositori PowerToys, file lisensi, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, artikel 102459 tentang Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Situs web Synergy, halaman pembelian, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, halaman produk Flow, <https://www.logitech.com/en-us/software/flow.html>.
