#!/bin/sh
# Pakai rdesk sebagai taskbar IceWM untuk pengguna ini, atau kembalikan seperti semula.
# Tertanam di biner rdesk dan dijalankan sebagai: sh -c <skrip> rdesk --setup|--undo <jalur rdesk>
# Cadangan pengaturan lama disimpan di ~/.icewm.sebelum-rdesk.
set -eu
conf="$HOME/.icewm"
backup="$HOME/.icewm.sebelum-rdesk"

case "${1:-}" in
--undo)
	[ -d "$backup" ] || { echo "Tidak ada cadangan di $backup" >&2; exit 1; }
	rm -rf "$conf"
	mv "$backup" "$conf"
	echo "Pengaturan IceWM dikembalikan. Keluar lalu masuk lagi untuk menerapkannya."
	exit 0 ;;
esac

[ "$(id -u)" != 0 ] || { echo "Jalankan sebagai pengguna desktop, tanpa sudo" >&2; exit 1; }
bin="$2"
[ ! -e "$backup" ] || { echo "Sudah terpasang. Untuk membatalkan: rdesk --undo." >&2; exit 1; }
mkdir -p "$conf"
cp -a "$conf" "$backup"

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
echo "Selesai. Keluar lalu masuk lagi untuk memakai rdesk."
