# Contributing

Bug reports, ideas and pull requests are welcome. For a bug, please say which system you use, how many screens you have and their scaling, and what the pet did.

## Where things are

| Path | What it is |
|---|---|
| `crates/brain` | How the pets behave, in Rust. |
| `crates/art` | Draws every pet from the images of the ginger cat. |
| `crates/app` | The Windows and macOS programs: pets, menu, settings. |
| `gnome/calico-cat@petcursor` | The GNOME Shell extension. It is JavaScript, because GNOME Shell runs nothing else. |
| `assets/ginger` | The images everything is drawn from, 192x192 pixels. |
| `assets/calico`, `assets/calico-upright` | The calico of the GNOME extension. |
| `packaging` | Build scripts, icons and app metadata. |
| `tools` | Tests of the behavior, and the scripts that drew the calico. |

Each program calls `World::step` about 60 times a second with the time that has passed and the pointer. The answer says which image to show for each pet, where, and whether its window should take clicks. When all of them sleep, it asks ten times a second.

## Two brains, one behavior

The behavior exists twice: in JavaScript for GNOME and in Rust for the rest. **A change to one has to be made in the other.** A test replays 400,000 recorded steps of the JavaScript brain, which show every image at least once, and requires the same result from Rust.

`catBrain.js` is an unchanged copy from Eye and Mouse Extended. Please keep it that way, so that it can be updated. What is special about the calico is in `calicoBrain.js`. Its Rust twin, `companion.rs`, also knows about more than one other pet and about places; with one other pet it does exactly the same.

## Tests

You need Rust and Node.js.

```bash
tools/bundle_brain.sh             # the JavaScript brain, runnable in Node
node tools/check_overlap.js       # the two cats of the GNOME version never overlap
node tools/record_trace.js        # record the JavaScript brain
cargo test --release              # compare the Rust one, and test the rest
cargo fmt --all --check
```

The programs can test themselves. With `PETCURSOR_CONFIG=folder PETCURSOR_SNAPSHOT=name` they work their settings window like a user would, save pictures of it and of every pet, and quit. The settings then go to that folder, so yours are safe. GitHub Actions does all of this for every push, on real Windows and macOS.

## Drawing

`crates/art` recolors the ginger cat, folds or hangs its ears, rounds its face, and gives dogs a snout. `marks.rs` says where the head, ears, nose, shoulder, rump and tail are in every image. That keeps patches and ears in place when the pet moves. To look at a preset:

```bash
cargo run --release -p petcursor-art --example sheet -- "Corgi" out.raw jump-0 right-1
```

It writes raw RGBA pixels, 192x192 for each image. New presets go into `PRESETS` in `crates/art/src/lib.rs`.

The settings window is described once, in `crates/app/src/settings.rs`. Add a `Field` there, and both programs show it.

The calico of the GNOME extension was made with two older scripts. They need Python with NumPy, SciPy and Pillow:

```bash
python3 tools/recolor.py assets/ginger assets/calico-upright
python3 tools/fold_ears.py assets/calico-upright assets/calico
```

`docs/demo.gif` comes from `tools/make_demo.js` and `tools/make_demo.py`.

## Dependencies

Please avoid new ones. The Windows program uses only Microsoft's `windows-sys`, the macOS one only the `objc2` crates. `Cargo.lock` pins versions and checksums, and the workflow pins its actions by commit.

## Releasing

1. Update the version in `Cargo.toml`, `packaging/macos/Info.plist` and the extension's `metadata.json`, and add it to `CHANGELOG.md`.
2. Push a tag such as `v1.0.0`. GitHub Actions builds, tests and publishes the files.
