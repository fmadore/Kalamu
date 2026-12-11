#!/usr/bin/env bash
# The GStreamer plugins the AppImage carries, gathered as links into one folder whose path is
# printed, for GSTREAMER_PLUGINS_DIR: Tauri's AppImage step copies every plugin of that folder,
# and by default it takes the build machine's whole plugin folder, which on Ubuntu holds the
# "bad" and "ugly" sets and gst-libav with FFmpeg's GPL encoders.
#
# The review's player plays only audio, and only what Playback::WEBKITGTK lists (MP3, WAV,
# FLAC, Ogg Vorbis and Opus); anything else is converted first by Kalamu's own FFmpeg. So these
# plugins, all from GStreamer's core, base and good sets (LGPL 2.1 or later), are enough
# (docs/decisions/2026-12-11-linux-first-build.md). A plugin missing on the build machine stops
# the build rather than leaving playback broken.
#
# Usage: scripts/appimage-gstreamer.sh <folder>
set -euo pipefail

folder=${1:?usage: appimage-gstreamer.sh <folder>}
source_dir=${GSTREAMER_SOURCE_DIR:-/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0}

plugins=(
	# core
	coreelements
	# base
	playback typefindfunctions app audioconvert audioresample volume rawparse pbtypes
	ogg vorbis opus alsa
	# good
	autodetect pulseaudio wavparse flac mpg123 audioparsers id3demux apetag icydemux audiofx
)

rm -rf "$folder"
mkdir -p "$folder"
for plugin in "${plugins[@]}"; do
	file="$source_dir/libgst$plugin.so"
	if [ ! -f "$file" ]; then
		echo "error: GStreamer plugin $plugin is not on this machine ($file)" >&2
		exit 1
	fi
	ln -s "$file" "$folder/"
done
echo "$folder"
