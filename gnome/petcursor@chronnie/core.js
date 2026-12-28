// SPDX-License-Identifier: GPL-3.0-or-later
// The pets, in WebAssembly. This is the same code as in the Windows and macOS programs,
// see crates/wasm. Used by the extension and by its settings.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';

export class Core {
    // dir - the folder of the extension
    constructor(dir) {
        const [, bytes] = dir.get_child('petcursor.wasm').load_contents(null);
        this._wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
        this.imageSize = this._wasm.image_size();
    }

    _write(bytes) {
        // The memory can move when it grows, so it is looked up every time
        const at = this._wasm.input(bytes.length);
        new Uint8Array(this._wasm.memory.buffer, at, bytes.length).set(bytes);
    }

    _writeText(text) {
        this._write(new TextEncoder().encode(text));
    }

    _writeNumbers(numbers) {
        this._write(new Uint8Array(new Float64Array(numbers).buffer));
    }

    _read(size) {
        return new Uint8Array(this._wasm.memory.buffer, this._wasm.output(), size).slice();
    }

    _readText(size) {
        return new TextDecoder().decode(this._read(size));
    }

    // ---- settings ----

    get text() {
        return this._readText(this._wasm.save());
    }

    set text(text) {
        this._writeText(text);
        this._wasm.load();
    }

    get petCount() {
        return this._wasm.pet_count();
    }

    get canAdd() {
        return !!this._wasm.can_add();
    }

    // Returns the index of the new pet
    add() {
        return this._wasm.add();
    }

    remove(pet) {
        this._wasm.remove(pet);
    }

    // [{label, kind, options}]; kind is text, check, color, choice or slider
    get fields() {
        return this._readText(this._wasm.fields()).split('\n').map((line, index) => {
            const [label, kind, ...options] = line.split('\t');
            return {index, label, kind, options};
        });
    }

    // Values are text, see crates/wasm
    get(field, pet) {
        return this._readText(this._wasm.get(field, pet));
    }

    set(field, pet, value) {
        this._writeText(`${value}`);
        this._wasm.set(field, pet);
    }

    enabled(field, pet) {
        return !!this._wasm.enabled(field, pet);
    }

    // ---- the pets ----

    seed(number) {
        this._wasm.seed(number);
    }

    // Eight numbers for each: x, y, width and height of the screen, then of its work area
    setScreens(screens) {
        this._writeNumbers(screens.flat());
        this._wasm.screens();
    }

    // After a change of the settings. Returns the pets that look different now.
    apply(scale) {
        const changed = this._wasm.apply(scale);
        return [0, 1, 2].filter(pet => changed & (1 << pet));
    }

    press(slot, x, y) {
        this._wasm.press(slot, x, y);
    }

    // What to show now, for every pet on the screen
    step(dt, x, y, down, scale) {
        const bytes = this._read(this._wasm.step(dt, x, y, down, scale));
        const n = new Int32Array(bytes.buffer);
        const pets = [];
        for (let i = 0; i + 7 < n.length; i += 7) {
            const [pet, frame, mirrored, px, py, interactive, size] = n.subarray(i, i + 7);
            pets.push({pet, frame, mirrored: !!mirrored, x: px, y: py, interactive: !!interactive, size});
        }
        return {pets, asleep: !!n[n.length - 1]};
    }

    // RGBA pixels of a frame, and how to show them
    draw(pet, frame) {
        const mirrored = !!this._wasm.draw(pet, frame);
        const n = this.imageSize;
        return {
            pixels: this._read(n * n * 4),
            mirrored,
            anchor: this._wasm.frame_anchor(frame),
            scale: this._wasm.frame_scale(frame),
        };
    }

    // The frame of the pet in the settings window
    previewFrame(tick) {
        return this._wasm.preview(tick);
    }
}

// The settings are a text file, as on the other systems
export function settingsFile() {
    const folder = GLib.getenv('PETCURSOR_CONFIG') ?? GLib.build_filenamev([GLib.get_user_config_dir(), 'petcursor']);
    return Gio.File.new_for_path(GLib.build_filenamev([folder, 'settings.txt']));
}

export function readSettings() {
    try {
        const [, bytes] = settingsFile().load_contents(null);
        return new TextDecoder().decode(bytes);
    } catch {
        // There is none yet, which means the default
        return '';
    }
}

export function writeSettings(text) {
    const file = settingsFile();
    GLib.mkdir_with_parents(file.get_parent().get_path(), 0o755);
    file.replace_contents(new TextEncoder().encode(text), null, false, Gio.FileCreateFlags.NONE, null);
}
