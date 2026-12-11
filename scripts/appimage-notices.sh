#!/usr/bin/env bash
# The notices of the libraries the AppImage carries, written into it.
#
# Tauri's AppImage step copies into the image the system libraries the app, WebKitGTK and the
# GStreamer plugins load (WebKitGTK, GTK, GStreamer and theirs), from the Ubuntu packages of the
# build machine. Most are under the LGPL, which asks that each come with its licence and a way to
# get its source. This script, run on that machine after `tauri build`:
#
#   1. unpacks the AppImage, takes out the Vulkan loader linuxdeploy copies in for the
#      graphics-processor programs (it belongs with the graphics driver, as on Windows: without
#      one those programs do not start and Kalamu reads on the processor), and finds, for every program and library in it that is not
#      Kalamu's own, the Ubuntu package it was copied from (dpkg -S);
#   2. writes usr/lib/Kalamu/licenses/APPIMAGE-LIBRARIES.txt: each package with its version, its
#      source package and where Ubuntu publishes that source, then each package's copyright file;
#   3. packs the folder again behind the same runtime, with the same compression.
#
# A file it cannot trace to a package, other than the few Tauri and linuxdeploy add, stops it, so
# nothing ships without its notice.
#
# Usage: scripts/appimage-notices.sh <path to the .AppImage>
set -euo pipefail

appimage=$(realpath "${1:?usage: appimage-notices.sh <AppImage>}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

"$appimage" --appimage-extract >/dev/null
root=squashfs-root
notice_dir="$root/usr/lib/Kalamu/licenses"
notice="$notice_dir/APPIMAGE-LIBRARIES.txt"
test -d "$notice_dir" || { echo "error: $notice_dir is missing: was the AppImage built with tauri.ffmpeg.linux.conf.json?" >&2; exit 1; }

find "$root" -name 'libvulkan.so*' -print -delete

# Added by the tools, not copied from a package: their licences are named in the notice.
from_tools='^(AppRun|AppRun\.wrapped|usr/lib/gstreamer-1\.0/libgsttauriasset\.so)$'

declare -A package_of
unknown=()
while IFS= read -r -d '' file; do
	relative=${file#"$root"/}
	case "$relative" in
		usr/bin/kalamu | usr/lib/Kalamu/*) continue ;;
	esac
	file -b "$file" | grep -q '^ELF' || continue
	[[ "$relative" =~ $from_tools ]] && continue
	base=$(basename "$file")
	# Every package holding a file of that name in a system library or program folder (not, say,
	# a browser's private copy under /opt); a runtime package before its -dev symlink.
	packages=$(dpkg -S "*/$base" 2>/dev/null | grep -E ': /(usr/)?(lib|bin|libexec)/' |
		cut -d: -f1 | tr ',' '\n' | sed 's/^ *//' | sort -u || true)
	runtime=$(grep -v -- '-dev$' <<<"$packages" || true)
	chosen=$(head -n1 <<<"${runtime:-$packages}")
	if [ -z "$chosen" ]; then
		unknown+=("$relative")
		continue
	fi
	package_of[$chosen]+="$relative"$'\n'
done < <(find "$root" -type f -print0)

if [ ${#unknown[@]} -gt 0 ]; then
	printf 'error: not traced to an Ubuntu package: %s\n' "${unknown[@]}" >&2
	exit 1
fi

. /etc/os-release
{
	cat <<EOF
Libraries carried by the Kalamu AppImage
========================================

The AppImage carries, beside Kalamu and its own FFmpeg and llama.cpp programs (whose licences are
in this folder), the system libraries it needs to run on other Linux distributions: WebKitGTK,
GTK, GStreamer and the libraries they load. Each was copied unchanged from the $PRETTY_NAME
package named below. Their licences, from each package's copyright file, follow the list.

The source code of each package, in the version carried, is published by Ubuntu at the address
given with it (https://launchpad.net/ubuntu/+source/<source package>/<version>), and can be
fetched on Ubuntu with \`apt-get source <source package>=<version>\`.

AppRun, AppRun.wrapped and the GStreamer plugin libgsttauriasset.so come from linuxdeploy (MIT)
and Tauri (MIT or Apache-2.0).

EOF
	for package in $(printf '%s\n' "${!package_of[@]}" | sort); do
		IFS=$'\t' read -r version source source_version < <(dpkg-query -W -f='${Version}\t${source:Package}\t${source:Version}\n' "$package")
		echo "$package $version"
		echo "  source: $source $source_version, https://launchpad.net/ubuntu/+source/$source/$source_version"
		sed '/^$/d; s/^/  file: /' <<<"${package_of[$package]}"
	done
	echo
	echo "Licences"
	echo "========"
	declare -A seen
	for package in $(printf '%s\n' "${!package_of[@]}" | sort); do
		copyright="/usr/share/doc/$package/copyright"
		if [ ! -s "$copyright" ]; then
			echo "error: $package has no copyright file at $copyright" >&2
			exit 1
		fi
		sum=$(sha256sum "$copyright" | cut -d' ' -f1)
		echo
		echo "----------------------------------------------------------------------------------"
		if [ -n "${seen[$sum]:-}" ]; then
			echo "$package: the same as ${seen[$sum]} above."
			continue
		fi
		seen[$sum]=$package
		echo "$package"
		echo
		cat "$copyright"
	done
} >"$notice"

echo "$(grep -c '^  source:' "$notice") packages listed in APPIMAGE-LIBRARIES.txt"

# The image again, behind the same runtime and with the same compression.
offset=$("$appimage" --appimage-offset)
compression=$(unsquashfs -s -o "$offset" "$appimage" | sed -n 's/^Compression //p')
head -c "$offset" "$appimage" >runtime
mksquashfs "$root" image.squashfs -root-owned -noappend -no-progress -quiet -comp "$compression"
cat runtime image.squashfs >repacked.AppImage
chmod 755 repacked.AppImage
mv repacked.AppImage "$appimage"

# The notice is in the image that will ship.
"$appimage" --appimage-extract usr/lib/Kalamu/licenses/APPIMAGE-LIBRARIES.txt >/dev/null
cmp -s "$notice" squashfs-root/usr/lib/Kalamu/licenses/APPIMAGE-LIBRARIES.txt
echo "APPIMAGE-LIBRARIES.txt written into $(basename "$appimage")"
