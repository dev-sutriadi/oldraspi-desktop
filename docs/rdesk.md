# Ruztpi Desktop (`rdesk`)

Desktop dengan tata letak klasik, warna dan ikon Ruztpi (lihat [DESIGN.md](../DESIGN.md)).

Desktop shell OldRaspi (D-011) dalam satu program. `rdesk` punya dua cara pakai:

- `rdesk`: taskbar di atas IceWM, menggantikan taskbar bawaannya.
- `rdesk --wm`: taskbar sekaligus pengatur jendela, tanpa IceWM.

## Fitur
- Tombol Start dan menu bertingkat dari berkas `.desktop`; dipindai ulang hanya bila direktorinya berubah.
- Tombol jendela: klik untuk mengaktifkan, klik lagi untuk mengecilkan, klik kanan untuk Pulihkan/Kecilkan/Besarkan/Tutup.
- `Jalankan...` (Super lalu R): program, folder, dokumen, atau alamat web, dengan riwayat (panah atas/bawah)
  dan pilihan "Jalankan di terminal". Folder, dokumen, dan alamat web dibuka lewat `xdg-open`.
- Jam: klik untuk membuka Ruztpi Clock di halaman kalender (klik lagi menutupnya), klik kanan untuk
  "Atur tanggal dan waktu" di Control Panel, dan arahkan penunjuk untuk melihat hari serta tanggal.
- Dialog Keluar (keluar desktop, mulai ulang, matikan).
- Papan ketik: `Ctrl+Esc` atau tombol Super membuka menu; panah, huruf awal, Enter, dan Esc untuk navigasi.
- Bahasa Indonesia; bahasa Inggris bila `LANG` diawali `en`.

## Pengatur jendela (`--wm`)
- Bingkai dengan judul, tombol kecilkan/besarkan/tutup, dan klik ganda judul untuk membesarkan.
- Pindah dan ubah ukuran memakai garis luar yang dibalik warnanya langsung di layar, sehingga tidak ada jendela yang
  perlu digambar ulang selama geser. Selama tombol ditahan, aplikasi lain menunda menggambar.
- `Alt+Tab`, `Alt+Shift+Tab`, `Alt+F4`, dan Alt+geser untuk memindahkan jendela dari mana saja.
- Dialog tampil di atas jendela induknya; layar penuh menutupi taskbar.
- EWMH/ICCCM dasar: daftar jendela, jendela aktif, keadaan, ukuran minimum/maksimum, dan `_MOTIF_WM_HINTS`.
- Saat mulai, `rcontrol --restore` dijalankan bila `rcontrol` terpasang, agar setelan Control Panel berlaku.
- Satu ruang kerja saja. Bila rdesk berhenti tak terduga, jendela aplikasi tetap hidup dan IceWM mengambil alih.

## Pasang dan batalkan
~~~sh
sudo apk add rdesk
rdesk --setup      # taskbar di atas IceWM
rdesk --setup-wm   # atau: pengganti IceWM sepenuhnya
~~~

Jalankan sebagai pengguna desktop, lalu keluar dan masuk lagi. `--setup` mencadangkan `~/.icewm`, mematikan taskbar
IceWM, dan memakai tema `ruztpi` (bentuk `win95` dengan warna Ruztpi). `--setup-wm` mencadangkan `~/.xinitrc` dan mengganti `icewm-session` di dalamnya
dengan `rdesk --wm`; IceWM tetap dijalankan bila rdesk gagal. `rdesk --undo` mengembalikan keduanya, termasuk membuang
perubahan pada berkas itu sesudah pemasangan.

Bila `rdesk` 0.2.x sudah terpasang dengan `--setup`, jalankan `rdesk --undo` lalu `rdesk --setup` lagi setelah
pembaruan agar warna jendela IceWM ikut berubah.

## Ikon menu
Ikon aplikasi di menu Start dibaca dari `/usr/share/rdesk/icons/<nama Icon=>.argb` (16x16 piksel ARGB, little endian,
1024 byte), jadi aplikasi baru membawa ikonnya sendiri. Ikon aplikasi Ruztpi lama sudah tertanam di biner.

## Pengaturan
`/etc/xdg/rdesk/rdesk.conf`, lalu `~/.config/rdesk/rdesk.conf`. Nilai bawaan:

~~~ini
terminal = xterm
logout   = icesh logout
reboot   = xterm -e sudo reboot
poweroff = xterm -e sudo poweroff
screenshot = rpaint --screenshot
screenshot_window = rpaint --screenshot --window
calendar = rclock --calendar
datetime = rcontrol datetime
~~~

`calendar` dipakai saat jam diklik dan memerlukan `rclock` 0.2.0 atau lebih baru. `datetime` dipakai menu klik kanan
jam dan memerlukan `rcontrol` 0.3.0 atau lebih baru. Bila programnya belum ada atau masih lama, kotak Jalankan muncul
dan memberi tahu perintah `apk`-nya. Nilai kosong mematikannya.

Tombol Print Screen menjalankan perintah `screenshot` (seluruh layar) dan Alt+Print Screen atau Ctrl+Print Screen menjalankan
`screenshot_window` (jendela aktif saja, memerlukan `rpaint` 0.6.0), dengan atau tanpa `--wm`.
Ctrl+Print Screen ada karena kernel Linux memakai Alt+Print Screen sebagai SysRq, sehingga di sebagian mesin
tombol itu tidak sampai ke desktop. Isi `screenshot =` atau `screenshot_window =` (kosong) untuk
mematikannya. Perintah bawaan memerlukan paket `rpaint`; bila belum terpasang, kotak Jalankan muncul dan
memberi tahu cara memasangnya. Perubahan pengaturan berlaku setelah keluar lalu masuk lagi.

Mulai ulang dan matikan meminta kata sandi `sudo` di terminal; rdesk tidak pernah mendapat hak root.

## Build
~~~sh
rustup target add arm-unknown-linux-musleabihf
cargo build --locked --release --target arm-unknown-linux-musleabihf
~~~

Kebutuhan saat jalan: server X TrueColor, `font-dejavu`, `icewm`, `xterm`. Binernya statis.

## Status uji
| Pemeriksaan | Hasil |
|---|---|
| Uji unit | 16 lulus |
| Atribut ELF | ARMv6, VFPv2, hard-float |
| `rdesk` + IceWM 4.1.0 di Xvfb 800x600 16-bit, QEMU `-cpu arm1176` (v0.1.0) | jalan |
| `rdesk --wm` tanpa IceWM di Xvfb 800x600 16-bit, dengan xterm dan Mousepad (GTK 3) | jalan, juga di QEMU `-cpu arm1176` |
| Raspberry Pi 1 fisik, sebagai taskbar (v0.1.0) | dipakai pemilik proyek 2026-12-24, "sangat ringan"; angka memori belum dicatat |
| Raspberry Pi 1 fisik, `--wm` | **belum diuji** |

Memori (RSS, x86_64): `rdesk --wm` (musl statis) 1,6 MB dengan 8 jendela, tanpa bangun saat diam. IceWM memakai sekitar 17 MB di mesin yang sama. Angka di Pi 1 belum diukur.

## Belum ada
Baki sistem (system tray), ikon dari tema untuk isi menu, penunjuk CPU/memori/jaringan, ruang kerja majemuk, dan
menu sistem pada ikon judul jendela.
