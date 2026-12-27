# Kitsu for macOS

Open **Kitsu.app** to start a login zsh session. The included build runs on Apple silicon. The app is locally signed for this Mac. It has not been notarized for public distribution.

## Make it yours

Press **⌘,** or click the sliders at the top right. Your choices save automatically.

- **Appearance** offers four illustrated themes. Choose **Solid** for a plain background, or **Image** for a local picture. **Use my own logo** replaces the fox on the welcome screen. Brightness and automatic dimming help keep output readable.
- **Prompt** controls the icon, hostname, directory, Git branch, colors, and one-line or two-line layout. Press Return on an empty command line to refresh the prompt. The four color wells also set the matching bright ANSI colors. **Use theme colors** clears your overrides.
- **Terminal** controls the font, size, line spacing, cursor, scrollback and Option key behavior.

The welcome screen appears in new tabs with at least 46 columns and 14 rows. New panes open directly at the prompt. A red number next to the command arrow shows the last command's nonzero exit status. Click the bottom-left path to copy it.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| ⌘, | Open or close settings |
| ⌘T | Open a tab in the current directory |
| ⌘1 through ⌘9 | Select a tab |
| ⌘⇧[ or ⌘⇧] | Move between tabs |
| ⌘D or ⌘⇧D | Split right or below |
| ⌘[ or ⌘] | Focus the previous or next pane |
| ⌘W | Close the active pane or tab |
| ⌘F | Search the active pane |
| Return or ⇧Return | Next or previous search result |
| Escape | Close search or settings |
| ⌘C or ⌘V | Copy or paste |
| Control-C | Interrupt a foreground command |
| ⌘K | Clear scrollback |
| ⌘+ or ⌘− | Adjust font size |
| ⌘0 | Return to the default font size |
| ⌘⇧B | Toggle wallpaper |
| ⌘⇧S | Toggle the status bar |

Kitsu uses one window with multiple tabs. A tab supports up to four equal panes in one row or column, subject to window size. Switching split direction rearranges the whole tab. Closing the last session quits the app. Active foreground jobs trigger a warning when you close a session from the app. Background jobs and unsent input may not trigger a warning.

## Your shell and data

The Rust host opens a macOS pseudoterminal for each shell, handles window and menu events, and saves settings. Kitsu uses the system WebKit view with bundled xterm.js for rendering, selection, search and keyboard input. No local web server or network connection is needed.

Kitsu reads your usual zsh startup files and adds its prompt through a bundled shell hook. It leaves the original files alone. If you already use a prompt framework, turn off **Use Kitsu’s zsh prompt** and start a new tab to use your own setup. Normal zsh history rules still apply.

Settings and imported image copies live under `~/Library/Application Support/Kitsu/`. Changing or removing an imported image in Kitsu leaves the original file alone. **Restore defaults** keeps imported copies. To remove an imported copy, select it and use **Remove image**.

## Build from source

On macOS, use a recent stable Rust toolchain with edition 2024 support and Xcode Command Line Tools. Run these commands in the folder containing this file.

```sh
./build.sh
open dist/Kitsu.app
```

The script uses Cargo.lock, creates the application icon, bundles the shell hook, and applies an ad hoc signature. The first build may download crates. No Node.js installation is needed to build or run the app. The packaged build was tested on Apple silicon with macOS 27.2.1. Other macOS versions and Intel builds have not been tested.

```sh
cargo test --locked --release
cargo clippy --locked --all-targets --release -- -D warnings
```

The integration test creates a temporary Git repository, checks the prompt and terminal size, changes the size, interrupts a foreground process and checks that the shell is usable afterward.

### Source layout

- `src/pty.rs` owns the macOS PTY, job control, resizing, and output flow control.
- `src/main.rs`, `src/menu.rs` and `src/settings.rs` implement the app window, message handling, native menus, and preferences.
- `shell/.zshenv` supplies the optional zsh prompt.
- `ui/` contains the interface and all bundled assets.
- `cargo run --release --example art` regenerates the fox, app icon, and landscape artwork. The assets are already included.
- `resources/symbols.py` rebuilds the small prompt icon font with FontTools and Brotli.

The bundled renderer is xterm.js 6.0.0 with Fit 0.11.0, Search 0.16.0, and Unicode 11 support 0.9.0. JetBrains Mono is included from Fontsource 6.0.0. License notices for the bundled web components and font are under `ui/vendor/`. Rust dependency versions are pinned in Cargo.lock.
