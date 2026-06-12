#!/usr/bin/env bash
# install.sh - Terminal Kit installer (Arch Linux)
# Handles root vs non-root, missing sudo, missing git, bare installs
# Usage: bash install.sh [-y]

# ------------------------------------------------------------------------------
# Safety: don't use set -e globally - we handle errors ourselves so one
# failed optional install doesn't abort the whole script
# ------------------------------------------------------------------------------

# ==============================================================================
# Colors
# ==============================================================================
_b="\033[1m"
_r="\033[0m"
_g="\033[1;32m"
_c="\033[0;36m"
_y="\033[1;33m"
_red="\033[0;31m"

ok()   { echo -e "${_g}✓${_r} $1"; }
info() { echo -e "${_c}→${_r} $1"; }
warn() { echo -e "${_y}!${_r} $1"; }
fail() { echo -e "${_red}✘${_r} $1"; exit 1; }
ask()  { echo -e "\n${_y}?${_r} $1"; }
header() { echo -e "\n${_b}$1${_r}"; }

# ==============================================================================
# Privilege helper
# On a fresh Arch install you may be root. On a configured system you're a
# normal user with sudo. This wrapper handles both without hardcoding sudo.
# ==============================================================================
PRIV=""
setup_priv() {
  if [ "$(id -u)" -eq 0 ]; then
    PRIV=""
    ok "Running as root"
  elif command -v sudo >/dev/null 2>&1; then
    PRIV="sudo"
    ok "sudo available"
  elif command -v doas >/dev/null 2>&1; then
    PRIV="doas"
    ok "doas available"
  else
    warn "No sudo or doas found and not root."
    warn "Some installs may fail. Consider running as root or installing sudo first."
    warn "  pacman -S sudo   OR   su -c 'bash install.sh'"
    PRIV=""
  fi
}

# ==============================================================================
# Detect distro + set package manager vars
# ==============================================================================
PKG_MANAGER=""
PKG_INSTALL=""
PKG_UPDATE=""

detect_distro() {
  if ! command -v pacman >/dev/null 2>&1; then
    fail "This kit is built for Arch Linux, but pacman was not found. Exiting."
  fi

  PKG_MANAGER="pacman"
  PKG_UPDATE="$PRIV pacman -Sy --noconfirm"
  PKG_INSTALL="$PRIV pacman -S --noconfirm --needed"

  # Read distro name nicely
  DISTRO_NAME="Unknown"
  if [ -f /etc/os-release ]; then
    DISTRO_NAME=$(grep ^PRETTY_NAME /etc/os-release | cut -d= -f2 | tr -d '"')
  fi

  ok "Distro: $DISTRO_NAME"
  ok "Package manager: $PKG_MANAGER"
}

# ==============================================================================
# Package name mapping
# A few tools have a different package name than their command on Arch.
# Usage: pkg_name <canonical_name>
# ==============================================================================
pkg_name() {
  local tool="$1"
  case "$tool" in
    tldr)        echo "tealdeer" ;;
    taskwarrior) echo "task" ;;
    *)           echo "$tool" ;;
  esac
}

# ==============================================================================
# Install a single package
# Usage: install_pkg <canonical_name> [display_label] [check_binary]
# check_binary lets you override what binary to check for (e.g. fd vs fdfind)
# ==============================================================================
install_pkg() {
  local tool="$1"
  local label="${2:-$tool}"
  local check_bin="${3:-$tool}"
  local pkg
  pkg=$(pkg_name "$tool")

  if command -v "$check_bin" >/dev/null 2>&1; then
    ok "$label already installed"
    return 0
  fi

  info "Installing $label..."
  if $PKG_INSTALL "$pkg" >/dev/null 2>&1; then
    ok "$label installed"
  else
    warn "Could not install $label - skipping (you can install it later: $PKG_INSTALL $pkg)"
    return 1
  fi
}

# ==============================================================================
# Bootstrap: ensure bare minimum exists before anything else
# On a fresh Arch install you may not even have git or curl
# ==============================================================================
bootstrap() {
  header "Bootstrap"

  # Ensure package list is fresh first
  info "Syncing package lists..."
  $PKG_UPDATE >/dev/null 2>&1 && ok "Package lists synced" || warn "Package sync failed - continuing anyway"

  # curl is needed for starship and font installs
  install_pkg curl "curl"

  # git is needed to clone the kit if they don't have it
  install_pkg git "git"

  # openssh is needed for git over SSH, remote access, and GitHub
  install_pkg openssh "openssh" ssh

  # bash-completion improves tab completion significantly
  install_pkg bash-completion "bash-completion" bash-completion || true
}

# ==============================================================================
# Core tools
# ==============================================================================
install_core() {
  header "Core tools"

  install_pkg fzf   "fzf (fuzzy search)"
  install_pkg htop  "htop (process monitor)"
  install_pkg tree  "tree (directory viewer)"
  install_pkg unzip "unzip"

  # tldr - plain english man pages
  local tldr_pkg
  tldr_pkg=$(pkg_name tldr)
  if ! command -v tldr >/dev/null 2>&1 && ! command -v tealdeer >/dev/null 2>&1; then
    info "Installing tldr (plain-english man pages)..."
    $PKG_INSTALL "$tldr_pkg" >/dev/null 2>&1 && ok "tldr installed" || warn "tldr unavailable - skip"
  else
    ok "tldr already installed"
  fi

  # bat - better cat with syntax highlighting (nice for beginners)
  install_pkg bat "bat (better cat)" bat || true

  # glow - beautiful markdown renderer (makes docs/ actually readable)
  install_pkg glow "glow (markdown reader)" glow || true

  # wget - download files (more intuitive than curl for beginners)
  install_pkg wget "wget (file downloader)" wget || true

  # ncdu - interactive disk usage viewer
  install_pkg ncdu "ncdu (disk usage viewer)" ncdu || true

  # rsync - file sync and backup
  install_pkg rsync "rsync (sync & backup)" rsync || true

  # fastfetch - beautiful system info display
  install_pkg fastfetch "fastfetch (system info)" fastfetch || true

  # qalculate - powerful terminal calculator
  if ! command -v qalc >/dev/null 2>&1; then
    info "Installing qalc (calculator)..."
    $PKG_INSTALL qalculate-gtk >/dev/null 2>&1 && ok "qalc installed" || \
      $PKG_INSTALL libqalculate >/dev/null 2>&1 && ok "qalc installed" || \
      warn "qalc unavailable - skip"
  else
    ok "qalc already installed"
  fi
}

# ==============================================================================
# Starship prompt
# ==============================================================================
install_starship() {
  header "Starship prompt"

  if command -v starship >/dev/null 2>&1; then
    ok "Starship already installed ($(starship --version 2>/dev/null | head -1))"
    return
  fi

  # Prefer pacman on Arch - keeps it in the package manager
  info "Installing Starship via pacman..."
  $PKG_INSTALL starship >/dev/null 2>&1 && ok "Starship installed" && return

  # Fallback: official install script
  info "Installing Starship via install script..."
  if curl -sS https://starship.rs/install.sh | sh -s -- -y >/dev/null 2>&1; then
    ok "Starship installed"
  else
    warn "Starship install failed. Install manually: https://starship.rs"
  fi
}

# ==============================================================================
# Deploy config files
# ==============================================================================
deploy_configs() {
  header "Config files"

  local script_dir
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

  # .bashrc
  if [ -f "$script_dir/configs/.bashrc" ]; then
    if [ -f "$HOME/.bashrc" ]; then
      local bak="$HOME/.bashrc.bak.$(date +%s)"
      cp "$HOME/.bashrc" "$bak"
      warn "Existing .bashrc backed up to $bak"
    fi
    cp "$script_dir/configs/.bashrc" "$HOME/.bashrc"
    ok "~/.bashrc deployed"
  else
    warn "configs/.bashrc not found - skipping"
  fi

  # starship.toml
  mkdir -p "$HOME/.config"
  if [ -f "$script_dir/configs/starship.toml" ]; then
    cp "$script_dir/configs/starship.toml" "$HOME/.config/starship.toml"
    ok "~/.config/starship.toml deployed"
  else
    warn "configs/starship.toml not found - skipping"
  fi

  # newsboat starter feeds (only if newsboat urls don't already exist)
  if [ -f "$script_dir/configs/newsboat/urls" ]; then
    if [ ! -f "$HOME/.newsboat/urls" ]; then
      mkdir -p "$HOME/.newsboat"
      cp "$script_dir/configs/newsboat/urls" "$HOME/.newsboat/urls"
      ok "~/.newsboat/urls deployed (starter RSS feeds)"
    else
      ok "~/.newsboat/urls already exists - not overwriting"
    fi
  fi

  # aerc config example (reference only - not auto-applied)
  if [ -f "$script_dir/configs/aerc/accounts.conf.example" ]; then
    mkdir -p "$HOME/.config/aerc"
    cp "$script_dir/configs/aerc/accounts.conf.example" "$HOME/.config/aerc/accounts.conf.example"
    ok "~/.config/aerc/accounts.conf.example deployed (edit to set up email)"
  fi

  # theme packs — deploy loader + all packs so `theme` command works after install
  if [ -d "$script_dir/themes" ]; then
    mkdir -p "$HOME/.config/tmkit/themes"
    cp "$script_dir/themes/theme.sh" "$HOME/.config/tmkit/theme.sh"
    for _pack in "$script_dir/themes/"*.sh; do
      [ "$(basename "$_pack")" = "theme.sh" ] && continue
      cp "$_pack" "$HOME/.config/tmkit/themes/"
    done
    ok "Theme packs deployed — run 'theme list' to see options"
  fi

  # user settings — created once, NEVER overwritten so your customizations
  # (aliases, editor, tip frequency) survive every reinstall/upgrade of the kit
  mkdir -p "$HOME/.config/tmkit"
  if [ ! -f "$HOME/.config/tmkit/user.sh" ]; then
    cat > "$HOME/.config/tmkit/user.sh" << 'USEREOF'
# ~/.config/tmkit/user.sh — your personal terminal settings
# Sourced by ~/.bashrc on startup. The installer NEVER overwrites this file,
# so anything here survives reinstalls and upgrades of the kit.
# 'customize' writes here automatically — or edit it by hand.
USEREOF
    ok "~/.config/tmkit/user.sh created — your settings are safe from reinstalls"
  else
    ok "~/.config/tmkit/user.sh kept — existing settings preserved"
  fi
}

# ==============================================================================
# Optional installs
# ==============================================================================

install_neovim() {
  if command -v nvim >/dev/null 2>&1; then
    ok "Neovim already installed"
    return
  fi
  info "Installing Neovim..."
  if $PKG_INSTALL neovim >/dev/null 2>&1; then
    ok "Neovim installed"
    if _ask_yn "Install LazyVim config? (recommended for beginners - gives you a VS Code-like setup) [y/N]"; then
      [ -d "$HOME/.config/nvim" ] && mv "$HOME/.config/nvim" "$HOME/.config/nvim.bak.$(date +%s)"
      git clone --depth 1 https://github.com/LazyVim/starter "$HOME/.config/nvim" >/dev/null 2>&1 \
        && rm -rf "$HOME/.config/nvim/.git" \
        && ok "LazyVim installed - run 'nvim' and wait for plugins to install" \
        || warn "LazyVim clone failed - run nvim manually to set up"
    fi
  else
    warn "Neovim install failed"
  fi
}

install_taskwarrior() {
  if command -v task >/dev/null 2>&1; then
    ok "Taskwarrior already installed"
    return
  fi
  local pkg
  pkg=$(pkg_name taskwarrior)
  info "Installing Taskwarrior..."
  $PKG_INSTALL "$pkg" >/dev/null 2>&1 && ok "Taskwarrior installed" || warn "Taskwarrior install failed"
}

install_lazygit() {
  if command -v lazygit >/dev/null 2>&1; then
    ok "Lazygit already installed"
    return
  fi

  info "Installing Lazygit via pacman..."
  $PKG_INSTALL lazygit >/dev/null 2>&1 && ok "Lazygit installed" && return

  # Fallback: prebuilt binary from GitHub releases
  info "Installing Lazygit from GitHub releases..."
  local version
  version=$(curl -s https://api.github.com/repos/jesseduffield/lazygit/releases/latest \
    | grep tag_name | cut -d'"' -f4 | tr -d v)
  if [ -z "$version" ]; then
    warn "Could not fetch Lazygit version - skipping"
    return
  fi
  local url="https://github.com/jesseduffield/lazygit/releases/download/v${version}/lazygit_${version}_Linux_x86_64.tar.gz"
  local tmp
  tmp=$(mktemp -d)
  curl -sLo "$tmp/lg.tar.gz" "$url" \
    && tar -xf "$tmp/lg.tar.gz" -C "$tmp" lazygit \
    && $PRIV install "$tmp/lazygit" -D -t /usr/local/bin/ \
    && ok "Lazygit installed" \
    || warn "Lazygit install failed"
  rm -rf "$tmp"
}

install_nvm() {
  if [ -d "$HOME/.nvm" ]; then
    ok "NVM already installed"
    return
  fi
  info "Installing NVM..."
  curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash >/dev/null 2>&1 \
    && ok "NVM installed - run 'nvm install --lts' after reloading shell" \
    || warn "NVM install failed"
}

install_font() {
  if fc-list 2>/dev/null | grep -qi "JetBrainsMono"; then
    ok "JetBrains Mono Nerd Font already installed"
    return
  fi

  # fontconfig might not exist on a bare install
  if ! command -v fc-cache >/dev/null 2>&1; then
    $PKG_INSTALL fontconfig >/dev/null 2>&1
  fi

  info "Downloading JetBrains Mono Nerd Font..."
  local font_dir="$HOME/.local/share/fonts/JetBrainsMono"
  mkdir -p "$font_dir"
  local tmp
  tmp=$(mktemp -d)
  curl -sL "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/JetBrainsMono.zip" \
    -o "$tmp/JetBrainsMono.zip" \
    && unzip -q "$tmp/JetBrainsMono.zip" -d "$tmp/fonts" \
    && find "$tmp/fonts" -name "*.ttf" -exec cp {} "$font_dir/" \; \
    && fc-cache -fq \
    && ok "JetBrains Mono Nerd Font installed" \
    || warn "Font install failed - get it manually: https://www.nerdfonts.com"
  rm -rf "$tmp"
}

# ==============================================================================
# Daily-life tools
# ==============================================================================

install_aerc() {
  if command -v aerc >/dev/null 2>&1; then ok "aerc already installed"; return; fi
  info "Installing aerc (email client)..."
  $PKG_INSTALL aerc >/dev/null 2>&1 \
    && ok "aerc installed — run 'aerc' to set up your email account" \
    || warn "aerc install failed"
}

install_cmus() {
  if command -v cmus >/dev/null 2>&1; then ok "cmus already installed"; return; fi
  info "Installing cmus (music player)..."
  $PKG_INSTALL cmus >/dev/null 2>&1 \
    && ok "cmus installed — run 'music' to open it" \
    || warn "cmus install failed"
}

install_newsboat() {
  if command -v newsboat >/dev/null 2>&1; then ok "newsboat already installed"; return; fi
  info "Installing newsboat (RSS/news reader)..."
  $PKG_INSTALL newsboat >/dev/null 2>&1 \
    && ok "newsboat installed — run 'news' to open it  |  add feeds: ~/.newsboat/urls" \
    || warn "newsboat install failed"
}

install_calcurse() {
  if command -v calcurse >/dev/null 2>&1; then ok "calcurse already installed"; return; fi
  info "Installing calcurse (calendar & tasks)..."
  $PKG_INSTALL calcurse >/dev/null 2>&1 \
    && ok "calcurse installed — run 'calendar' to open it" \
    || warn "calcurse install failed"
}

# ==============================================================================
# tkkit suite — tkcal and tknotes (Rust, built from source)
# ==============================================================================
_ensure_rust() {
  if command -v cargo >/dev/null 2>&1; then return 0; fi
  info "Rust not found. Installing via rustup..."
  if curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path >/dev/null 2>&1; then
    # Source cargo env for this session
    # shellcheck disable=SC1090
    source "$HOME/.cargo/env" 2>/dev/null || export PATH="$HOME/.cargo/bin:$PATH"
    ok "Rust installed"
    return 0
  else
    warn "Rust install failed — cannot build tkkit apps"
    return 1
  fi
}

install_tkcal() {
  if command -v tkcal >/dev/null 2>&1; then ok "tkcal already installed"; return; fi

  local script_dir
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  local src="$script_dir/tkcal"

  if [ ! -f "$src/Cargo.toml" ]; then
    warn "tkcal source not found at $src — skipping"
    return 1
  fi

  _ensure_rust || return 1

  info "Building tkcal (terminal calendar)..."
  if (cd "$src" && cargo build --release >/dev/null 2>&1); then
    $PRIV install -m 755 "$src/target/release/tkcal" /usr/local/bin/tkcal
    ok "tkcal installed — run 'tkcal' to open your calendar"
  else
    warn "tkcal build failed — run 'cargo build --release' in $src manually"
    return 1
  fi
}

install_tknotes() {
  if command -v tknotes >/dev/null 2>&1; then ok "tknotes already installed"; return; fi

  local script_dir
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  local src="$script_dir/tknotes"

  if [ ! -f "$src/Cargo.toml" ]; then
    warn "tknotes source not found at $src — skipping"
    return 1
  fi

  _ensure_rust || return 1

  info "Building tknotes (terminal notes)..."
  if (cd "$src" && cargo build --release >/dev/null 2>&1); then
    $PRIV install -m 755 "$src/target/release/tknotes" /usr/local/bin/tknotes
    ok "tknotes installed — run 'tknotes' to open your notes"
  else
    warn "tknotes build failed — run 'cargo build --release' in $src manually"
    return 1
  fi
}

install_yazi() {
  if command -v yazi >/dev/null 2>&1; then ok "yazi already installed"; return; fi
  info "Installing yazi (visual file manager)..."
  $PKG_INSTALL yazi >/dev/null 2>&1 \
    && ok "yazi installed — run 'files' to open it" \
    || warn "yazi install failed"
}

install_zathura() {
  if command -v zathura >/dev/null 2>&1; then ok "zathura already installed"; return; fi
  info "Installing zathura (PDF reader)..."
  $PKG_INSTALL zathura zathura-pdf-mupdf >/dev/null 2>&1 \
    && ok "zathura installed — run 'zathura file.pdf' to open a PDF" \
    || warn "zathura install failed (requires desktop environment to display)"
}

install_w3m() {
  if command -v w3m >/dev/null 2>&1; then ok "w3m already installed"; return; fi
  info "Installing w3m (text web browser)..."
  $PKG_INSTALL w3m >/dev/null 2>&1 \
    && ok "w3m installed — run 'w3m https://example.com' to browse" \
    || warn "w3m install failed"
}

install_mpv() {
  if command -v mpv >/dev/null 2>&1; then ok "mpv already installed"; return; fi
  info "Installing mpv (video & audio player)..."
  $PKG_INSTALL mpv >/dev/null 2>&1 \
    && ok "mpv installed — run 'vid <file>' or 'mpv <file>' to play anything" \
    || warn "mpv install failed"
}

install_ytdlp() {
  if command -v yt-dlp >/dev/null 2>&1; then ok "yt-dlp already installed"; return; fi
  info "Installing yt-dlp (YouTube/video downloader)..."
  $PKG_INSTALL yt-dlp >/dev/null 2>&1 \
    && ok "yt-dlp installed — run 'yt-dlp <url>' to download any video or audio" \
    || warn "yt-dlp install failed"
}

install_ncspot() {
  if command -v ncspot >/dev/null 2>&1; then ok "ncspot already installed"; return; fi
  info "Installing ncspot (Spotify TUI)..."
  $PKG_INSTALL ncspot >/dev/null 2>&1 \
    && ok "ncspot installed — run 'ncspot' and log in with your Spotify account" \
    || warn "ncspot install failed"
}

install_ddgr() {
  if command -v ddgr >/dev/null 2>&1; then ok "ddgr already installed"; return; fi
  info "Installing ddgr (DuckDuckGo terminal search)..."
  $PKG_INSTALL ddgr >/dev/null 2>&1 \
    && ok "ddgr installed — run 'web linux tips' or 'ddgr <query>'" \
    || warn "ddgr install failed"
}

install_tuir() {
  if command -v tuir >/dev/null 2>&1; then ok "tuir already installed"; return; fi
  info "Installing tuir (Reddit TUI)..."
  # tuir is in the AUR on Arch — try yay first, fall back to pip
  if command -v yay >/dev/null 2>&1; then
    yay -S --noconfirm tuir >/dev/null 2>&1 \
      && ok "tuir installed via yay — run 'tuir' or 'reddit'" \
      || warn "tuir install failed via yay"
  elif command -v pip3 >/dev/null 2>&1; then
    pip3 install --user tuir >/dev/null 2>&1 \
      && ok "tuir installed via pip — run 'tuir' or 'reddit'" \
      || warn "tuir install failed via pip"
  else
    warn "tuir requires yay (AUR) or pip. Install yay: https://github.com/Jguer/yay"
  fi
}

install_pass() {
  if command -v pass >/dev/null 2>&1; then ok "pass already installed"; return; fi
  info "Installing pass (password manager)..."
  $PKG_INSTALL pass >/dev/null 2>&1 \
    && ok "pass installed — run 'pass init <your-email>' to set it up" \
    || warn "pass install failed"
}

# ==============================================================================
# Web browsers — text-based (lynx) and block-based (browsh, carbonyl)
# ==============================================================================
install_lynx() {
  if command -v lynx >/dev/null 2>&1; then ok "lynx already installed"; return; fi
  info "Installing lynx (classic text web browser)..."
  $PKG_INSTALL lynx >/dev/null 2>&1 \
    && ok "lynx installed — run 'lynx example.com' to browse" \
    || warn "lynx install failed"
}

install_browsh() {
  if command -v browsh >/dev/null 2>&1; then ok "browsh already installed"; return; fi

  # browsh renders pages by driving a real Firefox in the background
  if ! command -v firefox >/dev/null 2>&1; then
    info "browsh needs Firefox — installing it first..."
    $PKG_INSTALL firefox >/dev/null 2>&1 || warn "firefox install failed (browsh needs it to render pages)"
  fi

  # Prefer the AUR build if yay is available
  if command -v yay >/dev/null 2>&1; then
    info "Installing browsh via yay (AUR)..."
    yay -S --noconfirm browsh >/dev/null 2>&1 && ok "browsh installed — run 'browsh'" && return
  fi

  # Fallback: prebuilt binary from GitHub releases
  info "Installing browsh from GitHub releases..."
  local version
  version=$(curl -s https://api.github.com/repos/browsh-org/browsh/releases/latest \
    | grep tag_name | cut -d'"' -f4 | tr -d v)
  if [ -z "$version" ]; then
    warn "Could not fetch browsh version — install manually: https://www.brow.sh"
    return
  fi
  local url="https://github.com/browsh-org/browsh/releases/download/v${version}/browsh_${version}_linux_amd64"
  local tmp
  tmp=$(mktemp -d)
  curl -sLo "$tmp/browsh" "$url" \
    && $PRIV install "$tmp/browsh" -D -t /usr/local/bin/ \
    && ok "browsh installed — run 'browsh'" \
    || warn "browsh install failed — see https://www.brow.sh"
  rm -rf "$tmp"
}

install_carbonyl() {
  if command -v carbonyl >/dev/null 2>&1; then ok "carbonyl already installed"; return; fi
  info "Installing carbonyl (Chromium-based block browser)..."
  # carbonyl has no stable per-arch release binary; AUR or Docker is the
  # reliable path. A hard-coded release URL would silently break over time.
  if command -v yay >/dev/null 2>&1; then
    yay -S --noconfirm carbonyl >/dev/null 2>&1 \
      && ok "carbonyl installed — run 'carbonyl example.com'" && return
    warn "carbonyl install via yay failed"
  fi
  warn "carbonyl: install via AUR ('yay -S carbonyl') or Docker — https://github.com/fathyb/carbonyl"
}

# ==============================================================================
# Writing & study tools
# ==============================================================================
install_pandoc() {
  if command -v pandoc >/dev/null 2>&1; then ok "pandoc already installed"; return; fi
  info "Installing pandoc (convert notes: markdown → PDF / Word)..."
  $PKG_INSTALL pandoc >/dev/null 2>&1 \
    && ok "pandoc installed — 'pandoc notes.md -o notes.pdf'" \
    || warn "pandoc install failed"
}

install_poppler() {
  if command -v pdftotext >/dev/null 2>&1; then ok "poppler (pdftotext) already installed"; return; fi
  info "Installing poppler (read PDFs in the terminal)..."
  $PKG_INSTALL poppler >/dev/null 2>&1 \
    && ok "poppler installed — 'pdftotext file.pdf - | less' to read a PDF" \
    || warn "poppler install failed"
}

install_aspell() {
  if command -v aspell >/dev/null 2>&1; then ok "aspell already installed"; return; fi
  info "Installing aspell (spell-checker for essays)..."
  $PKG_INSTALL aspell aspell-en >/dev/null 2>&1 \
    && ok "aspell installed — 'aspell check essay.txt' to spell-check" \
    || warn "aspell install failed"
}

install_wl_clipboard() {
  if command -v wl-copy >/dev/null 2>&1; then ok "wl-clipboard already installed"; return; fi
  info "Installing wl-clipboard (clipboard for Wayland)..."
  $PKG_INSTALL wl-clipboard >/dev/null 2>&1 \
    && ok "wl-clipboard installed — use 'clip' to copy, 'paste' to paste" \
    || warn "wl-clipboard install failed"
}

install_chafa() {
  if command -v chafa >/dev/null 2>&1; then ok "chafa already installed"; return; fi
  info "Installing chafa (image viewer for the terminal)..."
  $PKG_INSTALL chafa >/dev/null 2>&1 \
    && ok "chafa installed — run 'chafa photo.jpg' to view images in the terminal" \
    || warn "chafa install failed"
}

# ==============================================================================
# install_themes — interactive theme picker using the deployed theme system
# ==============================================================================
install_themes() {
  if [ ! -f "$HOME/.config/tmkit/theme.sh" ]; then
    warn "Theme system not deployed — skipping (deploy_configs must run first)"
    return
  fi

  # shellcheck disable=SC1090
  source "$HOME/.config/tmkit/theme.sh"

  echo ""
  echo -e "  ${_b}Available themes:${_r}"
  echo ""
  _theme_list_all
  echo ""

  read -rp "  Enter theme slug to apply (or Enter to skip): " _tslug
  if [ -z "$_tslug" ]; then
    echo "  Skipped — run 'theme list' anytime to apply a theme later."
    return
  fi

  _theme_apply "$_tslug"
  unset _tslug
}

# ==============================================================================
_ask_yn() {
  # Usage: _ask_yn "prompt text" && <command>
  # With -y flag, auto-accepts and skips the prompt
  if $YES_ALL; then
    return 0
  fi
  ask "$1"
  read -r choice
  [[ "$choice" =~ ^[Yy]$ ]]
}

optional_installs() {
  if $YES_ALL; then
    info "Running with -y: installing all optional add-ons automatically"
  else
    echo -e "  These are recommended but not required."
  fi

  header "Development tools"
  _ask_yn "Install Neovim? (modern text editor - replaces nano) [y/N]" && install_neovim
  _ask_yn "Install Lazygit? (visual git interface - great for beginners) [y/N]" && install_lazygit
  _ask_yn "Install NVM? (Node.js version manager - needed for JS/web dev) [y/N]" && install_nvm

  header "Daily life"
  echo -e "  ${_c}Everything you need to use your computer without a browser.${_r}"
  echo ""

  _ask_yn "Install aerc? (email client - read/send email in the terminal) [y/N]" && install_aerc
  _ask_yn "Install cmus? (music player - plays mp3, flac, ogg and more) [y/N]" && install_cmus
  _ask_yn "Install newsboat? (RSS reader - follow news, blogs, YouTube channels) [y/N]" && install_newsboat
  _ask_yn "Install tkcal? (terminal calendar with Google sync config — built-in tkkit app) [y/N]" && install_tkcal
  _ask_yn "Install tknotes? (terminal notes with wikilinks and daily notes — built-in tkkit app) [y/N]" && install_tknotes
  _ask_yn "Install calcurse? (alternative calendar + task manager) [y/N]" && install_calcurse
  _ask_yn "Install yazi? (visual file manager with image previews) [y/N]" && install_yazi
  _ask_yn "Install zathura? (PDF reader - requires a desktop environment) [y/N]" && install_zathura

  header "Web browsers"
  echo -e "  ${_c}Text browsers are fast & private; block browsers render real pages in colour.${_r}"
  echo ""

  _ask_yn "Install w3m? (lightweight text web browser) [y/N]" && install_w3m
  _ask_yn "Install lynx? (classic text web browser) [y/N]" && install_lynx
  _ask_yn "Install browsh? (renders full web pages as colour blocks - needs Firefox) [y/N]" && install_browsh
  _ask_yn "Install carbonyl? (Chromium in the terminal - images, video, the lot) [y/N]" && install_carbonyl
  _ask_yn "Install ddgr? (DuckDuckGo search - search the web without a browser, no tracking) [y/N]" && install_ddgr
  _ask_yn "Install tuir? (Reddit TUI - browse Reddit in the terminal) [y/N]" && install_tuir
  _ask_yn "Install mpv? (video & audio player - plays almost any file or URL) [y/N]" && install_mpv
  _ask_yn "Install yt-dlp? (download YouTube videos, podcasts, audio) [y/N]" && install_ytdlp
  _ask_yn "Install ncspot? (Spotify TUI - needs a Spotify account) [y/N]" && install_ncspot

  header "Writing & study"
  echo -e "  ${_c}Capture notes, read PDFs, and turn your writing into shareable documents.${_r}"
  echo ""

  _ask_yn "Install pandoc? (convert notes: markdown → PDF / Word for assignments) [y/N]" && install_pandoc
  _ask_yn "Install poppler? (pdftotext - read PDFs in the terminal, no GUI) [y/N]" && install_poppler
  _ask_yn "Install aspell? (spell-check your essays and notes) [y/N]" && install_aspell

  header "Security"
  _ask_yn "Install pass? (password manager - encrypted, yours forever) [y/N]" && install_pass
  _ask_yn "Install wl-clipboard? (clipboard integration for Wayland) [y/N]" && install_wl_clipboard
  _ask_yn "Install chafa? (view images directly in the terminal - genuinely magical) [y/N]" && install_chafa

  header "Tasks & fonts"
  _ask_yn "Install Taskwarrior? (powerful terminal to-do list) [y/N]" && install_taskwarrior
  _ask_yn "Install JetBrains Mono Nerd Font? (makes prompt icons render correctly) [y/N]" && install_font

  header "Themes"
  echo -e "  Pick a color theme to apply across yazi, lazygit, starship, and taskwarrior."
  _ask_yn "Choose a theme now? [y/N]" && install_themes
}

# ==============================================================================
# Verify: quick sanity check after install
# ==============================================================================
verify() {
  header "Verification"
  local pass=0 fail=0

  check() {
    local label="$1"
    local cmd="$2"
    if command -v "$cmd" >/dev/null 2>&1; then
      ok "$label"
      ((pass++)) || true
    else
      warn "$label not found"
      ((fail++)) || true
    fi
  }

  check "bash"     "bash"
  check "curl"     "curl"
  check "git"      "git"
  check "fzf"      "fzf"
  check "htop"     "htop"
  check "starship" "starship"

  echo ""
  echo -e "  ${_g}$pass passed${_r}  ${_y}$fail missing${_r}"
}

# ==============================================================================
# Main
# ==============================================================================
YES_ALL=false

main() {
  # Parse flags
  while getopts ":y" opt; do
    case $opt in
      y) YES_ALL=true ;;
      *) ;;
    esac
  done

  clear
  echo -e "${_b}${_g}"
  echo "  ████████╗███████╗██████╗ ███╗   ███╗██╗███╗   ██╗ █████╗ ██╗"
  echo "     ██╔══╝██╔════╝██╔══██╗████╗ ████║██║████╗  ██║██╔══██╗██║"
  echo "     ██║   █████╗  ██████╔╝██╔████╔██║██║██╔██╗ ██║███████║██║"
  echo "     ██║   ██╔══╝  ██╔══██╗██║╚██╔╝██║██║██║╚██╗██║██╔══██║██║"
  echo "     ██║   ███████╗██║  ██║██║ ╚═╝ ██║██║██║ ╚████║██║  ██║███████╗"
  echo "     ╚═╝   ╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚═╝╚═╝  ╚═══╝╚═╝  ╚═╝╚══════╝"
  echo -e "${_r}"
  echo -e "  ${_b}Terminal Kit${_r} — Friendly Arch Linux from scratch"
  echo -e "  Setting up your terminal. This should only take a minute."
  echo ""

  setup_priv
  detect_distro
  bootstrap
  install_core
  install_starship
  deploy_configs
  optional_installs
  verify

  echo ""
  echo -e "${_b}${_g}╔══════════════════════════════════════════════╗${_r}"
  echo -e "${_b}${_g}║   🎉  Your terminal is ready to rock!  🎉   ║${_r}"
  echo -e "${_b}${_g}╚══════════════════════════════════════════════╝${_r}"
  echo ""
  echo -e "  Open a ${_b}new terminal${_r} (or run ${_c}source ~/.bashrc${_r}) and try:"
  echo ""
  echo -e "    ${_y}helpme${_r}           → friendly help index"
  echo -e "    ${_y}helpme daily${_r}     → email, music, news, calendar, PDFs"
  echo -e "    ${_y}helpme why${_r}       → what this is all about"
  echo -e "    ${_y}tips${_r}             → random bash tip"
  echo -e "    ${_y}sysinfo${_r}          → see your system at a glance"
  echo -e "    ${_y}customize${_r}        → make it yours"
  echo ""
  echo -e "  ${_c}Pro move:${_r} set your terminal font to 'JetBrainsMono Nerd Font'"
  echo -e "  for the best-looking prompt with icons."
  echo ""
  echo -e "  Welcome to Linux. You're going to love it. 🐧"
  echo ""
}

main "$@"
