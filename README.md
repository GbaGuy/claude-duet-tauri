# Claude Duet (Tauri)

A small Tauri 2 app that opens https://claude.ai/messages in its own window.
Links that leave claude.ai open in your default browser. Starting it a second
time focuses the window that's already open.

## 1. Packages (CachyOS / Arch)

```
sudo pacman -S --needed base-devel webkit2gtk-4.1 openssl xdotool librsvg rustup
rustup default stable
```

(If you already have Rust from `pacman -S rust`, skip `rustup`.)

## 2. Build and install

```
bash install.sh
```

That runs `cargo build --release --features custom-protocol` and puts:

- the binary at `~/.local/bin/claude-duet`
- the launcher entry at `~/.local/share/applications/io.github.gbaguy.claudeduet.desktop`
- the icon at `~/.local/share/icons/hicolor/512x512/apps/io.github.gbaguy.claudeduet.png`

No `tauri-cli` is needed. Remove it all with `bash install.sh uninstall`.

Run it with `claude-duet`, or from your launcher (rofi, fuzzel, walker, etc.).

If you want packages instead (AppImage / .deb / .rpm):
`cargo install tauri-cli --version "^2" --locked && cargo tauri build`.

## Hyprland notes

- Window class: on Wayland the app id should be `io.github.gbaguy.claudeduet`
  (it's `claude-duet` under XWayland). Check with `hyprctl clients` before
  writing rules, e.g.:

  ```
  windowrulev2 = workspace 3, class:^(io\.github\.gbaguy\.claudeduet)$
  ```

- Blank or white window, or a crash on start (common with NVIDIA and
  WebKitGTK's DMA-BUF renderer):

  ```
  WEBKIT_DISABLE_DMABUF_RENDERER=1 claude-duet
  ```

  If that fixes it, make it permanent by changing the `Exec=` line in the
  installed `.desktop` file to
  `Exec=env WEBKIT_DISABLE_DMABUF_RENDERER=1 /home/<you>/.local/bin/claude-duet`.
  `WEBKIT_DISABLE_COMPOSITING_MODE=1` is the heavier fallback if it still
  misbehaves.

- Sign in with the email code if "Continue with Google" refuses to work:
  Google sometimes blocks sign-in inside embedded web views.

## Files

- `src/main.rs`: creates the window and decides which links stay inside it
- `tauri.conf.json`: app name, identifier, bundle settings
- `capabilities/default.json`: grants the remote page no Tauri permissions
- `dist/index.html`: empty placeholder Tauri's build expects
- `icons/`: plain generated icon
