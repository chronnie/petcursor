# Changelog

## 1.0.0 (2026-12-29)

First release, for Windows, macOS and GNOME.

### Pets

- Up to three cats and dogs chase the pointer in twelve directions, sit down next to it, groom and fall asleep. They never sit on top of each other.
- Click a pet to play with it, hold the left button to pick it up and throw it, and shake the pointer next to it to make it sulk.
- Clicks go through to the window below, except on a pet's body.

### Looks and places

- Twelve looks to choose from: six cats (ginger, calico, black, white, gray tabby, blue fold) and six dogs (golden puppy, corgi, beagle, husky, chocolate, white puppy).
- Your own mix of animal, coat, three colors, ears, face and size, and a name for each pet.
- Pets can roam around the pointer, stay on one side of it, or live in a corner of the screen.

### Programs

- Windows 10/11 (64-bit) and macOS 12 or later (Intel and Apple silicon), written in Rust.
- An extension for GNOME 46 to 50 with the same pets and settings.
- A settings window with a live preview, and a menu to show or hide each pet. On Windows and macOS the menu also has start at login.
- No network connections, and nothing is collected.

### Known limits

- The programs are not signed, so Windows and macOS warn you the first time.
- GNOME 47 is not tested, and picking up and throwing pets with a real mouse is not tested on macOS.
- Other Linux desktops, such as KDE Plasma, are not supported.
