#!/usr/bin/env bash
# Build Linux release packages for Whaler into dist/.
#
# Usage: scripts/package-linux.sh [all|appimage|deb|pacman ...]
# Environment:
#   WHALER_BIN=/path/to/whaler   package an existing release binary instead of rebuilding
#   APPIMAGETOOL=/path/to/tool   override appimagetool (otherwise PATH or auto-download)
#   PKGREL=1                     Arch package release number
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_ID="me.whynbnb.whaler"
APP_NAME="Whaler"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n1)"
PKGREL="${PKGREL:-1}"
ARCH="x86_64"
DIST="$ROOT/dist"
BUILD="$ROOT/build/linux"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/whaler-packaging"

if [[ $# -eq 0 ]]; then
    FORMATS=(appimage deb pacman)
else
    FORMATS=("$@")
fi

for format in "${FORMATS[@]}"; do
    case "$format" in
        all|appimage|deb|pacman) ;;
        -h|--help)
            sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *)
            echo "Unknown package format: $format (expected all, appimage, deb, or pacman)" >&2
            exit 2
            ;;
    esac
done

want() {
    local target="$1" format
    for format in "${FORMATS[@]}"; do
        [[ "$format" == "all" || "$format" == "$target" ]] && return 0
    done
    return 1
}

die() {
    echo "error: $*" >&2
    exit 1
}

for tool in tar gzip install; do
    command -v "$tool" >/dev/null 2>&1 || die "required tool not found: $tool"
done

rm -rf "$BUILD"
mkdir -p "$BUILD" "$DIST"

# ── Release binary ───────────────────────────────────────────────────────────
if [[ -n "${WHALER_BIN:-}" ]]; then
    BIN="$(readlink -f "$WHALER_BIN")"
else
    echo "==> Building release binary"
    cargo build --release --locked --manifest-path "$ROOT/Cargo.toml"
    BIN="$ROOT/target/release/whaler"
fi
[[ -x "$BIN" ]] || die "release binary not found or not executable: $BIN"

# ── Shared install tree ──────────────────────────────────────────────────────
STAGE="$BUILD/root"
install -Dm755 "$BIN" "$STAGE/usr/bin/whaler"
install -Dm644 "$ROOT/assets/linux/$APP_ID.desktop" \
    "$STAGE/usr/share/applications/$APP_ID.desktop"
install -Dm644 "$ROOT/assets/linux/$APP_ID.metainfo.xml" \
    "$STAGE/usr/share/metainfo/$APP_ID.metainfo.xml"
install -Dm644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/$APP_ID/copyright"
for icon in "$ROOT"/assets/linux/icons/hicolor/*/apps/"$APP_ID".png; do
    size="$(basename "$(dirname "$(dirname "$icon")")")"
    install -Dm644 "$icon" "$STAGE/usr/share/icons/hicolor/$size/apps/$APP_ID.png"
done

OUTPUTS=()

# ── AppImage ─────────────────────────────────────────────────────────────────
find_appimagetool() {
    if [[ -n "${APPIMAGETOOL:-}" ]]; then
        [[ -x "$APPIMAGETOOL" ]] || die "APPIMAGETOOL is not executable: $APPIMAGETOOL"
        printf '%s\n' "$APPIMAGETOOL"
        return
    fi
    if command -v appimagetool >/dev/null 2>&1; then
        command -v appimagetool
        return
    fi
    local tool="$CACHE/appimagetool-$ARCH.AppImage"
    if [[ ! -x "$tool" ]]; then
        mkdir -p "$CACHE"
        echo "==> Downloading appimagetool into $CACHE" >&2
        curl -fL --retry 3 --connect-timeout 20 -o "$tool.tmp" \
            "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$ARCH.AppImage"
        chmod +x "$tool.tmp"
        mv "$tool.tmp" "$tool"
    fi
    printf '%s\n' "$tool"
}

find_runtimefile() {
    if [[ -n "${APPIMAGE_RUNTIME:-}" ]]; then
        [[ -f "$APPIMAGE_RUNTIME" ]] || die "APPIMAGE_RUNTIME not found: $APPIMAGE_RUNTIME"
        printf '%s\n' "$APPIMAGE_RUNTIME"
        return
    fi
    local runtime="$CACHE/runtime-$ARCH"
    if [[ ! -s "$runtime" ]]; then
        mkdir -p "$CACHE"
        echo "==> Downloading AppImage runtime into $CACHE" >&2
        curl -fL --retry 3 --connect-timeout 20 -o "$runtime.tmp" \
            "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-$ARCH"
        mv "$runtime.tmp" "$runtime"
    fi
    printf '%s\n' "$runtime"
}

build_appimage() {
    command -v curl >/dev/null 2>&1 || die "curl is required to download AppImage tools"
    echo "==> Building AppImage"
    local tool runtime appdir out
    tool="$(find_appimagetool)"
    runtime="$(find_runtimefile)"
    appdir="$BUILD/$APP_ID.AppDir"
    rm -rf "$appdir"
    mkdir -p "$appdir"
    cp -a "$STAGE/usr" "$appdir/usr"
    install -Dm755 "$ROOT/packaging/appimage/AppRun" "$appdir/AppRun"
    install -Dm644 "$ROOT/assets/linux/$APP_ID.desktop" "$appdir/$APP_ID.desktop"
    install -Dm644 "$ROOT/assets/linux/icons/hicolor/512x512/apps/$APP_ID.png" \
        "$appdir/$APP_ID.png"
    cp "$appdir/$APP_ID.png" "$appdir/.DirIcon"

    out="$DIST/$APP_ID-$VERSION-$ARCH.AppImage"
    rm -f "$out"
    # AppStream metadata is validated separately with `appstreamcli validate --no-net`;
    # appimagetool's own validate-tree check does network lookups and can hang.
    if ! APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$ARCH" "$tool" --no-appstream --runtime-file "$runtime" "$appdir" "$out"; then
        die "appimagetool failed"
    fi
    chmod +x "$out"
    OUTPUTS+=("$out")
}

# ── Debian package ───────────────────────────────────────────────────────────
build_deb() {
    command -v ar >/dev/null 2>&1 || die "ar (binutils) is required to build .deb on non-Debian hosts"
    echo "==> Building Debian package"
    local root out installed_size min_glibc
    root="$BUILD/deb-root"
    out="$DIST/${APP_ID}_${VERSION}-${PKGREL}_amd64.deb"
    rm -rf "$root" "$out"
    mkdir -p "$root/DEBIAN"
    cp -a "$STAGE/." "$root/"
    install -Dm755 "$ROOT/packaging/deb/postinst" "$root/DEBIAN/postinst"
    install -Dm755 "$ROOT/packaging/deb/postrm" "$root/DEBIAN/postrm"
    installed_size="$(du -sk "$root/usr" | cut -f1)"

    # Record the real glibc symbol requirement of the packaged binary.
    min_glibc=""
    if command -v objdump >/dev/null 2>&1; then
        min_glibc="$(objdump -T "$BIN" 2>/dev/null | grep -o 'GLIBC_[0-9][0-9.]*' | sort -Vu | tail -n1 | sed 's/^GLIBC_//')"
    fi
    if [[ -z "$min_glibc" ]]; then
        min_glibc="2.39"
    fi

    cat > "$root/DEBIAN/control" <<EOF
Package: $APP_ID
Version: $VERSION-$PKGREL
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: $installed_size
Depends: libc6 (>= $min_glibc), libgcc-s1, libxcb1, libxkbcommon0, libxkbcommon-x11-0
Recommends: libvulkan1, mesa-vulkan-drivers
Suggests: docker.io | docker-ce, podman
Maintainer: 0x574859 <Hex574859@outlook.com>
Homepage: https://github.com/whynbnb/whaler
Description: Container cockpit for Docker and Podman
 Whaler is a cross-platform desktop container cockpit for Docker and Podman,
 built with Rust and GPUI. It manages containers, images, volumes, networks,
 Compose stacks, and Podman pods, with live logs, a command terminal, a
 security audit, an image update radar, and a cleanup center.
EOF
    chmod 0644 "$root/DEBIAN/control"

    printf '2.0\n' > "$BUILD/debian-binary"
    tar -C "$root" --exclude='./DEBIAN' --owner=0 --group=0 --numeric-owner \
        -czf "$BUILD/data.tar.gz" .
    tar -C "$root/DEBIAN" --owner=0 --group=0 --numeric-owner \
        -czf "$BUILD/control.tar.gz" .
    (cd "$BUILD" && ar rcD "$out" debian-binary control.tar.gz data.tar.gz)
    OUTPUTS+=("$out")
}

# ── Arch Linux package ───────────────────────────────────────────────────────
build_pacman() {
    command -v makepkg >/dev/null 2>&1 || die "makepkg is required for the pacman package"
    echo "==> Building pacman package"
    local work src_tar
    command -v git >/dev/null 2>&1 || die "git is required to stage the pacman source archive"
    work="$BUILD/arch"
    src_tar="$work/$APP_ID-$VERSION.tar.gz"
    rm -rf "$work"
    mkdir -p "$work/src/$APP_ID-$VERSION"

    # Package the working tree (tracked + untracked, excluding ignored build output).
    (
        cd "$ROOT"
        git ls-files -z --cached --others --exclude-standard |
            while IFS= read -r -d '' path; do
                if [[ -e "$path" ]]; then
                    printf '%s\0' "$path"
                fi
            done |
            tar --null -T - -cf - |
            tar -C "$work/src/$APP_ID-$VERSION" -xf -
    )
    tar -C "$work/src" -czf "$src_tar" "$APP_ID-$VERSION"
    rm -rf "$work/src"

    sed -e "s/^pkgver=.*/pkgver=$VERSION/" \
        -e "s/^pkgrel=.*/pkgrel=$PKGREL/" \
        "$ROOT/packaging/arch/PKGBUILD" > "$work/PKGBUILD"

    (cd "$work" && makepkg --force --noconfirm --cleanbuild)
    local pkg
    pkg="$(ls "$work/$APP_ID-$VERSION-$PKGREL-$ARCH.pkg.tar."*)"
    cp "$pkg" "$DIST/"
    OUTPUTS+=("$DIST/$(basename "$pkg")")
}

want appimage && build_appimage
want deb && build_deb
want pacman && build_pacman

rm -rf "$BUILD"
echo
echo "==> Release artifacts in $DIST"
for output in "${OUTPUTS[@]}"; do
    printf '  %s (%s)\n' "$(basename "$output")" "$(du -h "$output" | cut -f1)"
done
if command -v sha256sum >/dev/null 2>&1; then
    (cd "$DIST" && sha256sum "$APP_ID"-* "$APP_ID"_* > SHA256SUMS)
    echo "==> Checksums written to dist/SHA256SUMS"
fi
