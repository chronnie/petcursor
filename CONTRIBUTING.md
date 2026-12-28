# Contributing

Bug reports, ideas and pull requests are welcome. For a bug, please say which system you use, how many screens you have and their scaling, and what the pet did.

## Where things are

| Path | What it is |
|---|---|
| `crates/brain` | How the pets behave. |
| `crates/art` | Draws every pet from the images of the ginger cat. |
| `crates/pets` | What all programs share: the images, the settings, and what the settings window shows. |
| `crates/app` | The Windows and macOS programs. |
| `crates/wasm` | The three shared crates as WebAssembly, for GNOME. |
| `gnome/petcursor@chronnie` | The GNOME Shell extension. |
| `gnome/test` | Its tests, in a GNOME Shell without a screen. |
| `assets/ginger` | The images everything is drawn from, 192x192 pixels. |
| `packaging` | Build scripts, icons and app metadata. |
| `tools` | The Windows test, and the script that makes the pictures in `docs`. |

The shared crates make no system calls. About 60 times a second a program calls `World::step` with the time that has passed and the pointer. The answer says which image to show for each pet, where, and whether its window should take clicks. When all pets sleep, ten times a second is enough.

GNOME Shell runs only JavaScript, but that can run WebAssembly. So the extension has the same pets and the same settings as the other programs, and only shows them.

## Behavior

`cat.rs` is one pet that runs at the pointer. It is a port of `catBrain.js` from Eye and Mouse Extended. `companion.rs` is for pets that have company or a place of their own. Each keeps away from those before it in the list.

## Drawing

`crates/art` recolors the ginger cat, folds or hangs its ears, rounds its face, and gives dogs a snout. `marks.rs` says where the head, ears, nose, shoulder, rump and tail are in every image. That keeps patches and ears in place when the pet moves. To look at a preset:

```bash
cargo run --release -p petcursor-art --example sheet -- "Corgi" out.raw jump-0 right-1
```

It writes raw RGBA pixels, 192x192 for each image. New presets go into `PRESETS` in `crates/art/src/lib.rs`. Then run `python3 tools/make_demo.py` to update the pictures in `docs`.

## Settings

The settings window is described once, in `crates/pets/src/settings.rs`. Add a `Field` there, and every program shows it.

## Tests

```bash
cargo test --release
cargo fmt --all --check
```

This simulates hours with three pets on two screens. They must never overlap, must keep their places, and must let themselves be touched and carried. It also draws every image of every preset.

GitHub Actions also uses the finished programs, on every push:

- **Windows:** `tools/test-windows.ps1` moves the real pointer, carries and throws the pets, and picks a color.
- **GNOME 46, 48, 49 and 50:** `gnome/test/run.sh` does the same in a GNOME Shell without a screen. It works on your computer too, and uses its own home folder.
- **Windows and macOS:** with `PETCURSOR_CONFIG=folder PETCURSOR_SNAPSHOT=name` the programs work their own settings window, save pictures of it and of every pet, and quit. The settings go to that folder, so yours are safe.

## Dependencies

Please avoid new ones. The Windows program uses only Microsoft's `windows-sys`, the macOS one only the `objc2` crates, and the GNOME extension none. `Cargo.lock` pins versions and checksums, and the workflow pins its actions by commit.

## Releasing

1. Update the version in `Cargo.toml`, `packaging/macos/Info.plist` and `gnome/petcursor@chronnie/metadata.json`, and add it to `CHANGELOG.md`.
2. Push a tag such as `v1.0.0`. GitHub Actions builds, tests and publishes the files.
