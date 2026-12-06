#!/bin/bash
# togit.ai KIO Plugin Uninstallation Script
# Removes C++ plugin, command wrapper, config library, and config files

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_header() {
    echo "==================================="
    echo "togit.ai KIO Plugin Uninstaller"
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

# Ask installation scope to determine what to remove
echo ""
echo "Select which installation to remove:"
echo "  1) User-only installation"
echo "  2) System-wide installation"
echo ""
read -p "Choice [1]: " scope_choice
scope_choice=${scope_choice:-1}

if [[ "$scope_choice" == "1" ]]; then
    PLUGIN_DIR="$HOME/.local/lib/qt6/plugins/kf6/kfileitemaction"
    BIN_DIR="$HOME/.local/bin"
    LIB_DIR="$HOME/.local/lib"
    CONFIG_DIR="$HOME/.config/togit.ai"
    USE_SUDO=""
elif [[ "$scope_choice" == "2" ]]; then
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
print_info "Removal scope: $([ "$scope_choice" == "1" ] && echo "User-only" || echo "System-wide")"

# Remove plugin
print_info "Removing KIO plugin..."
if [[ -f "$PLUGIN_DIR/gitdolphinplugin.so" ]]; then
    $USE_SUDO rm -f "$PLUGIN_DIR/gitdolphinplugin.so"
    $USE_SUDO rm -f "$PLUGIN_DIR/gitdolphinplugin.json"
    print_success "Plugin removed from $PLUGIN_DIR"
else
    print_info "Plugin not found: $PLUGIN_DIR"
fi

# Remove command wrappers
print_info "Removing command wrappers..."
for wrapper in togit.ai togit-config; do
    if [[ -f "$BIN_DIR/$wrapper" ]]; then
        $USE_SUDO rm -f "$BIN_DIR/$wrapper"
        print_success "Command wrapper $wrapper removed from $BIN_DIR"
    else
        print_info "Command wrapper $wrapper not found: $BIN_DIR/$wrapper"
    fi
done

# Remove library
print_info "Removing togit-config library..."
if [[ -f "$LIB_DIR/libtogit_config.so" ]]; then
    $USE_SUDO rm -f "$LIB_DIR/libtogit_config.so"
    print_success "Library removed from $LIB_DIR"
else
    print_info "Library not found: $LIB_DIR/libtogit_config.so"
fi

# Remove config files
print_info "Removing config files..."
if [[ -d "$CONFIG_DIR" ]]; then
    $USE_SUDO rm -rf "$CONFIG_DIR"
    print_success "Config directory removed: $CONFIG_DIR"
else
    print_info "Config directory not found: $CONFIG_DIR"
fi

# Refresh plugin cache
print_info "Refreshing plugin cache..."
kbuildsycoca6 2>/dev/null || true
print_success "Plugin cache refreshed"

echo ""
print_success "Uninstallation complete!"