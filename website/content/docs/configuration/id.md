---
title: "File konfigurasi RoamKey: penjelasan config.toml"
description: Lokasi config.toml, contoh untuk disalin, empat sakelar berbagi, Command sebagai Control, penyeberangan dengan tombol pengubah, dan alamat koneksi.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Judul halaman tentang file konfigurasi ini, di samping logo RoamKey dengan latar gelap
product: 0.19.2
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey membaca file `$XDG_CONFIG_HOME/roamkey/config.toml` saat dimulai dan memuat komputer yang tercantum di sana. Nilai default `$XDG_CONFIG_HOME` adalah `~/.config/`; di Windows pengaturan berada di `%LOCALAPPDATA%\RoamKey\`. Untuk membuat file, salin contoh di bawah. Opsi sebuah koneksi juga dapat diatur di jendela pengaturan.

## Contoh konfigurasi

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` dapat berupa `left`, `right`, `top`, atau `bottom`.

![Di config.toml, position menentukan di sisi mana dari komputer utama sebuah komputer berada: dengan left alih-alih right, ubinnya ada di sisi lain](/media/config-file.webp)

Simbol tombol di `release_bind` dinamai seperti di [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.2/input-event/src/scancode.rs). Nama-nama ini dapat berubah.

## Kunci yang ditulis RoamKey sendiri

Susunan yang dibuat di kanvas disimpan dalam tabel `[arrangement]` dengan satu `[[arrangement.cell]]` untuk setiap komputer (`fp`, `x`, `y`, `name`, `os`). Komputer utama berada di `x = 0, y = 0`. RoamKey menulis ulang tabel itu setiap kali susunan berubah, dan setiap komputer menyimpan versinya sendiri, yang diperbarui oleh komputer utama. Jangan mengeditnya saat RoamKey berjalan: perubahan seperti itu tidak berlaku dan ditimpa.

RoamKey juga menulis beberapa kunci sendiri setelah Anda memakai fitur komputer utama dan bergabung:

- di tingkat atas: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved`, dan tabel `[arrangement]`;
- pada koneksi yang dibuatnya: `fingerprint`, `managed`, `entered`, dan `cell`.

Biasanya Anda tidak menulisnya secara manual. Kunci-kunci ini dijelaskan di [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md#roles-and-joining-configuration-keys).

## Pengaturan berbagi bawaan

Setiap koneksi memiliki empat sakelar berbagi. Teks papan klip dan file terpisah: setiap arah memiliki sakelarnya sendiri, untuk setiap komputer.

| Kunci | Lokasi | Arti |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | teks yang Anda salin di sini dikirim ke komputer ini |
| `clipboard_receive` | `[[clients]]` | teks yang disalin di komputer ini diterapkan di sini |
| `file_send` | `[[clients]]` | file yang Anda salin atau seret di sini dapat dikirim ke komputer ini |
| `file_receive` | `[[clients]]` | file yang disalin atau diseret di komputer ini dapat diterima di sini |

Empat kunci yang sama ada pada setiap entri `[authorized_fingerprints."<fingerprint>"]`. Di sana, `*_send` berarti "ke komputer ini lewat koneksi masuknya" dan `*_receive` berarti "dari komputer ini". Cara kedua ujung bekerja sama dijelaskan di [Cara kerja sinkronisasi papan klip](/docs/clipboard-sync/).

- **Koneksi baru.** Koneksi yang Anda tambahkan, dan komputer yang Anda otorisasi, dimulai dengan keempat sakelar aktif. Jendela pengaturan menampilkannya sebagai **Bagikan papan klip ke komputer itu**, **Terima papan klip dari komputer itu**, **Kirim file**, dan **Terima file**. Mengotorisasi komputer yang sudah diotorisasi hanya memperbarui namanya; nilai sakelarnya tetap.
- **Entri yang sudah ada.** Sebuah entri mempertahankan nilai yang ada di `config.toml`.
- **File yang ditulis manual.** Kunci papan klip yang tidak ada dianggap mati. Kunci file yang tidak ada mengikuti kunci papan klip pada entri yang sama: `file_send` mengikuti `clipboard_send`, dan `file_receive` mengikuti `clipboard_receive`. Saat pertama kali RoamKey menyimpan file, kedua kunci file ditulis secara eksplisit, true atau false, sehingga kunci file independen sejak saat itu. Bentuk singkat `"<fingerprint>" = "name"` pada `authorized_fingerprints` membuat semua sakelar mati.

Mematikan sebuah sakelar langsung berlaku dan tetap tersimpan setelah dimulai ulang.

![Empat sakelar berbagi dari satu koneksi di jendela Pengaturan: dua untuk papan klip dan dua untuk file, semuanya aktif](/media/window-sharing.en.webp)

## Command sebagai Control di Mac

Di Mac, setiap klien keluar memiliki sakelar opsional **Gunakan Command sebagai Control**. Sakelar ini mati secara default. Berguna saat komputer lain menjalankan Windows atau Linux: Command+C, V, A, dan Z tiba di sana sebagai Ctrl+C, V, A, dan Z.

Ini adalah alias satu arah, bukan pertukaran. Tombol Control fisik tetap berfungsi sebagai Control, sementara Command tidak lagi berfungsi sebagai tombol Super atau Windows komputer itu untuk klien tersebut. Di file, setel `command_as_ctrl = true` pada entri `[[clients]]`. Kunci ini diabaikan jika komputer pengirim tidak menjalankan macOS.

## Wajibkan tombol pengubah untuk menyeberang

Setiap klien keluar memiliki sakelar opsional **Wajibkan tombol pengubah untuk menyeberang**. Saat aktif, bergerak ke tepi klien itu tidak berpengaruh kecuali tombol pengubah yang dipilih ditahan. Dengan tombol ditahan, penyeberangan berperilaku persis seperti penyeberangan otomatis. Tombol kiri maupun kanan sama-sama berfungsi.

Pilih Control, Alt/Option, Shift, atau Super/Command/Windows di jendela pengaturan. Di file, pengaturan pada entri `[[clients]]` adalah `require_crossing_modifier = true` dan `crossing_modifier = "control"`, `"alt"`, `"shift"`, atau `"super"`. Nilai defaultnya mati, jadi klien yang sudah ada tetap menyeberang secara otomatis.

Pada backend yang melaporkan tombol pengubah mana yang ditahan di tepi, RoamKey memeriksanya sebelum mengunci atau menyembunyikan kursor. Penyeberangan yang diblokir lalu berhenti di tepi layar lokal tanpa penangkapan dan pelepasan singkat. Pemeriksaan ini dilewati sepenuhnya saat sakelar mati.

## Komputer dengan lebih dari satu alamat

Komputer dengan lebih dari satu alamat, misalnya laptop yang berkabel dan terhubung Wi-Fi pada saat yang sama, mengumumkan alamat setiap antarmuka lewat mDNS. RoamKey menemukan semuanya tanpa pengaturan apa pun. Mengadu semuanya dan memakai yang tersambung lebih dulu bisa berakhir di jalur Wi-Fi yang lambat, jadi Anda dapat memilih.

Dropdown **Alamat koneksi** di jendela pengaturan mencantumkan setiap kandidat beserta alamat IP-nya, jenis antarmuka (Berkabel atau Wi-Fi), dan latensinya. Jenis antarmuka diumumkan oleh komputer itu; latensi berasal dari probe ringan di latar belakang. Dropdown menawarkan:

- **Otomatis**: mengadu semua kandidat, dengan preferensi untuk antarmuka utama yang diumumkan lewat mDNS. Tidak pernah berpindah sendiri.
- **Tercepat** (default): memilih kandidat yang dapat dijangkau dengan latensi terendah dan bertahan di sana. Berpindah hanya saat jalur aktif mati atau jalur lain jauh lebih cepat dalam waktu yang berkelanjutan. Berpindah berarti menyambung ulang, dan sambung ulang melemparkan kursor kembali ke komputer ini. RoamKey karena itu menahan diri selama satu jam setelah kursor terakhir masuk ke komputer itu (sampai koneksi diganti pula), dan berpindah paling banyak sekali setiap lima menit untuk setiap komputer. Mode ini berfungsi di jaringan apa pun tanpa konfigurasi.
- **Alamat tertentu**: menyematkan koneksi ke alamat IP itu hanya di jaringan saat ini. Sematan tetap berlaku (tidak ada failover diam-diam). Sematan terikat pada sidik jari jaringan (alamat MAC gateway default), jadi sematan yang dibuat di rumah tidak merusak koneksi di jaringan lain. Di sana, RoamKey kembali ke `mode` dasar.

`mode` disimpan pada entri `[[clients]]`. Sematan per jaringan disimpan dalam tabel `network_locks`, dengan kunci sidik jari jaringan, hanya berisi alamat IP numerik. Alamat yang ditemukan, latensi, dan label antarmuka adalah status langsung dan tidak disimpan.
