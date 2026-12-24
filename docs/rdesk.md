# rdesk: taskbar bergaya Windows NT klasik

Tahap pertama desktop shell OldRaspi (D-011). Saat ini `rdesk` adalah taskbar yang berjalan di atas IceWM
dan menggantikan taskbar bawaannya. Pengatur jendela sendiri adalah tahap berikutnya.

## Fitur
- Tombol Start dan menu bertingkat dari berkas `.desktop`; dipindai ulang hanya bila direktorinya berubah.
- Tombol jendela: klik untuk mengaktifkan, klik lagi untuk mengecilkan, klik kanan untuk Pulihkan/Kecilkan/Besarkan/Tutup.
- Jam, serta dialog Keluar (keluar desktop, mulai ulang, matikan).
- Papan ketik: `Ctrl+Esc` atau tombol Super membuka menu; panah, Enter, dan Esc untuk navigasi.
- Bahasa Indonesia; bahasa Inggris bila `LANG` diawali `en`.

## Pasang dan batalkan
~~~sh
sudo apk add rdesk
rdesk --setup
~~~

Jalankan `rdesk --setup` sebagai pengguna desktop, lalu keluar dan masuk lagi. Perintah itu mencadangkan `~/.icewm`,
mematikan taskbar IceWM, dan memakai tema `win95` bawaan IceWM. `rdesk --undo` mengembalikan semuanya, termasuk
membuang perubahan `~/.icewm` sesudah pemasangan.

## Pengaturan
`/etc/xdg/rdesk/rdesk.conf`, lalu `~/.config/rdesk/rdesk.conf`. Nilai bawaan:

~~~ini
terminal = xterm
logout   = icesh logout
reboot   = xterm -e sudo reboot
poweroff = xterm -e sudo poweroff
~~~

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
| Uji unit | 9 lulus |
| Atribut ELF | ARMv6, VFPv2, hard-float |
| QEMU `-cpu arm1176` + IceWM 4.1.0 (Alpine 3.25 x86_64) + Xvfb 800x600 16-bit | taskbar, menu, dan daftar jendela jalan |
| Keluar lewat dialog, `rdesk --setup`, dan `rdesk --undo` | jalan (build x86_64) |
| Raspberry Pi 1 fisik (v0.1.0) | dicoba pemilik proyek 2026-12-24, "sangat ringan"; angka memori belum dicatat |

Memori di build musl x86_64, tepat setelah mulai: RSS 1,4 MB. Build x86_64 glibc dengan 16 jendela: RSS 3,4 MB.
IceWM sendiri tetap memakai RSS sekitar 17 MB, dengan atau tanpa taskbar bawaannya, jadi penghematan memori baru
datang bila IceWM diganti. Angka di Pi 1 belum diukur.

## Belum ada
Baki sistem (system tray), ikon dari tema untuk isi menu, penunjuk CPU/memori/jaringan, dan pemilih ruang kerja.
