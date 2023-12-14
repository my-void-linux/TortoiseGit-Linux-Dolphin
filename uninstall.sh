#!/bin/bash
# TortoiseGit Linux Uninstallation Script
# Removes icons, command script, and desktop file

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_header() {
    echo "==================================="
    echo "TortoiseGit Linux Uninstaller"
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
    ICON_DIR="$HOME/.local/share/icons/hicolor"
    BIN_DIR="$HOME/.local/bin"
    SERVICEMENUS_DIR="$HOME/.local/share/kio/servicemenus"
    USE_SUDO=""
elif [[ "$scope_choice" == "2" ]]; then
    ICON_DIR="/usr/share/icons/hicolor"
    BIN_DIR="/usr/bin"
    SERVICEMENUS_DIR="/usr/share/kio/servicemenus"
    USE_SUDO="sudo"
else
    print_error "Invalid choice"
    exit 1
fi

print_header
print_info "Removal scope: $([ "$scope_choice" == "1" ] && echo "User-only" || echo "System-wide")"

# Remove icons
print_info "Removing icons..."
if [[ -d "$ICON_DIR" ]]; then
    # Check if there are tortoiseGit icons before removing
    if ls "$ICON_DIR"/*/*tortoise* 2>/dev/null || ls "$ICON_DIR"/*/*/*tortoise* 2>/dev/null; then
        $USE_SUDO rm -rf "$ICON_DIR"
        print_success "Icons removed from $ICON_DIR"
        
        # Update icon cache
        if command -v gtk-update-icon-cache &> /dev/null; then
            $USE_SUDO gtk-update-icon-cache -f "${ICON_DIR}/.." 2>/dev/null || true
        fi
    else
        print_info "No TortoiseGit icons found in $ICON_DIR"
    fi
else
    print_info "Icon directory not found: $ICON_DIR"
fi

# Remove command script
print_info "Removing command script..."
if [[ -f "$BIN_DIR/tortoiseGitCmd" ]]; then
    rm -f "$BIN_DIR/tortoiseGitCmd"
    print_success "Command script removed from $BIN_DIR"
else
    print_info "Command script not found: $BIN_DIR/tortoiseGitCmd"
fi

# Remove desktop file
print_info "Removing desktop service menu..."
if [[ -f "$SERVICEMENUS_DIR/tortoiseGit.desktop" ]]; then
    rm -f "$SERVICEMENUS_DIR/tortoiseGit.desktop"
    print_success "Desktop file removed from $SERVICEMENUS_DIR"
else
    print_info "Desktop file not found: $SERVICEMENUS_DIR/tortoiseGit.desktop"
fi

echo ""
print_success "Uninstallation complete!"