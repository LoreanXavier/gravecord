#!/bin/sh
# Makes the self-updating gravecord AppImage from the folder of a release build, the Anylinux way: sharun bundles
# every library the app loads, libc included, so it runs on any distribution, and the uruntime falls back to
# namespaces or extraction where FUSE is missing. See https://github.com/pkgforge-dev/Anylinux-AppImages (MIT); this
# follows its make-appimage.sh template.
#
# `cargo xtask package-linux --appimage` runs this with the variables below in the Arch container get-dependencies.sh
# prepared, as Anylinux asks: the libraries come from that container, not the build machine.
#
# STAGED   the release folder: the gravecord binary, app/assets, gravecord.desktop and gravecord.png
# OUTPATH  where the AppImage and its .zsync go
# OUTNAME  the AppImage's file name; the .zsync is named after it, so it must not be renamed afterwards
# UPINFO   the update information embedded (gh-releases-zsync|owner|repo|tag|pattern): the app updates itself from the
#          same release (app/src/updater.rs), and AppImage managers read it
# DEVEL_RELEASE=1  a nightly: " Nightly" in the menu name

set -eu

: "${STAGED:?STAGED names the release folder}"
: "${OUTPATH:?OUTPATH names the output folder}"
: "${OUTNAME:?OUTNAME names the AppImage}"
: "${UPINFO:?UPINFO is the update information}"

ARCH=$(uname -m)
export ARCH OUTPATH OUTNAME UPINFO
QUICK_SHARUN=${QUICK_SHARUN:-quick-sharun}

export APPDIR="$OUTPATH"/gravecord.AppDir
export DESKTOP="$STAGED"/gravecord.desktop
export ICON="$STAGED"/gravecord.png
# gpui draws through Vulkan, which is loaded at run time.
export DEPLOY_VULKAN=1
# Screen capture (pipewiresrc), the hardware encoders and decoders (va, nvcodec, libav) and the parsers are GStreamer
# plugins; the camera and voice need PipeWire's and PulseAudio's client libraries.
export DEPLOY_GSTREAMER=1
export DEPLOY_PIPEWIRE=1
export DEPLOY_PULSE=1
export STARTUPWMCLASS=gravecord

rm -rf "$APPDIR"
mkdir -p "$APPDIR"/bin
# Not an FHS install: the program and app/assets beside it, as the tarball has them, go to bin together.
cp -r "$STAGED"/gravecord "$STAGED"/app "$APPDIR"/bin/

# Deploy dependencies. gst-launch-1.0 runs the Vulkan encoder's probe, so it comes too.
"$QUICK_SHARUN" "$APPDIR"/bin/* /usr/bin/gst-launch-1.0

# quick-sharun points every /usr/share in a binary that names one at the AppDir's share folder. gravecord's own are the
# host's: its Hunspell dictionaries, icons, cursors, .desktop entries, fonts and time zones. Pointed back, only the
# bundled libraries keep the mapping.
tmp_share=$(sed -n 's/^_tmp_share=//p' "$APPDIR"/bin/01-path-mapping-hardcoded.hook 2>/dev/null || :)
if [ -n "$tmp_share" ]; then
	sed -i "s|/tmp/$tmp_share|/usr/share|g" "$(readlink -f "$APPDIR"/shared/bin/gravecord)"
fi
# The English dictionary, for systems without one of their own (spellcheck.rs reads XDG_DATA_DIRS after /usr/share).
mkdir -p "$APPDIR"/share/hunspell
cp /usr/share/hunspell/en_US.aff /usr/share/hunspell/en_US.dic "$APPDIR"/share/hunspell/

# Turn AppDir into AppImage
"$QUICK_SHARUN" --make-appimage

# Test the app for a few seconds. --simple-test, as for Zed: gpui needs a GPU the container does not have, so the
# full --test would end on the missing Vulkan device; this one catches missing libraries and symbols.
"$QUICK_SHARUN" --simple-test "$OUTPATH"/"$OUTNAME"
