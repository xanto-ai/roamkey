---
title: KVM perangkat lunak mana yang berfungsi di Wayland?
description: Perbandingan terbaru RoamKey, Deskflow, Lan Mouse, Input Leap, dan Barrier di Wayland, termasuk kebutuhan compositor dan batasannya.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey menampilkan komputer Linux, macOS, dan Windows yang ditata mengelilingi host
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland adalah keluarga sesi compositor, jadi “mendukung Wayland” tidak menjamin hasil yang sama di setiap desktop. Panduan publik RoamKey 0.19.2 menyebut GNOME 45 atau yang lebih baru, KDE Plasma 6.1 atau yang lebih baru, serta sebagian besar compositor wlroots, termasuk Sway 1.8 atau yang lebih baru, Hyprland, dan Wayfire. Panduan itu juga mencatat batasan untuk X11, Sway, dan Wayfire[^rk].

![RoamKey menampilkan Linux Desk di atas host Studio Mac, dengan komputer Windows di kiri dan kanan serta Mac mini di bawah](/media/window-cross.en.webp)

## Perbandingan saat ini

Tabel ini mencatat apa yang dinyatakan halaman resmi setiap proyek pada 2027-01-01. “Belum diverifikasi” berarti halaman yang kami periksa tidak memberikan pernyataan yang jelas tentang kolom tersebut. Ini tidak berarti fitur itu tidak dapat berfungsi.

| Program | Input Wayland | Syarat atau batasan | Clipboard di Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Ya | GNOME 45+, KDE Plasma 6.1+, dan sebagian besar compositor wlroots, termasuk Sway 1.8+, Hyprland, dan Wayfire. X11 hanya menerima input. Sway dan beberapa sesi wlroots dapat kehilangan peristiwa tombol pengubah; Wayfire memerlukan versi terbaru dan `shortcuts-inhibit`. | Belum diverifikasi |
| Deskflow[^deskflow] | Ya | README-nya menyatakan bahwa `libei` dan `libportal` mengaktifkan Wayland. Paket Linux memerlukan `libei` 1.3+ dan `libportal` 0.8+; beberapa fitur mungkin tidak tersedia atau bermasalah. | Belum diverifikasi |
| Lan Mouse[^lan] | Ya | Matriksnya mencantumkan backend wlroots, KDE, dan GNOME. X11 hanya menerima input. Wayfire memerlukan versi terbaru dan `shortcuts-inhibit`; sesi wlroots tanpa backend yang diperlukan dapat kehilangan peristiwa tombol pengubah. | Belum diverifikasi |
| Input Leap[^input] | Ditambahkan pada v3.0.0 | Catatan rilis menyatakan dukungan Wayland ditambahkan dan memperingatkan bahwa XWayland tidak akan berfungsi dengan baik. Repositorinya diarsipkan[^inputarchive]. | Belum diverifikasi |
| Barrier[^barrier] | Belum diverifikasi | README-nya menggambarkan Wayland sebagai minat untuk masa depan dan menyatakan bahwa hingga akhir 2021 belum ada tanggal penyelesaian yang diperkirakan. | Belum diverifikasi |

## Arti dukungan Wayland RoamKey

RoamKey dapat menerima input di X11, tetapi panduan publik tidak menggambarkan X11 sebagai sesi pengirim. Untuk desktop Wayland, panduan tersebut mencantumkan GNOME 45+, KDE Plasma 6.1+, dan sebagian besar compositor wlroots sebagai yang didukung. Sesi Sway atau wlroots lain tanpa dukungan `libei` yang diperlukan di sisi penerima dapat kehilangan peristiwa Control, Shift, Alt, atau Super ketika perangkat pengirim tidak menggunakan backend `layer-shell`. Wayfire memerlukan versi terbaru dan plugin `shortcuts-inhibit` dalam konfigurasinya[^rk].

Panduan yang sama menyatakan bahwa kanvas, perpindahan melintasi beberapa komputer, dan ubin wallpaper belum diuji di Linux. Anggap bagian-bagian itu sebagai hal yang perlu Anda periksa di desktop sendiri, walaupun penerusan pointer dan keyboard berfungsi. Perilaku clipboard secara khusus di Wayland juga **Belum diverifikasi** dalam perbandingan ini.

![Laptop Mac, layar Windows, dan terminal Linux dikendalikan oleh satu keyboard dan mouse](/media/three-systems.webp)

## Perbedaan pilihan lain

- **Deskflow** mendokumentasikan dukungan Wayland melalui `libei` dan `libportal`, serta menyebutkan versi pustaka Linux tersebut. README-nya juga memperingatkan bahwa beberapa fitur Wayland mungkin tidak tersedia atau bermasalah[^deskflow].
- **Lan Mouse** menerbitkan matriks backend. Matriks itu mencantumkan input capture wlroots, `libei` untuk GNOME dan KDE, serta portal remote-desktop untuk emulasi input. Backend X11-nya ditandai hanya menerima input, dan panduan Wayfire-nya menyertakan `shortcuts-inhibit`[^lan].
- **Input Leap** mengumumkan dukungan Wayland pada v3.0.0, dengan peringatan XWayland. Repositorinya kini diarsipkan, jadi periksa rilis yang akan Anda pasang dan jangan menganggap perbaikan berikutnya akan datang[^input][^inputarchive].
- **Barrier** masih menggambarkan Wayland sebagai pekerjaan masa depan dalam README-nya. Halamannya tidak memberikan daftar compositor yang didukung saat ini, jadi perbandingan ini menandai input Wayland-nya sebagai **Belum diverifikasi**[^barrier].

## Mana yang sebaiknya dicoba lebih dulu?

- Jika desktop Anda adalah GNOME 45+, KDE Plasma 6.1+, atau compositor wlroots yang tercantum, bandingkan batasan RoamKey dengan matriks backend Lan Mouse. Kedua proyek mendokumentasikan jalur Wayland dan syarat khusus compositor[^rk][^lan].
- Jika Anda menginginkan penyiapan yang berpusat pada `libei` dan `libportal`, Deskflow mendokumentasikan dependensi tersebut serta masalah Wayland yang diketahuinya[^deskflow].
- Jika Anda sudah memiliki build Input Leap v3.0.0, catatan rilisnya mencakup Wayland dengan peringatan XWayland. Repositori yang diarsipkan menjadi alasan untuk memeriksa build yang tepat, bukan menganggap pemeliharaan berlanjut[^input][^inputarchive].
- Jika Wayland adalah persyaratan, README Barrier sendiri tidak menyediakan jalur yang didukung untuk diandalkan saat ini[^barrier].

Tidak ada program dalam tabel ini yang membawa tampilan komputer lain. Program-program tersebut berbagi input melalui jaringan, sehingga compositor dan izin input capture di setiap komputer tetap menentukan apa yang berfungsi. Untuk RoamKey, pasang versi publik yang sama di setiap komputer dan mulai dari [panduan Linux](/guides/roamkey-on-linux/). [Perbandingan Mac dan Windows](/compare/free-software-kvm-for-mac-and-windows/) membahas pasangan sistem yang berbeda.

[^rk]: Panduan publik RoamKey untuk versi 0.19.2, dukungan OS dan batasan, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: README Deskflow, FAQ Wayland dan kebutuhan Linux, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: README Lan Mouse, dukungan OS dan matriks backend terperinci, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Catatan rilis Input Leap v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Pemberitahuan pengarsipan repositori Input Leap, <https://github.com/input-leap/input-leap>.
[^barrier]: README Barrier, FAQ Wayland, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
