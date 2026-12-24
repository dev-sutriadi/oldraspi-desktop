#!/bin/sh
# Memasang rdesk untuk pengguna ini, atau mengembalikan pengaturan semula.
# Tertanam di biner rdesk dan dijalankan sebagai: sh -c <skrip> rdesk <pilihan> <jalur rdesk>
#   --setup      rdesk menjadi taskbar di atas IceWM
#   --setup-wm   rdesk menggantikan IceWM sepenuhnya
#   --undo       kembalikan pengaturan lama
# Cadangan disimpan di ~/.icewm.sebelum-rdesk dan ~/.xinitrc.sebelum-rdesk.
set -eu
[ "$(id -u)" != 0 ] || { echo "Jalankan sebagai pengguna desktop, tanpa sudo" >&2; exit 1; }
bin="$2"
conf="$HOME/.icewm"
xinit="$HOME/.xinitrc"
suffix=".sebelum-rdesk"

case "$1" in
--undo)
	found=
	if [ -d "$conf$suffix" ]; then
		rm -rf "$conf"
		mv "$conf$suffix" "$conf"
		found=1
	fi
	if [ -f "$xinit$suffix" ]; then
		mv "$xinit$suffix" "$xinit"
		found=1
	fi
	[ "$found" ] || { echo "Tidak ada cadangan untuk dikembalikan" >&2; exit 1; }
	echo "Pengaturan lama dikembalikan. Keluar lalu masuk lagi untuk menerapkannya." ;;
--setup-wm)
	[ ! -e "$xinit$suffix" ] || { echo "Sudah terpasang. Untuk membatalkan: rdesk --undo" >&2; exit 1; }
	grep -q '^exec .*icewm-session *$' "$xinit" 2>/dev/null ||
		{ echo "Tidak menemukan baris 'exec ... icewm-session' di $xinit" >&2; exit 1; }
	cp -p "$xinit" "$xinit$suffix"
	# Bila rdesk gagal, IceWM mengambil alih sehingga desktop tetap bisa dipakai.
	sed "s|^exec \(.*\)icewm-session *\$|exec \1sh -c '\"$bin\" --wm \|\| exec icewm-session'|" \
		"$xinit$suffix" > "$xinit"
	echo "Selesai. Keluar lalu masuk lagi untuk memakai rdesk tanpa IceWM." ;;
--setup)
	[ ! -e "$conf$suffix" ] || { echo "Sudah terpasang. Untuk membatalkan: rdesk --undo" >&2; exit 1; }
	mkdir -p "$conf"
	cp -a "$conf" "$conf$suffix"
	cat >> "$conf/preferences" <<'P'

# rdesk
ShowTaskBar=0
Win95Keys=0
KeySysMenu=""
ConfirmLogout=0
DesktopBackgroundColor="rgb:00/80/80"
P
	echo 'Theme="win95/default.theme"' > "$conf/theme"
	[ -e "$conf/startup" ] || echo '#!/bin/sh' > "$conf/startup"
	printf '%s &\n' "$bin" >> "$conf/startup"
	chmod +x "$conf/startup"
	echo "Selesai. Keluar lalu masuk lagi untuk memakai rdesk." ;;
esac
