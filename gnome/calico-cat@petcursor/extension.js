/* extension.js - SPDX-License-Identifier: GPL-3.0-or-later
 *
 * A calico cat that joins the ginger cat of Eye and Mouse Extended.
 * The DesktopCat class comes from that extension, (c) alexeylovchikov, GPL-3.0-or-later.
 */

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Graphene from 'gi://Graphene';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

import {BASE_SIZE as CAT_BASE_SIZE, HELD_OFFSET as CAT_HELD_OFFSET, SPRITES as CAT_SPRITES} from './catBrain.js';
import {CalicoBrain} from './calicoBrain.js';

const GINGER_UUID = 'eye-extended@als.kz';
const GINGER_SCHEMA = 'org.gnome.shell.extensions.eye-extended';

function getScaleFactor() {
    return St.ThemeContext.get_for_stage(global.stage).scale_factor;
}

// Where the ginger cat is; null when it is off or its extension has changed inside
function gingerCat() {
    const brain = Main.extensionManager.lookup(GINGER_UUID)?.stateObj?._cat?._brain;
    return Number.isFinite(brain?.x) && Number.isFinite(brain?.y) ? brain : null;
}

const CAT_KEYS = ['cat-enable', 'cat-size', 'cat-stop-distance'];
const CAT_INTERVAL = 16;
// A sleeping cat only has to notice that the pointer went away
const CAT_SLEEP_INTERVAL = 100;
// The part of the sprite that takes clicks, so that clicks next to the cat
// still reach the window under it
const CAT_HIT_SIZE = 0.4;

// A cat that runs after the pointer, grooms itself and falls asleep next to
// it, reacts to clicks and can be picked up and thrown. How it behaves is
// decided in catBrain.js; this class only shows it on the stage.
// The sprites were drawn at slightly different scales. Each one has its own
// in cat/scales.json, so that the cat keeps its size when it switches from one
// to another. The file comes from marsik, where tools/sprite_sizer.py sets it.
const CAT_SCALE_LIMITS = [0.5, 1.5];

// The scale of every sprite from the contents of the file; 1 for one that is
// missing or wrong there, and for all of them when there is no file
function parseCatScales(bytes) {
    const scales = {};
    for (const name in CAT_SPRITES)
        scales[name] = 1;
    let stored = null;
    try {
        if (bytes)
            stored = JSON.parse(new TextDecoder().decode(bytes));
    } catch (e) {
        return scales;
    }
    if (!stored || typeof stored !== 'object' || Array.isArray(stored))
        return scales;
    const [low, high] = CAT_SCALE_LIMITS;
    for (const name in scales) {
        const value = stored[name];
        if (typeof value === 'number' && value >= low && value <= high)
            scales[name] = value;
    }
    return scales;
}

// Where the paws touch the ground in most frames, as a part of the frame height
const CAT_FLOOR = 300 / 384;

// The point of a frame that stays in place when its sprite is scaled: the
// paws stay on the ground, the held cat stays under the cursor that holds it
function catAnchor(name) {
    const y = name === 'held' ? 0.5 - CAT_HELD_OFFSET / CAT_BASE_SIZE : CAT_FLOOR;
    return new Graphene.Point({x: 0.5, y});
}

class DesktopCat {
    constructor(extension, settings) {
        this._extension = extension;
        this._settings = settings;
        this._timeoutId = 0;
        this._interval = 0;
        this._actor = null;
        this._hit = null;
        this._brain = null;

        this._settings.connectObject('changed', (s, key) => {
            if (CAT_KEYS.includes(key))
                this._reload();
        }, this);
        this._reload();
    }

    destroy() {
        this._settings.disconnectObject(this);
        this._stop();
    }

    _reload() {
        this._stop();
        if (!this._settings.get_boolean('cat-enable'))
            return;
        // The cat is a toy: it must never take the eye down with it
        try {
            this._start();
        } catch (e) {
            logError(e, 'PetCursor: cannot show the calico cat');
            this._stop();
        }
    }

    _start() {
        const size = this._settings.get_int('cat-size');
        // The actor box is in stage pixels; icon_size is scaled by St
        this._pixelSize = size * getScaleFactor();

        this._actor = new St.Widget({
            width: this._pixelSize,
            height: this._pixelSize,
            layout_manager: new Clutter.BinLayout(),
            pivot_point: new Graphene.Point({x: 0.5, y: 0.5}),
            reactive: false,
            can_focus: false,
            track_hover: false,
        });
        Main.uiGroup.add_child(this._actor);

        // Every frame is its own actor. The hidden ones are transparent
        // rather than hidden, so that their images are loaded in advance
        // and a new frame never shows up empty.
        const dir = this._extension.dir.get_child('cat');
        this._frames = {};
        for (const [name, count] of Object.entries(CAT_SPRITES)) {
            this._frames[name] = [];
            for (let i = 0; i < count; i++) {
                const icon = new St.Icon({
                    gicon: new Gio.FileIcon({file: dir.get_child(`${name}-${i}.png`)}),
                    icon_size: size,
                    opacity: 0,
                    pivot_point: catAnchor(name),
                });
                this._actor.add_child(icon);
                this._frames[name].push(icon);
            }
        }
        this._shownFrame = null;
        this._loadScales(dir.get_child('scales.json'));

        const hitSize = Math.round(this._pixelSize * CAT_HIT_SIZE);
        this._hit = new St.Widget({
            width: hitSize,
            height: hitSize,
            reactive: true,
        });
        this._hitPressId = this._hit.connect('button-press-event',
            (actor, event) => this._onPress(event));
        Main.layoutManager.addChrome(this._hit, {affectsInputRegion: true});

        const start = this._boundsAt();
        this._brain = new CalicoBrain({
            size: this._pixelSize,
            ring: this._settings.get_int('cat-stop-distance') * getScaleFactor(),
            x: start.right,
            y: start.bottom,
            boundsAt: (x, y) => this._boundsAt(x, y),
        });

        this._lastTime = GLib.get_monotonic_time();
        this._tick();
        this._schedule(CAT_INTERVAL);
    }

    // The file is read without blocking the shell; until it comes, the
    // sprites have their drawn sizes
    _loadScales(file) {
        const cancellable = new Gio.Cancellable();
        this._scalesCancellable = cancellable;
        file.load_contents_async(cancellable, (source, result) => {
            let bytes = null;
            try {
                [, bytes] = source.load_contents_finish(result);
            } catch (e) {
                if (e.matches(Gio.IOErrorEnum, Gio.IOErrorEnum.CANCELLED))
                    return;
            }
            if (cancellable.is_cancelled() || !this._frames)
                return;
            const scales = parseCatScales(bytes);
            for (const [name, frames] of Object.entries(this._frames)) {
                for (const icon of frames)
                    icon.set_scale(scales[name], scales[name]);
            }
        });
    }

    _stop() {
        if (this._timeoutId) {
            GLib.source_remove(this._timeoutId);
            this._timeoutId = 0;
        }
        this._interval = 0;
        if (this._hit) {
            this._hit.disconnect(this._hitPressId);
            Main.layoutManager.removeChrome(this._hit);
            this._hit.destroy();
            this._hit = null;
        }
        this._actor?.destroy();
        this._actor = null;
        this._scalesCancellable?.cancel();
        this._scalesCancellable = null;
        this._frames = null;
        this._shownFrame = null;
        this._brain = null;
    }

    // Where the center of the cat may be on the monitor that contains the
    // point, or on the primary monitor
    _boundsAt(x, y) {
        const layout = Main.layoutManager;
        const monitor = layout.monitors.find(m =>
            x >= m.x && x < m.x + m.width && y >= m.y && y < m.y + m.height) ??
            layout.primaryMonitor ?? layout.monitors[0];
        const area = layout.getWorkAreaForMonitor(monitor.index);
        const half = this._pixelSize / 2;
        return {
            left: area.x + half,
            top: area.y + half,
            right: Math.max(area.x + half, area.x + area.width - half),
            bottom: Math.max(area.y + half, area.y + area.height - half),
        };
    }

    _schedule(interval) {
        if (this._timeoutId)
            GLib.source_remove(this._timeoutId);
        this._interval = interval;
        this._timeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, interval, () => {
            this._tick();
            const wanted = this._brain.state === 'sleep' && !this._brain.pressing
                ? CAT_SLEEP_INTERVAL
                : CAT_INTERVAL;
            if (wanted === this._interval)
                return GLib.SOURCE_CONTINUE;

            // Replace this source with one that runs at the new pace
            this._timeoutId = 0;
            this._schedule(wanted);
            return GLib.SOURCE_REMOVE;
        });
    }

    _tick() {
        const now = GLib.get_monotonic_time();
        const dt = (now - this._lastTime) / 1000000;
        this._lastTime = now;

        const [x, y, mods] = global.get_pointer();
        const cursor = {x, y};
        // The press comes as an event on the cat; the release is polled,
        // because by then the pointer may be anywhere on the screen
        if (this._brain.pressing && !(mods & Clutter.ModifierType.BUTTON1_MASK))
            this._brain.release(cursor);
        // The cat asleep in a sulk opens an eye at the pointer over its body
        const hit = this._hit;
        const hovered = this._brain.state === 'sulk-sleep' &&
            x >= hit.x && x < hit.x + hit.width && y >= hit.y && y < hit.y + hit.height;
        this._brain.step(dt, cursor, hovered, gingerCat());
        this._sync();
    }

    _onPress(event) {
        if (event.get_button() !== Clutter.BUTTON_PRIMARY)
            return Clutter.EVENT_PROPAGATE;

        const [x, y] = event.get_coords();
        this._brain.press({x, y});
        // Wake up at once: a click can be over before a sleepy tick comes
        if (this._interval !== CAT_INTERVAL) {
            this._lastTime = GLib.get_monotonic_time();
            this._schedule(CAT_INTERVAL);
        }
        return Clutter.EVENT_STOP;
    }

    // Moves the actors to where the brain says the cat is
    _sync() {
        const brain = this._brain;
        const half = this._pixelSize / 2;
        const x = Math.round(brain.x - half);
        const y = Math.round(brain.y - half);
        if (x !== this._actor.x || y !== this._actor.y) {
            this._actor.set_position(x, y);
            const hitHalf = this._hit.width / 2;
            this._hit.set_position(Math.round(brain.x - hitHalf), Math.round(brain.y - hitHalf));
        }

        const frame = this._frames[brain.sprite][brain.frame];
        if (frame !== this._shownFrame) {
            if (this._shownFrame)
                this._shownFrame.opacity = 0;
            frame.opacity = 255;
            this._shownFrame = frame;
        }

        const scaleX = brain.mirrored ? -1 : 1;
        if (this._actor.scale_x !== scaleX)
            this._actor.scale_x = scaleX;
    }
}

export default class CalicoCatExtension extends Extension {
    enable() {
        // Shares the Cat settings of the ginger cat, so one switch hides both
        const dir = this.dir.get_parent().get_child(GINGER_UUID).get_child('schemas');
        const source = Gio.SettingsSchemaSource.new_from_directory(
            dir.get_path(), Gio.SettingsSchemaSource.get_default(), false);
        const schema = source.lookup(GINGER_SCHEMA, true);
        if (!schema)
            throw new Error(`Missing extension ${GINGER_UUID}`);
        this._settings = new Gio.Settings({settings_schema: schema});
        this._cat = new DesktopCat(this, this._settings);
    }

    disable() {
        this._cat?.destroy();
        this._cat = null;
        this._settings = null;
    }
}
