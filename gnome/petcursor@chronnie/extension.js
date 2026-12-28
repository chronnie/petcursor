// SPDX-License-Identifier: GPL-3.0-or-later
import Clutter from 'gi://Clutter';
import Cogl from 'gi://Cogl';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';

import * as Config from 'resource:///org/gnome/shell/misc/config.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

import {Core, readSettings, settingsFile, writeSettings} from './core.js';

const GNOME = parseInt(Config.PACKAGE_VERSION);
// Milliseconds between two steps
const FAST = 16;
const SLOW = 100;
// Images kept for each pet. Running in circles takes 48.
const KEEP = 64;
// The part of the pet's box that takes clicks; elsewhere they reach the window below
const HIT_SIZE = 0.4;

function imageContent(pixels, size) {
    const content = St.ImageContent.new_with_preferred_size(size, size);
    const image = [new GLib.Bytes(pixels), Cogl.PixelFormat.RGBA_8888, size, size, size * 4];
    if (GNOME >= 48)
        image.unshift(global.stage.context.get_backend().get_cogl_context());
    content.set_bytes(...image);
    return content;
}

// One pet on the screen
class PetActor {
    constructor(core, slot, onPress) {
        this._core = core;
        this._images = new Map();
        this._pet = -1;
        this._frame = -1;
        this._size = 0;

        this.actor = new Clutter.Actor({reactive: false});
        this.actor.set_content_scaling_filters(Clutter.ScalingFilter.TRILINEAR, Clutter.ScalingFilter.LINEAR);
        Main.uiGroup.add_child(this.actor);
        this.hit = new St.Widget({reactive: true});
        this.hit.connect('button-press-event', (_, event) => {
            if (event.get_button() !== Clutter.BUTTON_PRIMARY)
                return Clutter.EVENT_PROPAGATE;
            onPress(slot, ...event.get_coords());
            return Clutter.EVENT_STOP;
        });
        Main.layoutManager.addChrome(this.hit);
    }

    // The pet looks different now
    forget(pet) {
        if (pet === this._pet) {
            this._images.clear();
            this._frame = -1;
        }
    }

    _image(frame) {
        let image = this._images.get(frame);
        if (image) {
            // The map is in the order of use
            this._images.delete(frame);
        } else {
            const {pixels, ...rest} = this._core.draw(this._pet, frame);
            image = {content: imageContent(pixels, this._core.imageSize), ...rest};
            if (this._images.size >= KEEP)
                this._images.delete(this._images.keys().next().value);
        }
        this._images.set(frame, image);
        return image;
    }

    show({pet, frame, mirrored, x, y, size}) {
        if (pet !== this._pet) {
            this._pet = pet;
            this._images.clear();
            this._frame = -1;
        }
        if (size !== this._size) {
            this._size = size;
            this.actor.set_size(size, size);
            const hit = Math.round(size * HIT_SIZE);
            this.hit.set_size(hit, hit);
        }
        if (frame !== this._frame || mirrored !== this._mirrored) {
            this._frame = frame;
            this._mirrored = mirrored;
            const image = this._image(frame);
            this.actor.set_content(image.content);
            this.actor.set_pivot_point(0.5, image.anchor);
            this.actor.set_scale(mirrored === image.mirrored ? image.scale : -image.scale, image.scale);
        }
        this.actor.set_position(Math.round(x - size / 2), Math.round(y - size / 2));
        this.hit.set_position(Math.round(x - this.hit.width / 2), Math.round(y - this.hit.height / 2));
    }

    destroy() {
        Main.layoutManager.removeChrome(this.hit);
        this.hit.destroy();
        this.actor.destroy();
        this._images.clear();
    }
}

export default class PetCursorExtension extends Extension {
    enable() {
        this._core = new Core(this.dir);
        this._core.seed(GLib.get_real_time() / 1000);
        this._pets = [];

        this._button = new PanelMenu.Button(0.5, this.metadata.name, false);
        this._button.add_child(new St.Label({text: '🐱', y_align: Clutter.ActorAlign.CENTER}));
        Main.panel.addToStatusArea(this.uuid, this._button);

        this._monitor = settingsFile().monitor_file(Gio.FileMonitorFlags.WATCH_MOVES, null);
        this._monitor.connect('changed', () => this._loadLater());
        Main.layoutManager.connectObject('monitors-changed', () => this._readScreens(), this);
        global.display.connectObject('workareas-changed', () => this._readScreens(), this);
        St.ThemeContext.get_for_stage(global.stage).connectObject('notify::scale-factor', () => this._apply(), this);

        // GNOME Shell does not turn extensions off before it ends
        global.connectObject('shutdown', () => this.disable(), this);

        this._lastTime = GLib.get_monotonic_time();
        this._readScreens();
        this._load();
    }

    disable() {
        if (!this._core)
            return;
        this._monitor.cancel();
        this._monitor = null;
        global.disconnectObject(this);
        Main.layoutManager.disconnectObject(this);
        global.display.disconnectObject(this);
        St.ThemeContext.get_for_stage(global.stage).disconnectObject(this);
        for (const id of [this._timer, this._loadTimer]) {
            if (id)
                GLib.source_remove(id);
        }
        this._timer = this._loadTimer = this._interval = 0;
        this._pets.forEach(pet => pet.destroy());
        this._pets = [];
        this._button.destroy();
        this._button = null;
        this._core = null;
    }

    get _scale() {
        return St.ThemeContext.get_for_stage(global.stage).scale_factor;
    }

    _readScreens() {
        const layout = Main.layoutManager;
        const main = layout.primaryIndex;
        const order = layout.monitors.map((_, i) => i).sort((a, b) => (b === main) - (a === main));
        const screens = order.map(i => {
            const {x, y, width, height} = layout.monitors[i];
            const area = layout.getWorkAreaForMonitor(i);
            return [x, y, width, height, area.x, area.y, area.width, area.height];
        });
        if (screens.length)
            this._core.setScreens(screens);
    }

    // One change of the file can cause several signals
    _loadLater() {
        if (this._loadTimer)
            return;
        this._loadTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 50, () => {
            this._loadTimer = 0;
            this._load();
            return GLib.SOURCE_REMOVE;
        });
    }

    _load() {
        this._core.text = readSettings();
        this._apply();
        this._buildMenu();
    }

    _apply() {
        for (const pet of this._core.apply(this._scale))
            this._pets.forEach(actor => actor.forget(pet));
        this._schedule(FAST);
        this._tick();
    }

    _buildMenu() {
        const menu = this._button.menu;
        menu.removeAll();
        const fields = this._core.fields;
        const field = label => fields.find(f => f.label === label).index;
        const [name, shown] = [field('Name'), field('Show on the screen')];
        for (let pet = 0; pet < this._core.petCount; pet++) {
            const item = new PopupMenu.PopupSwitchMenuItem(this._core.get(name, pet), this._core.get(shown, pet) === '1');
            item.connect('toggled', (_, on) => {
                this._core.set(shown, pet, on ? 1 : 0);
                writeSettings(this._core.text);
                this._apply();
            });
            menu.addMenuItem(item);
        }
        menu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
        menu.addAction('Settings…', () => this.openPreferences());
    }

    _schedule(interval) {
        if (interval === this._interval)
            return;
        if (this._timer)
            GLib.source_remove(this._timer);
        this._interval = interval;
        this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, interval, () => {
            const asleep = this._tick();
            const wanted = asleep ? SLOW : FAST;
            if (wanted === this._interval)
                return GLib.SOURCE_CONTINUE;
            this._timer = 0;
            this._schedule(wanted);
            return GLib.SOURCE_REMOVE;
        });
    }

    // Moves and draws the pets. Returns whether all of them sleep.
    _tick() {
        const now = GLib.get_monotonic_time();
        const dt = (now - this._lastTime) / 1000000;
        this._lastTime = now;
        const [x, y, buttons] = global.get_pointer();
        const {pets, asleep} = this._core.step(dt, x, y, buttons & Clutter.ModifierType.BUTTON1_MASK, this._scale);
        while (this._pets.length > pets.length)
            this._pets.pop().destroy();
        while (this._pets.length < pets.length) {
            this._pets.push(new PetActor(this._core, this._pets.length, (slot, px, py) => {
                this._core.press(slot, px, py);
                this._schedule(FAST);
            }));
        }
        pets.forEach((pet, i) => this._pets[i].show(pet));
        return asleep;
    }
}
