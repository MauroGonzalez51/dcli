# dcli

**A declarative package management tool for Linux** for Arch Linux and Fedora-based distributions. Define your system in YAML or Lua, organize packages into reusable modules, and keep multiple machines in sync. Your configuration is the source of truth.

> **⚠️ BETA SOFTWARE** — Use at your own risk. Keep backups before major changes. dcli is developed by a small team with help from open-source AI models; contributions and bug reports are welcome.

> **Fork notice:** this is a fork of [theblackdon/dcli](https://gitlab.com/theblackdon/dcli) (0BSD), now maintained at [MauroGonzalez51/dcli](https://github.com/MauroGonzalez51/dcli). It is trimmed down to Arch Linux (pacman, AUR) and Fedora (dnf, COPR), plus Flatpak. Original work by Don.

---

## Contents

- [Overview](#overview)
- [Features](#features)
- [Requirements](#requirements)
- [Installation](#installation)
  - [Build from source](#build-from-source)
  - [Updating](#updating)
  - [Verify the installation](#verify-the-installation)
- [Quick start](#quick-start)
- [Configuration](#configuration)
  - [Paths and formats](#paths-and-formats)
  - [Host file reference](#host-file-reference)
  - [Modules](#modules)
  - [Directory modules](#directory-modules)
  - [Dotfiles](#dotfiles)
  - [Lua configuration](#lua-configuration)
  - [Hook behaviors](#hook-behaviors)
  - [Services](#services)
  - [Default applications](#default-applications)
  - [Theming](#theming)
  - [NVIDIA driver protection](#nvidia-driver-protection)
  - [COPR repositories](#copr-repositories)
  - [Flatpak](#flatpak)
  - [Sequential module processing](#sequential-module-processing)
  - [Backups](#backups)
- [Command reference](#command-reference)
- [Examples](#examples)
- [Multi-machine setup](#multi-machine-setup)
- [Migration](#migration)
- [Troubleshooting](#troubleshooting)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)
- [Credits](#credits)

---

## Overview

dcli manages packages and system configuration from a single declarative configuration. It supports native packages, AUR packages (on Arch), Flatpak, systemd services, default applications, dotfiles, hooks, and backups.

| Package manager | Distributions |
|---|---|
| **pacman** | Arch Linux, Manjaro, EndeavourOS, CachyOS, and other Arch-based distributions |
| **dnf** | Fedora, RHEL, CentOS, and other Fedora-based distributions |

Flatpak is optional and works alongside the native package manager.

## Features

### Package management

- **Declarative configuration** — define packages in YAML or Lua
- **Dynamic Lua configs** — hardware detection and conditional package lists
- **Module system** — reusable groups such as `gaming`, `development`, or `desktop`
- **Host-specific configuration** — share modules while keeping per-machine packages
- **Flatpak support** — app IDs, local `.flatpak` bundles, `.flatpakref` files, remotes, and locales
- **AUR support** — with `paru` or `yay` on Arch-based systems
- **COPR support** — declare Fedora COPR repositories and enable them before `dnf install`
- **Merge and prune** — capture manually installed packages and remove packages no longer declared
- **Conflict detection** — prevent conflicting modules from being enabled together

### System management

- **Systemd services** — enable/disable system and user services, or use reusable service profiles
- **Default applications** — declare browsers, editors, terminals, and custom MIME handlers
- **Dotfiles** — GNU Stow-style symlinks with conflict detection and flexible targets
- **Theming** — GTK, Qt, cursor, icon, and font settings
- **Hooks** — pre/post-install, post-disable, and update hooks with per-hook behavior
- **Backups** — configuration backups plus Timeshift/Snapper snapshots
- **Update checks** — preview native and Flatpak updates before applying them
- **NVIDIA checks** — inspect driver/kernel sync without updating
- **Git integration** — push and pull your configuration between machines
- **Build from source** — declaratively build packages with `makepkg` on Arch

### Interactive tools

The following commands use `fzf` for interactive selection:

- `dcli search` — package search with preview
- `dcli module enable` / `dcli module disable`
- `dcli service enable` / `dcli service disable`
- `dcli restore` and `dcli restore-config`
- `dcli module run-hook`
- `dcli edit`
- `dcli tui` (Overview, Modules, Packages, and Sync screens)

### Developer features

- Single self-contained Rust binary
- `--json` output on supported commands
- Config validation with `dcli validate`
- Migration from the legacy `packages/` layout
- Lua module generation helpers (`dcli generate`)

## Requirements

- Linux with systemd and `sudo`
- One of: `pacman` or `dnf`
- A recent stable Rust toolchain **only when building from source**

Optional tools enable extra features:

| Tool | Used for |
|---|---|
| `fzf` | Interactive TUI commands |
| `paru` or `yay` | AUR packages (Arch only) |
| `flatpak` | Flatpak packages |
| `timeshift` or `snapper` | System snapshots |
| `xdg-utils` | Default application handling |
| `git` | Config repository commands |

## Installation

### Build from source

```bash
git clone https://github.com/MauroGonzalez51/dcli
cd dcli
cargo build --release
sudo install -m 755 target/release/dcli /usr/local/bin/dcli
```

Build requirements:

- A recent stable Rust toolchain
- Arch: `base-devel`
- Fedora: `@development-tools` or the equivalent build tools

Optional packages:

```bash
sudo pacman -S --needed fzf flatpak timeshift xdg-utils git   # Arch
sudo dnf install fzf flatpak xdg-utils git                    # Fedora
```

### Updating

```bash
cd dcli
git pull
cargo build --release
sudo install -m 755 target/release/dcli /usr/local/bin/dcli
```

### Verify the installation

```bash
dcli --version
hash -r   # refresh the shell command cache if needed
```

## Quick start

### 1. Initialize a configuration

Choose the format you want to use:

| Command | What it creates |
|---|---|
| `dcli init` | Standard YAML configuration |
| `dcli init --adv` (or `--lua`) | Lua host configuration |
| `dcli init -b` | Bootstrap from BlackDon's config |

`dcli init` asks for a description of the machine and creates:

```text
~/.config/dcli/
├── config.yaml          # Pointer to the active host
├── hosts/
│   └── <hostname>.yaml  # Full host configuration
├── modules/
│   ├── base.yaml        # Packages included on every host
│   └── example.yaml     # Example module
├── scripts/             # Hook scripts
└── state/               # Generated state, ignored by git
```

The default config directory is `~/.config/dcli`. dcli still reads the legacy `~/.config/arch-config` directory if it exists. Override the location with `DCLI_CONFIG_DIR=/path/to/config`.

### 2. Edit the host configuration

Edit `~/.config/dcli/hosts/<hostname>.yaml`:

```yaml
host: desktop
description: My desktop computer

enabled_modules:
  - gaming
  - development

packages:
  - firefox
  - discord
  - flatpak:com.spotify.Client

exclude:
  - steam   # exclude a package pulled in by a module

module_processing: parallel
flatpak_scope: user
```

### 3. Create a module

Create `~/.config/dcli/modules/gaming.yaml`:

```yaml
description: Gaming packages

packages:
  - steam
  - lutris
  - wine
  - gamemode

post_install_hook: scripts/setup-gaming.sh
hook_behavior: ask
```

Create the hook script in `~/.config/dcli/scripts/` if you use one.

### 4. Sync the system

```bash
dcli sync --dry-run    # preview changes
dcli sync              # install missing packages, services, defaults, and dotfiles
dcli sync --prune      # also remove managed packages no longer declared
```

`--prune` removes packages that dcli manages. Native and Flatpak removals use `state/installed.yaml`, so unrelated installed packages are not touched.

`auto_prune: true` in the host config makes `dcli sync` behave like `dcli sync --prune`.

## Configuration

### Paths and formats

dcli looks for its configuration in this order:

1. `DCLI_CONFIG_DIR` environment variable
2. `ARCH_CONFIG_DIR` environment variable (legacy)
3. `~/.config/dcli` (default)
4. `~/.config/arch-config` (legacy fallback)

Use one top-level config format at a time:

- `config.yaml`
- `config.lua`

`config.yaml` and `config.lua` cannot both exist. The host file is selected by the `host` field in the pointer config and can be:

```text
hosts/<hostname>.yaml
hosts/<hostname>.lua
hosts/<hostname>/host.lua
```

`config.yaml` only needs to point at the host:

```yaml
host: myhost
package_manager: pacman   # optional; auto-detected
```

The full configuration lives in the host file. Modules can be YAML or Lua files, and formats can be mixed across modules.

### Host file reference

A complete YAML host file:

```yaml
host: desktop
description: Gaming and development desktop

# Import shared configuration files (optional)
import:
  - hosts/shared/common.yaml

# Modules enabled on this host
enabled_modules:
  - gaming
  - development

# Host-specific packages
packages:
  - firefox
  - discord
  - flatpak:com.spotify.Client
  - name: org.videolan.VLC
    type: flatpak
    remote: flathub
    languages: ["*"]

# Exclude packages from base or modules
exclude:
  - steam

# Systemd services
services:
  scope: system
  enabled:
    - bluetooth
    - sshd
  disabled:
    - cups

# Default applications
default_apps:
  scope: system
  browser: firefox
  text_editor: code
  file_manager: thunar
  terminal: kitty
  video_player: vlc
  audio_player: spotify
  image_viewer: gwenview
  pdf_viewer: okular
  mime_types:
    application/pdf: okular

# Desktop theming (optional)
theming:
  scope: user
  theme: catppuccin-mocha
  icons: tela-purple-dark
  dark_or_light: dark
  cursor:
    theme: Bibata-Modern-Ice
    size: 24
  font:
    family: JetBrainsMono Nerd Font
    size: 11
  gtk:
    decorations: true
    primary_button: "menu"
    enable_animations: true
  qt:
    backend: auto
    style: kvantum
    icon_theme: tela-purple-dark
  env_vars:
    GTK_THEME: catppuccin-mocha

# Flatpak settings
flatpak_scope: user           # "user" or "system"
flatpak_remote: flathub       # optional default remote
flatpak_languages: ["*"]      # optional; "*" installs all locales

# Fedora/dnf COPR repositories to enable before installing packages
copr_repos:
  - owner/project

# Package and module behavior
auto_prune: false             # prune removed packages on every sync
module_processing: parallel   # "parallel" or "sequential"
strict_package_order: false   # only used with sequential processing
aur_helper: paru              # Arch only; auto-detected if omitted
package_manager: pacman       # pacman or dnf; auto-detected if omitted
editor: nano                  # falls back to $EDITOR

# Sync behavior
sync_sudo: false              # run sync operations with sudo
auto_commit: false            # git commit after a successful sync

# Configuration backups
config_backups:
  enabled: true
  max_backups: 5              # 0 = unlimited

# System snapshots (Timeshift/Snapper)
system_backups:
  enabled: true
  backup_on_sync: true
  backup_on_update: true
  tool: timeshift             # timeshift or snapper
  snapper_config: root
  max_backups: 5

# Reusable service profiles (files in services/)
enabled_service_profiles: []

# Update hooks
update_hooks:
  pre_update: "scripts/pre-update.sh"
  post_update: "scripts/post-update.sh"
  behavior: ask               # ask, always, once, skip
  devel: false                # update VCS packages (-git, -svn, etc.)
  run_as_user: false

# NVIDIA driver protection (Fedora/dnf only)
nvidia:
  enabled: false
  driver: auto                # auto, akmod, kmod, dkms, proprietary
  check_updates: true
  notify: true
  # installer_path: ~/Downloads/NVIDIA-Linux-x86_64-*.run
```

### Modules

A module is a reusable package list. YAML module:

```yaml
description: Gaming packages

packages:
  - steam
  - lutris
  - wine
  - flatpak:com.spotify.Client

conflicts:
  - office-suite

pre_install_hook: scripts/pre-setup.sh
post_install_hook: scripts/setup-gaming.sh
hook_behavior: ask
```

Modules can also define:

- `services` (enabled, disabled, scope)
- `package_files` (directory modules)
- `dotfiles_sync` / `dotfiles` (directory modules)
- `author`, `version`, `category`, `tags`, `license`, `upstream_url` (optional descriptive metadata, directory modules)

Manage modules with:

```bash
dcli module list
dcli module enable gaming
dcli module enable gaming --skip-sync
dcli module disable gaming
dcli module run-hook gaming
dcli module create my-module
dcli module create my-module --lua
```

`dcli module enable` and `dcli module disable` cannot edit Lua host files automatically. For Lua, update `enabled_modules` manually.

### Directory modules

For larger modules, use a directory:

```text
modules/hyprland/
├── module.yaml
├── packages.yaml
├── wayland-tools.yaml
├── scripts/
│   └── install-hypr-dotfiles.sh
└── dotfiles/
    ├── hypr/
    └── waybar/
```

`module.yaml`:

```yaml
description: Hyprland window manager

package_files:
  - packages.yaml
  - wayland-tools.yaml

post_install_hook: scripts/install-hypr-dotfiles.sh
hook_behavior: ask

dotfiles_sync: true
```

If `package_files` is omitted, dcli automatically loads all `*.yaml` files in the module directory except `module.yaml`. A directory module can use `module.lua` or `module.yaml`; `module.lua` takes precedence.

See [docs/DIRECTORY-MODULES.md](docs/DIRECTORY-MODULES.md) for details.

### Dotfiles

Directory modules can sync dotfiles in two ways.

**Automatic sync** — every directory under `dotfiles/` is symlinked into `~/.config/`:

```yaml
dotfiles_sync: true
```

```text
modules/hyprland/
├── module.yaml
└── dotfiles/
    ├── hypr/      → ~/.config/hypr
    └── waybar/    → ~/.config/waybar
```

**Explicit sync** — map individual files or directories to custom targets:

```yaml
dotfiles:
  - source: .zshrc
    target: ~/.zshrc
  - source: .bashrc
    target: ~/.bashrc
  - source: config/starship.toml
    target: ~/.config/starship.toml
```

**Hybrid mode** — use both. Explicit entries take precedence for the same target:

```yaml
dotfiles_sync: true
dotfiles:
  - source: kitty
    target: ~/.config/kitty-hypr
  - source: .zshrc
    target: ~/.zshrc
```

dcli detects conflicts when multiple modules target the same path, backs up existing files before creating symlinks, and can prune dotfiles from disabled modules:

```bash
dcli sync
dcli sync --force-dotfiles
dcli sync --prune
```

A dotfiles-only module needs no packages:

```yaml
# modules/dotfiles/module.yaml
description: Personal dotfiles
dotfiles_sync: true
```

### Lua configuration

Lua host and module files are dynamic and can query hardware and system state.

Create a Lua host config:

```bash
dcli init --adv
```

Example `hosts/<hostname>.lua`:

```lua
local packages = {}

if dcli.hardware.has_nvidia() then
    table.insert(packages, "nvidia")
    table.insert(packages, "nvidia-utils")
elseif dcli.hardware.has_amd_gpu() then
    table.insert(packages, "mesa")
    table.insert(packages, "vulkan-radeon")
end

return {
    host = dcli.system.hostname(),
    description = "Auto-configured system",
    packages = packages,
    enabled_modules = { "base", "desktop" }
}
```

Available APIs:

| Namespace | Examples |
|---|---|
| `dcli.hardware` | `cpu_vendor()`, `gpu_vendors()`, `has_nvidia()`, `is_laptop()` |
| `dcli.system` | `hostname()`, `distro()`, `kernel_version()`, `memory_total_mb()` |
| `dcli.package` | `is_installed()`, `version()`, `is_available()` |
| `dcli.file` | `exists()`, `read()`, `read_lines()` |
| `dcli.env` | `get()`, `home()`, `user()`, `config_dir()` |
| `dcli.util` | `contains()`, `merge()`, `version_compare()` |
| `dcli.log` | `info()`, `warn()`, `error()`, `debug()` |
| `dcli.service` | `is_active()`, `is_enabled()` |
| `dcli.power` | `on_battery()`, `battery_percent()` |
| `dcli.security` | `has_secureboot()`, `has_tpm()` |
| `dcli.desktop` | `environment()`, `is_wayland()` |
| `dcli.boot` | `bootloader()`, `is_uefi()` |
| `dcli.network` | `has_wifi()`, `is_connected()` |
| `dcli.audio` | `has_pipewire()`, `audio_server()` |
| `dcli.storage` | `has_ssd()`, `root_filesystem()` |

Learn more:

- [Lua host configuration](docs/LUA-HOSTS.md)
- [Lua modules](docs/LUA-MODULES.md)
- [Complete Lua API reference](docs/DCLI-LUA-API.md)

Limitations for Lua configs:

- `dcli module enable/disable` cannot edit `.lua` host/config files; edit `enabled_modules` manually.
- `dcli service enable/disable` cannot write to `.lua` configs; edit `enabled_service_profiles` or the services section manually.
- `dcli edit` does not list `.lua` configs; open those files directly.

### Hook behaviors

Hooks can run before installation, after installation, after a module is disabled, and around system updates.

```yaml
# Module hooks
pre_install_hook: "scripts/pre-setup.sh"
pre_hook_behavior: always

post_install_hook: "scripts/post-setup.sh"
post_hook_behavior: ask

# Legacy single behavior (applies to both unless overridden)
hook_behavior: once

# Run a hook as the current user or a specific user instead of root
run_hooks_as_user: true
# run_hooks_as_user: "myusername"
```

| Behavior | Description |
|---|---|
| `ask` | Prompt before running (default) |
| `always` | Run every sync |
| `once` | Run once, then remember |
| `skip` | Never run |

Update hooks run before and after `dcli update`:

```yaml
update_hooks:
  pre_update: "scripts/pre-update.sh"
  post_update: "scripts/post-update.sh"
  behavior: ask
  devel: false
  run_as_user: false
```

```bash
dcli update              # runs update hooks if configured
dcli update --no-hooks   # skip hooks
dcli update --devel      # update -git packages
dcli hooks list
dcli hooks reset update_pre
dcli hooks skip update_post
```

Hook management:

```bash
dcli hooks list
dcli hooks run gaming
dcli hooks run gaming --pre
dcli hooks reset gaming
dcli hooks skip gaming
dcli hooks reset gaming --disable
```

### Services

Declare systemd services in the host config:

```yaml
services:
  scope: system       # "system" or "user"
  enabled:
    - bluetooth
    - sshd
    - docker
  disabled:
    - cups
```

`dcli sync` enables and starts services in `enabled`, and stops and disables services in `disabled`. Service names may be written with or without the `.service` suffix.

Bootstrap from the current system:

```bash
dcli merge --services --dry-run
dcli merge --services
dcli merge --services --user   # user services
```

Reusable service profiles live in `~/.config/dcli/services/`:

```lua
-- services/gaming.lua
return {
    description = "Gaming services",
    services = {
        enabled = { "sunshine.service" },
        disabled = {},
    },
}
```

```bash
dcli service list
dcli service enable gaming
dcli service disable gaming
dcli service show gaming
```

See [docs/SERVICES.md](docs/SERVICES.md) for more information.

### Default applications

Declare default applications by category or by MIME type:

```yaml
default_apps:
  scope: system
  browser: firefox
  text_editor: code
  file_manager: thunar
  terminal: kitty
  video_player: vlc
  audio_player: spotify
  image_viewer: gwenview
  pdf_viewer: okular
  mime_types:
    application/pdf: okular
    image/svg+xml: inkscape
```

Supported category fields:

| Field | Typical MIME types |
|---|---|
| `browser` | `text/html`, `x-scheme-handler/http(s)` |
| `text_editor` | `text/plain`, `text/x-*` |
| `file_manager` | `inode/directory` |
| `terminal` | `x-scheme-handler/terminal` |
| `video_player` | `video/*` |
| `audio_player` | `audio/*` |
| `image_viewer` | `image/*` |
| `pdf_viewer` | `application/pdf` |

Bootstrap from the current system:

```bash
dcli merge --defaults --dry-run
dcli merge --defaults
```

Requires `xdg-utils` (for `xdg-mime`). Default apps sync automatically during `dcli sync`.

### Theming

Theming can be declared alongside packages:

```yaml
theming:
  scope: user
  theme: catppuccin-mocha
  icons: tela-purple-dark
  dark_or_light: dark
  cursor:
    theme: Bibata-Modern-Ice
    size: 24
  font:
    family: JetBrainsMono Nerd Font
    size: 11
  gtk:
    decorations: true
    primary_button: "menu"
    enable_animations: true
  qt:
    backend: auto       # auto, kde, qt5ct
    style: kvantum
    icon_theme: tela-purple-dark
  env_vars:
    GTK_THEME: catppuccin-mocha
```

Theming is applied during `dcli sync` in the default parallel processing mode.

### NVIDIA driver protection

On Fedora/dnf systems, `dcli update` can guard against NVIDIA driver and kernel mismatches, a common cause of a black screen after a kernel update:

```yaml
nvidia:
  enabled: true
  driver: auto          # auto, akmod, kmod, dkms, proprietary
  check_updates: true   # check for newer driver versions
  notify: true          # desktop notification when a module build finishes
  # installer_path: ~/Downloads/NVIDIA-Linux-x86_64-*.run
```

During `dcli update`, dcli:

1. Checks that the installed driver matches the module built for the running kernel, and checks any newer installed kernel for a matching module. If something is missing, it prints the remediation command and asks before continuing.
2. Reports newer driver versions from dnf or NVIDIA's download site.
3. Builds missing kernel modules after the update and sends a notification when compilation finishes.

```bash
dcli update --nvidia            # check driver/kernel sync only
dcli update --check --nvidia    # check updates and NVIDIA status
dcli update                     # run the update (includes the NVIDIA check)
dcli update --no-nvidia         # skip the check and post-update build
```

`--nvidia` explicitly runs the check even when the `nvidia` section is disabled in the host config. It is only supported on Fedora/dnf systems and cannot be combined with `--json`.

Detection covers RPMFusion `akmod-nvidia`, prebuilt `kmod-nvidia`, DKMS packages, and the proprietary `.run` installer.

### COPR repositories

On Fedora/RHEL systems, declare COPR repositories that must be enabled before dcli installs native packages:

```yaml
# YAML host, module, or package list
copr_repos:
  - owner/project
```

```lua
-- Lua host, module, or package file
copr_repos = { "owner/project" },
```

During `dcli sync`, repositories from the host, package lists, and enabled modules are collected, deduplicated, and enabled with:

```bash
sudo dnf -y copr enable owner/project
```

This happens before native package installation, after any pre-install hooks have run. The `dcli install` command also enables declared repositories before it runs `dnf install`. Repositories declared in a config are left enabled if you later remove them; dcli does not automatically run `dnf copr disable`. On non-dnf systems the setting is ignored so shared configurations remain portable.

### Flatpak

Install Flatpak and add Flathub if needed:

```bash
sudo pacman -S flatpak             # Arch
sudo dnf install flatpak           # Fedora

flatpak remote-add --if-not-exists --user flathub \
  https://flathub.org/repo/flathub.flatpakrepo
```

Declare Flatpak packages with a prefix, an object, or a local file:

```yaml
packages:
  - firefox                               # native package
  - flatpak:com.spotify.Client            # prefix form
  - name: org.videolan.VLC                # object form
    type: flatpak
  - name: org.gnome.Calculator
    type: flatpak
    source: /path/to/Calculator.flatpakref
  - /path/to/app.flatpakref               # inferred from extension
```

Remote selection order:

1. Per-package `remote:`
2. Host-level `flatpak_remote`
3. Flatpak's configured remotes

```yaml
flatpak_remote: flathub

packages:
  - name: org.videolan.VLC
    type: flatpak
    remote: my-remote
```

Locale handling:

```yaml
flatpak_languages:
  - "*"        # all languages
  # - en
  # - de
```

Per-package `languages` are merged with the host-level setting. A local `.flatpak` bundle can only provide the locales built into it.

### Sequential module processing

Parallel mode (default) collects all packages and installs them together. Sequential mode processes modules in `enabled_modules` order, which is useful for repository setup and dependency ordering:

```yaml
module_processing: sequential
strict_package_order: false

enabled_modules:
  - cachyos-repo
  - gaming
  - development
```

For each module in sequential mode, dcli runs the pre-install hook, refreshes the package database if a hook ran, installs the module packages, runs the post-install hook, and then moves to the next module. After all modules it syncs dotfiles, services, and default applications.

`strict_package_order: true` installs packages one at a time in the exact order they appear in the module. This is slower and useful when package order matters or when debugging installs.

### Backups

Configuration backups are separate from system snapshots.

```yaml
config_backups:
  enabled: true
  max_backups: 5
```

```bash
dcli save-config
dcli restore-config
dcli restore-config <backup-name>
```

Configuration backups include the pointer config, active host file, modules, scripts, dotfiles, and state.

System snapshots use Timeshift or Snapper:

```yaml
system_backups:
  enabled: true
  backup_on_sync: true
  backup_on_update: true
  tool: timeshift
  snapper_config: root
  max_backups: 5
```

```bash
dcli backup
dcli backup list
dcli backup check
dcli backup delete <snapshot>
dcli restore
dcli restore <snapshot>
```

## Command reference

Global option:

```bash
dcli --json <command>    # JSON output for supported commands
dcli -j <command>
```

### Initialization and configuration

```bash
dcli init                       # YAML config
dcli init --adv                 # Lua config
dcli init -b                    # Bootstrap from BlackDon's config
dcli status                     # Show config, sync, and service status
dcli validate                   # Validate config and modules
dcli validate --check-packages  # Also check package availability
dcli find <package>             # Find where a package is declared
dcli edit                       # Interactive config editor
dcli tui                        # Interactive TUI
dcli migrate --dry-run          # Preview legacy migration
dcli migrate                    # Migrate legacy layout
```

### Package commands

```bash
dcli install <package>          # Install and add to dcli management
dcli remove <package>           # Remove and untrack
dcli forget <package>           # Untrack without uninstalling
dcli search                     # Interactive package search (fzf)
dcli update                     # Update native packages, Flatpak
dcli update --check             # Preview updates and ask to continue
dcli update --check --json      # Machine-readable check, no prompt
dcli update --nvidia            # Check NVIDIA driver/kernel sync only
dcli update --check --nvidia    # Preview updates and check NVIDIA status
dcli update --no-backup
dcli update --no-hooks
dcli update --devel             # Update VCS packages
dcli update --no-nvidia         # Skip NVIDIA checks (Fedora)
dcli merge                      # Capture explicitly installed packages
dcli merge --dry-run
dcli merge --include-deps       # Capture dependencies in a separate module
dcli merge --services           # Capture enabled services
dcli merge --services --user    # Capture user services
dcli merge --defaults           # Capture default applications
```

`dcli install` adds a package to the dcli-managed declared packages. `dcli remove` uninstalls it and removes it from tracking. `dcli forget` stops tracking a package without uninstalling it, which is useful when a package you originally installed manually is now pulled in as a dependency. `dcli merge --include-deps` records dependencies in a separate module; this is optional because package managers already resolve dependencies and the module can be very large.

#### Checking for updates

`dcli update --check` lists available updates from the native package manager and Flatpak without installing anything. When updates are found, it asks `Continue Update? [Y/n]`; answering `n` exits without changing the system. The normal update flags are preserved when you continue.

`dcli update --nvidia` runs only the NVIDIA driver/kernel sync check and exits. Combine it with `--check` to inspect both package updates and NVIDIA status in one pass.

```bash
dcli update --nvidia
dcli update --check --nvidia
```

```bash
dcli update --check
dcli update --check --json
```

With `--json`, dcli prints a machine-readable report and exits without prompting or updating. The report contains `package_manager`, `flatpak`, and `total_updates`. The check uses read-only package-manager queries and may use cached metadata; the report notes where a source could not be checked. VCS-only changes enabled by `--devel` may not appear in the preview.

### Sync and modules

```bash
dcli sync                       # Apply the configuration
dcli sync --dry-run             # Preview changes
dcli sync --prune               # Remove packages no longer declared
dcli sync --force               # Skip confirmation prompts
dcli sync --no-backup           # Skip automatic config backup
dcli sync --no-hooks            # Skip post-install hooks
dcli sync --force-dotfiles      # Recreate dotfile symlinks
dcli sync --auto-commit         # Commit changes after success

dcli module list
dcli module enable [name...]
dcli module enable --skip-sync
dcli module disable [name]
dcli module run-hook [name]
dcli module create <path> [--lua]
```

### Service commands

```bash
dcli service list
dcli service enable [name]
dcli service disable [name]
dcli service show <name>
```

### Hooks

```bash
dcli hooks list
dcli hooks run <module> [--pre|--disable]
dcli hooks reset <module> [--pre|--disable]
dcli hooks skip <module> [--pre|--disable]
```

### Backups and repository

```bash
dcli save-config
dcli restore-config [backup]
dcli backup
dcli backup list
dcli backup check
dcli backup delete <snapshot>
dcli restore [snapshot]

dcli repo init
dcli repo clone
dcli repo push
dcli repo pull
dcli repo status
```

### Generation helpers and source builds

```bash
dcli generate hardware [--force]   # Generate hardware.lua
dcli generate service [--force]    # Generate service.lua
dcli generate storage [--force]    # Generate storage.lua
dcli generate util [--force]       # Generate util.lua

dcli source list
dcli source build [name]
dcli source rebuild [name]
dcli source remove <name>
dcli source status
```

Source builds are Arch-only and require `base-devel` and `makepkg`. See [docs/SOURCES.md](docs/SOURCES.md).

## Examples

### Gaming module

```yaml
# modules/gaming.yaml
description: Gaming packages and tools

packages:
  - steam
  - lutris
  - wine
  - gamemode
  - mangohud

services:
  enabled:
    - gamemode

post_install_hook: scripts/setup-gaming.sh
hook_behavior: ask
```

### Development module

```yaml
# modules/development.yaml
description: Development tools

packages:
  - git
  - neovim
  - rust
  - nodejs
  - docker
  - code

services:
  enabled:
    - docker

post_install_hook: scripts/setup-dev-env.sh
hook_behavior: once
```

### Media module

```yaml
# modules/media.yaml
description: Media production tools

packages:
  - ffmpeg
  - audacity
  - gimp
  - flatpak:com.obsproject.Studio
  - flatpak:org.kde.kdenlive

post_install_hook: scripts/setup-media.sh
```

### Window manager with dotfiles

```yaml
# modules/bdots-niri/module.yaml
description: Niri compositor with dotfiles

conflicts:
  - bdots-kde

dotfiles_sync: true

post_install_hook: scripts/install-niri-dotfiles.sh
hook_behavior: ask

package_files:
  - niri-packages.yaml
  - niri-themes.yaml
```

```text
modules/bdots-niri/
├── module.yaml
├── niri-packages.yaml
├── niri-themes.yaml
├── scripts/
│   └── install-niri-dotfiles.sh
└── dotfiles/
    ├── niri/
    ├── waybar/
    ├── mako/
    └── kitty/
```

```bash
dcli module enable bdots-niri
dcli sync
```

## Multi-machine setup

On the first machine:

```bash
dcli init
dcli repo init
dcli sync
dcli repo push
```

On another machine:

```bash
dcli repo clone
dcli sync
```

Typical workflow:

```bash
# On the desktop
dcli module enable gaming
dcli sync
dcli repo push

# On the laptop
dcli repo pull
dcli sync
```

Host-specific files let each machine keep its own package set while sharing modules. Keep the `host:` field in each host file consistent with the pointer config.

## Migration

Move from the legacy `packages/` layout to the current `hosts/` and `modules/` layout:

```bash
dcli migrate --dry-run
dcli migrate
```

Migration can:

- Move `packages/modules/` to `modules/`
- Move `packages/hosts/` to `hosts/`
- Move `packages/base.yaml` to `modules/base.yaml`
- Convert `config.yaml` to pointer form
- Create a full host configuration
- Create a backup before making changes

The old layout still works, so migration is optional.

## Troubleshooting

### `dcli: command not found`

```bash
hash -r
# restart the terminal, or check your PATH
```

### Build fails

```bash
source "$HOME/.cargo/env"
cargo build --release
```

If the build still fails, check that the Rust toolchain is current:

```bash
rustup update
```

### Sync fails with package conflicts

Resolve the conflicting package with your package manager, then sync again:

```bash
sudo pacman -S <conflicting-package>   # Arch
sudo dnf install <conflicting-package> # Fedora
dcli sync
```

### TUI commands do not work

Install `fzf`:

```bash
sudo pacman -S fzf      # Arch
sudo dnf install fzf    # Fedora
```

### Backup commands fail

Install Timeshift or Snapper:

```bash
sudo pacman -S timeshift   # Arch
# Fedora: install from your preferred source or use Snapper
```

Then set `system_backups.tool` in the host config.

### Service operations fail with permissions

System services require root. `dcli sync` will prompt for `sudo` when needed, or run:

```bash
sudo dcli sync
```

User services require `services.scope: user` or `dcli merge --services --user`.

### Update check reports missing or incomplete data

- **pacman:** install `pacman-contrib` so `dcli update --check` can use `checkupdates`; otherwise it falls back to the cached pacman database.
- **Flatpak:** make sure the configured remotes exist and are reachable.
## Documentation

- [Cheat sheet](docs/CHEAT-SHEET.md)
- [Lua host configuration](docs/LUA-HOSTS.md)
- [Lua modules](docs/LUA-MODULES.md)
- [Lua API reference](docs/DCLI-LUA-API.md)
- [Directory modules](docs/DIRECTORY-MODULES.md)
- [Services](docs/SERVICES.md)
- [Building from source](docs/SOURCES.md)

## Contributing

Contributions, bug reports, and feature requests are welcome.

**Repository:** https://github.com/MauroGonzalez51/dcli

## License

0BSD License. See [LICENSE](LICENSE).

## Credits

Special thanks to:

- **Alice Alysia** — https://gitlab.com/alicealysia
- **Ddubs** — https://gitlab.com/dwilliam62
- **Tyler Kelly** — https://gitlab.com/Zaney

Built with ❤️ for the Linux community.
