#!/bin/bash
# togit.ai KIO Plugin Installation Script
# Installs C++ plugin, command wrapper, config library, and config files

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_header() {
    echo "==================================="
    echo "togit.ai KIO Plugin Installer"
    echo "==================================="
}

print_success() {
    echo -e "${GREEN}[✓] $1${NC}"
}

print_error() {
    echo -e "${RED}[✗] $1${NC}"
}

print_info() {
    echo -e "${YELLOW}[i] $1${NC}"
}

# Ask installation scope
echo ""
echo "Select installation scope:"
echo "  1) User-only (recommended, no sudo required)"
echo "  2) System-wide (requires sudo for system directories)"
echo ""
read -p "Choice [1]: " scope_choice
scope_choice=${scope_choice:-1}

if [[ "$scope_choice" == "1" ]]; then
    # User-only installation
    PLUGIN_DIR="$HOME/.local/lib/qt6/plugins/kf6/kfileitemaction"
    BIN_DIR="$HOME/.local/bin"
    LIB_DIR="$HOME/.local/lib"
    CONFIG_DIR="$HOME/.config/togit.ai"
    USE_SUDO=""
elif [[ "$scope_choice" == "2" ]]; then
    # System-wide installation
    PLUGIN_DIR="/usr/lib/qt6/plugins/kf6/kfileitemaction"
    BIN_DIR="/usr/bin"
    LIB_DIR="/usr/lib"
    CONFIG_DIR="/etc/xdg/togit.ai"
    USE_SUDO="sudo"
else
    print_error "Invalid choice"
    exit 1
fi

print_header
print_info "Installation scope: $([ "$scope_choice" == "1" ] && echo "User-only" || echo "System-wide")"
print_info "Plugin directory: $PLUGIN_DIR"
print_info "Bin directory: $BIN_DIR"
print_info "Library directory: $LIB_DIR"
print_info "Config directory: $CONFIG_DIR"

# Get script location
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Build togit-config (Rust) if needed
print_info "Building togit-config (Rust)..."
cd "$SCRIPT_DIR/togit-config"
if [[ ! -f "target/release/togit-config" || ! -f "target/release/libtogit_config.so" ]]; then
    cargo build --release
fi
print_success "togit-config built"

# Build C++ plugin if needed
print_info "Building C++ plugin..."
cd "$SCRIPT_DIR/lib/qt6/plugins/kf6/kio/c++"
if [[ ! -f "build/gitdolphinplugin.so" ]]; then
    mkdir -p build && cd build
    cmake ..
    make -j4
    cd ..
fi
print_success "C++ plugin built"

# Install togit-config library
print_info "Installing togit-config library..."
$USE_SUDO mkdir -p "$LIB_DIR"
$USE_SUDO cp "$SCRIPT_DIR/togit-config/target/release/libtogit_config.so" "$LIB_DIR/"
print_success "Library installed to $LIB_DIR/libtogit_config.so"

# Install togit-config binary
print_info "Installing togit-config CLI..."
mkdir -p "$BIN_DIR"
cp "$SCRIPT_DIR/togit-config/target/release/togit-config" "$BIN_DIR/togit-config"
chmod +x "$BIN_DIR/togit-config"
print_success "CLI installed to $BIN_DIR/togit-config"

# Install C++ plugin
print_info "Installing KIO plugin..."
$USE_SUDO mkdir -p "$PLUGIN_DIR"
$USE_SUDO cp "$SCRIPT_DIR/lib/qt6/plugins/kf6/kio/c++/build/gitdolphinplugin.so" "$PLUGIN_DIR/"
$USE_SUDO cp "$SCRIPT_DIR/lib/qt6/plugins/kf6/kio/c++/gitdolphinplugin.json" "$PLUGIN_DIR/"
print_success "Plugin installed to $PLUGIN_DIR"

# Install togit.ai wrapper
print_info "Installing togit.ai command wrapper..."
mkdir -p "$BIN_DIR"
$USE_SUDO rm -f "$BIN_DIR/togit.ai"
cp "$SCRIPT_DIR/usr/bin/togit.ai" "$BIN_DIR/togit.ai"
chmod +x "$BIN_DIR/togit.ai"
print_success "Command wrapper installed to $BIN_DIR/togit.ai"

# Install config files (create default JSON config if not exists)
print_info "Installing config files..."
$USE_SUDO mkdir -p "$CONFIG_DIR"
if [[ ! -f "$CONFIG_DIR/config.json" ]]; then
    print_info "Creating default config.json..."
    "$BIN_DIR/togit-config" init --force
fi
# Copy old .path files as fallback if they exist
for config in diff.path log.path revisiongraph.path tortoisegit.path menu.style; do
    if [[ -f "$SCRIPT_DIR/$config" ]]; then
        $USE_SUDO cp "$SCRIPT_DIR/$config" "$CONFIG_DIR/"
    fi
done
print_success "Config files installed to $CONFIG_DIR"

# Refresh plugin cache
print_info "Refreshing plugin cache..."
kbuildsycoca6 2>/dev/null || true
print_success "Plugin cache refreshed"

# Set QT_PLUGIN_PATH for user install
if [[ "$scope_choice" == "1" ]]; then
    print_info "For user-only install, add to ~/.bashrc or ~/.config/plasma-workspace/env/qt-plugin-path.sh:"
    echo "  export QT_PLUGIN_PATH=\"\$HOME/.local/lib/qt6/plugins:\$QT_PLUGIN_PATH\""
    print_info "Also add library path:"
    echo "  export LD_LIBRARY_PATH=\"\$HOME/.local/lib:\$LD_LIBRARY_PATH\""
fi

echo ""
print_success "Installation complete!"
print_info "Restart Dolphin: pkill dolphin && dolphin &"
print_info "Right-click on a folder/file in Dolphin to access togit.ai menu"
print_info "Run 'togit-config --help' to manage settings"