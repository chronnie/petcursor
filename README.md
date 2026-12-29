# PetCursor 🐱

Cats and dogs that live on your desktop and chase your mouse pointer. Up to three of them, looking the way you like.

[Tiếng Việt](README.vi.md)

![Three pets running after the pointer](docs/demo.gif)

## What they do

- **Chase** the pointer in twelve directions, sit down next to it, groom, and fall asleep when nothing happens.
- **Play.** Click a pet and it swipes a paw, tumbles, rolls over or jumps. Hold the left button to pick it up, then throw it.
- **Sulk.** Shake the pointer next to a pet, or throw it, and it runs off and avoids you. Click the sad pet to make up.
- **Keep their distance.** They never sit on top of each other, and now and then one runs a lap around the pointer.
- **Stay out of the way.** Clicks go through to the window below, except on the pet's body.

## Make them yours

![Twelve ready-made cats and dogs](docs/pets.png)

Open **Settings…** from the cat icon in the notification area on Windows, or from 🐱 in the menu bar on macOS and in the top bar on GNOME. For each pet you can set:

- **the look:** one of the twelve above, or your own mix of animal, coat, three colors, ears and how round the face is,
- **the size,** and a **name,**
- **the place:** anywhere around the pointer, always on one side of it, or at home in a corner of the screen, from where it only comes out when the pointer is near.

You see every change at once, on the preview and on the screen.

![The settings window on Windows](docs/settings-windows.png)

<details><summary>On macOS and GNOME</summary>

![The settings window on macOS](docs/settings-macos.png)

![The settings window on GNOME](docs/settings-gnome.png)

</details>

## Install

These links always give you the latest version. All versions, and what changed in them, are on the [releases page](https://github.com/chronnie/petcursor/releases).

| System | How |
|---|---|
| **Windows** 10/11, 64-bit | Download [`PetCursor.exe`](https://github.com/chronnie/petcursor/releases/latest/download/PetCursor.exe) and open it. There is nothing to install. |
| **macOS** 12 or later, Intel and Apple silicon | Download and unzip [`PetCursor-macos.zip`](https://github.com/chronnie/petcursor/releases/latest/download/PetCursor-macos.zip), move `PetCursor.app` to Applications and open it. |
| **Linux** with GNOME 46 to 50, such as Ubuntu 24.04 to 26.04 | See [below](#gnome). |

The programs are not signed, so the system warns you the first time:

- **Windows:** in the SmartScreen window, choose *More info*, then *Run anyway*.
- **macOS:** open *System Settings → Privacy & Security* and choose *Open Anyway*.

Every release comes with `SHA256SUMS.txt` to check your download against.

### GNOME

On Wayland a normal program cannot see the pointer outside its own windows, so here PetCursor is a GNOME Shell extension. Download [`petcursor-gnome.zip`](https://github.com/chronnie/petcursor/releases/latest/download/petcursor-gnome.zip) and run

```bash
gnome-extensions install petcursor-gnome.zip
```

Log out and back in, and turn it on:

```bash
gnome-extensions enable petcursor@chronnie
```

After that you can turn it on and off at any time in the *Extensions* app, without logging out.

<details><summary>Start it without logging out</summary>

GNOME only looks for new extensions when you log in, but you can tell it to load this one now:

1. Install the zip file as above.
2. Press <kbd>Alt</kbd>+<kbd>F2</kbd>, type `lg` and press <kbd>Enter</kbd>. This opens Looking Glass, GNOME's own debugging tool.
3. Paste this line into the *Evaluator* tab and press <kbd>Enter</kbd>:

   ```js
   Main.extensionManager.lookup('petcursor@chronnie') || Main.extensionManager.loadExtension(Main.extensionManager.createExtensionObject('petcursor@chronnie', Gio.File.new_for_path(GLib.get_user_data_dir() + '/gnome-shell/extensions/petcursor@chronnie'), 2)).then(() => Main.extensionManager.enableExtension('petcursor@chronnie'))
   ```

4. Press <kbd>Esc</kbd> to close Looking Glass.

You need this only once: PetCursor also starts at your next login. When you update to a new version, log out and back in.

</details>

To build it yourself, see [below](#build-it-yourself). Other desktops, such as KDE Plasma, are not supported.

## Settings

The same icon also has a menu to show or hide each pet. On Windows and macOS you can start PetCursor at login there; on GNOME that is always so.

The settings are in a text file, `settings.txt`. You can copy it to another computer, also to one with another system.

| System | Folder |
|---|---|
| Windows | `%APPDATA%\PetCursor` |
| macOS | `~/Library/Application Support/PetCursor` |
| GNOME | `~/.config/petcursor` |

## Uninstall

- **Windows:** turn off *Start at login*, quit, and delete `PetCursor.exe` and the folder `%APPDATA%\PetCursor`.
- **macOS:** turn off *Start at login*, quit, and delete the app and the folder `~/Library/Application Support/PetCursor`.
- **GNOME:** run `gnome-extensions uninstall petcursor@chronnie`, and delete the folder `~/.config/petcursor`.

## Privacy

PetCursor makes no network connections and collects nothing. It reads the position of the pointer and the state of the left mouse button, because the pets need them, and stores nothing but its settings.

## How heavy is it?

Measured with three pets, as a share of one CPU core:

| | Chasing | Asleep | Memory |
|---|---|---|---|
| Windows (GitHub's virtual machine) | about 4% | about 0% | 21 MB |
| macOS (Intel Mac) | about 12% | 0.3% | 43 MB |
| GNOME 49 (Intel Core i9, NVIDIA graphics) | about 6% | 0.8% | 70 MB |

For GNOME this is what GNOME Shell needs on top of what it needs anyway. It takes much more on a computer that draws without a graphics card.

On every system the first seconds need more, about 20% on Windows, because every image is drawn once, when it is first needed. After that, most of the work is the system moving the windows.

## Build it yourself

You need [Rust](https://rustup.rs).

```bash
cargo run --release -p petcursor   # on Windows or macOS
packaging/macos/build.sh           # PetCursor.app for Intel and Apple silicon
packaging/windows/build.sh         # PetCursor.exe from macOS or Linux
gnome/install.sh                   # the GNOME extension; needs the target wasm32-unknown-unknown
```

[CONTRIBUTING.md](CONTRIBUTING.md) explains the code, the tests and how the pets are drawn.

## Credits and license

The ginger cat, its drawings and its behavior are the work of alexeylovchikov, from [Eye and Mouse Extended](https://github.com/alexeylovchikov/eye-extended-shell-extension) (GPL-3.0). All the other pets, dogs too, are recolored and reshaped versions of it, drawn by PetCursor itself. The idea goes back to *Neko* and *oneko*, the desktop cats of around 1990.

PetCursor is free software under the [GNU General Public License](LICENSE), version 3 or later.
