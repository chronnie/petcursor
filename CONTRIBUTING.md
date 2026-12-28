# Contributing

Bug reports, ideas and pull requests are welcome. For a bug, please say which system you use, how many screens you have and their scaling, and what the cat did.

## Where things are

| Path | What it is |
|---|---|
| `crates/brain` | How the cats behave, in Rust. No dependencies and no system calls. |
| `crates/app` | The Windows and macOS programs: windows, menus, settings. |
| `gnome/calico-cat@petcursor` | The GNOME Shell extension. It is JavaScript, because GNOME Shell runs nothing else. |
| `assets` | 149 images for each cat, 192x192 pixels. |
| `packaging` | Build scripts, icons and app metadata. |
| `tools` | Tests of the behavior, and the scripts that drew the calico. |

Each program calls `World::step` about 60 times a second with the time that has passed and the pointer. The answer says which image to show for each cat, where, and whether its window should take clicks. When both cats sleep, it asks ten times a second.

## Two brains, one behavior

The behavior exists twice: in JavaScript for GNOME and in Rust for the rest. **A change to one has to be made in the other.** A test replays 400,000 recorded steps of the JavaScript brain, which show every image at least once, and requires the same result from Rust.

`catBrain.js` is an unchanged copy from Eye and Mouse Extended. Please keep it that way, so that it can be updated. What is special about the calico is in `calicoBrain.js`.

## Tests

You need Rust and Node.js.

```bash
tools/bundle_brain.sh                  # the JavaScript brain, runnable in Node
node tools/check_overlap.js            # three simulated hours: the cats never overlap
node tools/record_trace.js             # record the JavaScript brain
cargo test --release -p petcursor-brain   # and compare the Rust one
cargo fmt --all --check
```

To check the drawing without looking at the screen, set `PETCURSOR_SNAPSHOT=name`. After four seconds the program saves a picture of each cat window (`.bmp` on Windows, `.png` on macOS) and quits. GitHub Actions does all of this for every push, on real Windows and macOS.

## Images

The calico is made from the ginger cat in two steps. They need Python with NumPy, SciPy and Pillow:

```bash
python3 tools/recolor.py assets/ginger assets/calico-upright
python3 tools/fold_ears.py assets/calico-upright assets/calico
```

The landmarks at the top of both scripts say where the head, ears, shoulder, rump and tail are in every image. That keeps the patches in place when the cat moves.

`docs/demo.gif` comes from `tools/make_demo.js` and `tools/make_demo.py`.

## Dependencies

Please avoid new ones. The Windows program uses only Microsoft's `windows-sys`, the macOS one only the `objc2` crates. `Cargo.lock` pins versions and checksums, and the workflow pins its actions by commit.

## Releasing

1. Update the version in `Cargo.toml`, `packaging/macos/Info.plist` and the extension's `metadata.json`, and add it to `CHANGELOG.md`.
2. Push a tag such as `v1.0.0`. GitHub Actions builds, tests and publishes the files.
