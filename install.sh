#!/bin/bash
# TortoiseGit Linux Installation Script
# Installs icons, command script, and desktop file

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_header() {
    echo "==================================="
    echo "TortoiseGit Linux Installer"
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
    ICON_DIR="$HOME/.local/share/icons"
    BIN_DIR="$HOME/.local/bin"
    SERVICEMENUS_DIR="$HOME/.local/share/kio/servicemenus"
    USE_SUDO=""
elif [[ "$scope_choice" == "2" ]]; then
    # System-wide installation
    ICON_DIR="/usr/share/icons"
    BIN_DIR="/usr/bin"
    SERVICEMENUS_DIR="/usr/share/kio/servicemenus"
    USE_SUDO="sudo"
else
    print_error "Invalid choice"
    exit 1
fi

print_header
print_info "Installation scope: $([ "$scope_choice" == "1" ] && echo "User-only" || echo "System-wide")"
print_info "Icon directory: $ICON_DIR"
print_info "Bin directory: $BIN_DIR"
print_info "Service menus directory: $SERVICEMENUS_DIR"

# Get script location
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Install icons
print_info "Installing icons..."
if [[ -d "$SCRIPT_DIR/usr/share/icons/hicolor" ]]; then
    $USE_SUDO mkdir -p "$ICON_DIR/hicolor"
    $USE_SUDO cp -r "$SCRIPT_DIR/usr/share/icons/hicolor"/* "$ICON_DIR/hicolor/"
    print_success "Icons installed to $ICON_DIR/hicolor/"
    
    # Update icon cache
    if command -v gtk-update-icon-cache &> /dev/null; then
        $USE_SUDO gtk-update-icon-cache -f "$ICON_DIR/hicolor" 2>/dev/null || true
        print_success "Icon cache updated"
    fi
else
    print_error "Icon directory not found in project"
fi

# Install command script
print_info "Installing tortoiseGitCmd script..."
mkdir -p "$BIN_DIR"
cp "$SCRIPT_DIR/usr/bin/tortoiseGitCmd" "$BIN_DIR/tortoiseGitCmd"
chmod +x "$BIN_DIR/tortoiseGitCmd"
print_success "Command script installed to $BIN_DIR/tortoiseGitCmd"

# Install desktop file
print_info "Installing desktop service menu..."
mkdir -p "$SERVICEMENUS_DIR"
cp "$SCRIPT_DIR/usr/share/kio/servicemenus/tortoiseGit.desktop" "$SERVICEMENUS_DIR/tortoiseGit.desktop"
chmod +x "$SERVICEMENUS_DIR/tortoiseGit.desktop"
print_success "Desktop file installed to $SERVICEMENUS_DIR/tortoiseGit.desktop"

echo ""
print_success "Installation complete!"
print_info "Right-click on a folder in Dolphin to access TortoiseGit menu"