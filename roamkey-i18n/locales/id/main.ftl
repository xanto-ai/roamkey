# Indonesian: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Jadikan ini komputer utama
home-hint = Komputer utama adalah komputer dengan keyboard dan mouse
home-status-waiting = Menunggu komputer utama…
home-no-network = Tidak terhubung ke jaringan
home-discovering = Mencari komputer di sekitar…
home-found-count = Ditemukan { $n } komputer
home-found-awaiting = Ditemukan { $n } komputer baru; seret ke susunan untuk menambahkannya
home-found-some-awaiting = Ditemukan { $n } komputer baru, { $m } di antaranya menunggu ditambahkan
home-none-new = Tidak ada komputer baru di sekitar
home-troubleshoot-title = Tidak ada komputer lain yang ditemukan
home-troubleshoot-1 = Pastikan komputer tersebut berada di jaringan yang sama dengan komputer ini
home-troubleshoot-2 = Pastikan RoamKey terbuka di komputer tersebut
home-troubleshoot-3 = Anda juga dapat menambahkan komputer lewat alamat IP
home-discover-button = Temukan

## Host screen

host-pending-title = Komputer yang menunggu ditambahkan
host-pending-admit = Tambahkan
host-pending-dismiss = Jangan tambahkan
host-pending-card-label = { $name }, menunggu ditambahkan. Seret ke susunan untuk menambahkannya, atau tekan Enter untuk membuka menu
host-pending-drag-hint = Lepaskan di susunan di atas untuk menambahkannya; lepaskan di tempat lain untuk membatalkan
host-pending-drop-hint = Lepaskan untuk menambahkannya di tempat garis putus-putus
host-connected-count = { $n } terhubung
host-stop = Berhenti jadi komputer utama
host-badge = Komputer utama
host-owner-line = { $name } · { $addr }
host-details = Detail…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Terhubung ke komputer utama
controlled-hint = Keyboard, mouse, papan klip, dan file dibagikan
controlled-host-offline = Komputer utama sedang offline
controlled-disconnect = Putuskan

## Choosing and joining a host

choose-host-prompt = Ada beberapa komputer utama di sekitar. Pilih salah satu
choose-join = Gabung
stranger-host-prompt = Komputer utama “{ $name }” ingin mengendalikan komputer ini. Gabung ke sana?
stranger-host-decline = Jangan gabung
reconnect-host = Hubungkan ulang ke “{ $name }”

## Settings

settings-open = Pengaturan
settings-ask-before-join = Tanya sebelum bergabung dengan komputer utama
settings-ask-before-join-hint = Jika aktif, komputer ini bertanya kepada Anda sebelum komputer utama dapat mengendalikannya

## Main window and computer status

app-title = RoamKey
device-status-connected = Terhubung
device-status-connecting = Menghubungkan…
device-status-offline = Offline
device-status-disconnected = Terputus
device-status-waiting-confirm = Menunggu konfirmasi di sana
controlled-connecting = Menunggu komputer utama terhubung
controlled-approve-hint = Di “{ $name }”, seret komputer ini ke susunan
device-status-waiting-approval = Menunggu ditambahkan
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Seret komputer agar sesuai dengan posisinya di meja Anda
arrange-step-left = Pindahkan ke kiri
arrange-step-right = Pindahkan ke kanan
arrange-step-up = Pindahkan ke atas
arrange-step-down = Pindahkan ke bawah
arrange-identify = Identifikasi
arrange-remove = Hapus
arrange-no-room = Tidak ada ruang di sisi itu
arrange-fit = Sesuaikan ke jendela
arrange-remove-title = Hapus “{ $name }”?
arrange-remove-explain = Komputer tersebut kembali ke layar awalnya. Setelah Anda mengklik “Temukan”, komputer itu muncul lagi dan Anda dapat menyeretnya ke susunan untuk menambahkannya kembali.
arrange-remove-cancel = Batalkan
device-unreachable = Komputer di jalurnya offline, jadi kursor belum bisa sampai ke tujuan

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, komputer utama
tile-position-right-below = { $n } ke kanan dan { $m } ke bawah dari komputer utama
tile-position-right-above = { $n } ke kanan dan { $m } ke atas dari komputer utama
tile-position-left-below = { $n } ke kiri dan { $m } ke bawah dari komputer utama
tile-position-left-above = { $n } ke kiri dan { $m } ke atas dari komputer utama
tile-position-right =
    { $n ->
        [1] di sebelah kanan komputer utama
       *[other] { $n } ke kanan dari komputer utama
    }
tile-position-left =
    { $n ->
        [1] di sebelah kiri komputer utama
       *[other] { $n } ke kiri dari komputer utama
    }
tile-position-below =
    { $n ->
        [1] di bawah komputer utama
       *[other] { $n } ke bawah dari komputer utama
    }
tile-position-above =
    { $n ->
        [1] di atas komputer utama
       *[other] { $n } ke atas dari komputer utama
    }

## Taking over as host

takeover-button = Ambil alih sebagai komputer utama
takeover-in-progress = Mengambil alih…
takeover-failed-no-answer = Gagal mengambil alih: komputer utama tidak menjawab
takeover-failed-denied = Gagal mengambil alih: komputer utama menolak
takeover-host-offline = Komputer utama sedang offline. Putuskan dulu, lalu jadikan komputer ini komputer utama
takeover-host-too-old = Komputer utama menjalankan RoamKey versi lama yang tidak dapat menyerahkan kendali
takeover-busy = Komputer utama sedang menyerahkan kendali ke komputer lain
follow-host-prompt = Komputer utama telah menyerahkan kendali ke “{ $name }”. Gabung?
