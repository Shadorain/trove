#!/bin/bash

set -euo pipefail

INSTALL_DIR="$HOME/.local/bin"
REPO="Shadorain/trove"

# Detect OS and Architecture
OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
    Linux)
        case "$ARCH" in
            x86_64)
                TARGET="x86_64-unknown-linux-musl" # Using musl for wider compatibility
                ;;
            aarch64)
                TARGET="aarch64-unknown-linux-musl" # Using musl for wider compatibility
                ;;
            *)
                echo "Error: Unsupported architecture for Linux: $ARCH"
                exit 1
                ;;
        esac
        ;;
    Darwin)
        case "$ARCH" in
            x86_64)
                TARGET="x86_64-apple-darwin"
                ;;
            arm64)
                TARGET="aarch64-apple-darwin"
                ;;
            *)
                echo "Error: Unsupported architecture for macOS: $ARCH"
                exit 1
                ;;
        esac
        ;;
    *)
        echo "Error: Unsupported OS: $OS"
        exit 1
        ;;
esac

# Get latest release tag
TAG=$(curl -sSL "https://api.github.com/repos/$REPO/releases/latest" | grep "tag_name" | cut -d '"' -f 4)

if [ -z "$TAG" ]; then
    echo "Error: Could not retrieve latest tag from GitHub releases."
    exit 1
fi

DOWNLOAD_URL="https://github.com/$REPO/releases/download/$TAG/trove-$TARGET"
# If platform-named binary missing, try plain "trove" (Linux x86_64 fallback)
# Proper multi-target builds are produced by .github/workflows/release.yml

echo "Downloading trove $TAG for $OS ($ARCH) from $DOWNLOAD_URL"

mktemp_cmd="mktemp"
if command -v gtemp > /dev/null; then
  mktemp_cmd="gtemp"
fi

TEMP_FILE=$($mktemp_cmd -t trove.XXXXXX)
curl -sSL "$DOWNLOAD_URL" -o "$TEMP_FILE"

mkdir -p "$INSTALL_DIR"
install -Dm 755 "$TEMP_FILE" "$INSTALL_DIR/trove"

rm "$TEMP_FILE"

echo "trove installed to $INSTALL_DIR/trove"

if ! command -v trove >/dev/null 2>&1; then
    echo ""
    echo "WARNING: trove is not in your PATH. You may need to add $INSTALL_DIR to your PATH."
    echo "         Example: export PATH="$INSTALL_DIR:\$PATH""
fi
