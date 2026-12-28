// SPDX-License-Identifier: GPL-3.0-or-later
// Plays a user inside a GNOME Shell without a screen, see ../run.sh
import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const UUID = 'petcursor@chronnie';
const OUT = GLib.getenv('PETCURSOR_TEST');
// ExtensionState.ACTIVE
const STATE_ACTIVE = 1;

const sleep = ms => new Promise(resolve => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => {
    resolve();
    return GLib.SOURCE_REMOVE;
}));

function check(ok, what) {
    if (!ok)
        throw new Error(`failed: ${what}`);
    console.log(`PETCURSOR ok: ${what}`);
}

export default class Driver {
    enable() {
        this._run().then(() => this._end('passed'), e => {
            console.log(`PETCURSOR ${e}\n${e.stack}`);
            this._end('failed');
        });
    }

    disable() {}

    _end(result) {
        GLib.file_set_contents(`${OUT}/result`, result);
    }

    _move(x, y) {
        this._mouse.notify_absolute_motion(GLib.get_monotonic_time(), x, y);
        [this._x, this._y] = [x, y];
    }

    async _glide(x, y, ms) {
        const [fromX, fromY] = [this._x, this._y];
        const steps = Math.ceil(ms / 16);
        for (let i = 1; i <= steps; i++) {
            this._move(fromX + (x - fromX) * i / steps, fromY + (y - fromY) * i / steps);
            await sleep(16);
        }
    }

    _button(down) {
        this._mouse.notify_button(GLib.get_monotonic_time(), Clutter.BUTTON_PRIMARY,
            down ? Clutter.ButtonState.PRESSED : Clutter.ButtonState.RELEASED);
    }

    async _screenshot(name) {
        const stream = Gio.File.new_for_path(`${OUT}/${name}.png`).replace(null, false, 0, null);
        await new Shell.Screenshot().screenshot(true, stream);
        stream.close(null);
    }

    async _run() {
        await sleep(4000);
        for (let i = 0; i < 10 && Main.overview.visible; i++) {
            Main.overview.hide();
            await sleep(500);
        }
        const seat = Clutter.get_default_backend().get_default_seat();
        this._mouse = seat.create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
        this._move(640, 360);

        const extension = () => Main.extensionManager.lookup(UUID);
        check(extension()?.state === STATE_ACTIVE, `the extension runs (${extension()?.state} ${extension()?.error})`);
        const pets = () => extension().stateObj._pets;
        const center = p => [p.actor.x + p.actor.width / 2, p.actor.y + p.actor.height / 2];
        const distance = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
        const pointer = () => [this._x, this._y];
        const apart = () => {
            const all = pets();
            return all.every((a, i) => all.slice(0, i).every(b =>
                distance(center(a), center(b)) > (a.actor.width + b.actor.width) / 2));
        };

        check(pets().length === 3, 'there are three pets');
        let together = true;
        const watch = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 16, () => {
            together &&= !this._watching || apart();
            return GLib.SOURCE_CONTINUE;
        });
        await this._glide(300, 200, 800);
        await sleep(2500);
        this._watching = true;
        await this._glide(900, 250, 1000);
        await this._screenshot('chase');
        await sleep(2500);
        const [first, second, third] = pets();
        check(distance(center(first), pointer()) < 200, 'the first pet follows the pointer');
        check(distance(center(second), pointer()) < 260, 'the second pet follows the pointer');
        check(center(third)[0] > 1150 && center(third)[1] > 600, 'the third pet stays in its corner');
        await this._screenshot('rest');
        await this._glide(400, 400, 900);
        await sleep(2500);
        check(together, 'they never overlapped');
        this._watching = false;

        // A short click starts a trick. The second pet does not hunt the pointer.
        await this._glide(...center(second), 500);
        await sleep(300);
        await this._glide(...center(second), 100);
        const size = second.actor.width;
        check(distance(center(second), pointer()) < size * 0.2, 'the pointer is on the second pet');
        const before = second._frame;
        this._button(true);
        await sleep(60);
        this._button(false);
        await sleep(400);
        check(second._frame !== before, 'a click starts a trick');
        await sleep(3000);

        // Pick it up, carry it and throw it
        await this._glide(...center(second), 400);
        await this._glide(...center(second), 100);
        this._button(true);
        await sleep(600);
        await this._glide(700, 300, 700);
        check(distance(center(second), pointer()) < size, 'a pet can be carried');
        await this._screenshot('carry');
        await this._glide(800, 280, 120);
        this._button(false);
        await sleep(1500);
        check(distance(center(second), pointer()) > size * 0.4, 'a pet can be thrown');

        // Settings written by someone else are used at once
        const {readSettings, writeSettings} = await import(`file://${extension().path}/core.js`);
        const text = readSettings();
        writeSettings(text.replace(/\n\[pet\](?![\s\S]*\[pet\])[\s\S]*$/, '\n'));
        await sleep(800);
        check(pets().length === 2, 'a pet can be removed');
        writeSettings(text);
        await sleep(800);
        check(pets().length === 3, 'and come back');

        // As the lock screen does
        extension().stateObj.disable();
        check(!Main.panel.statusArea[UUID], 'it leaves nothing behind');
        extension().stateObj.enable();
        await sleep(500);
        check(pets().length === 3, 'it can be turned on again');
        const items = Main.panel.statusArea[UUID].menu._getMenuItems();
        items[0].toggle();
        await sleep(500);
        check(pets().length === 2, 'the menu hides a pet');
        GLib.source_remove(watch);
    }
}
