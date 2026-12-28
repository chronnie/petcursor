// SPDX-License-Identifier: GPL-3.0-or-later
// Works the settings window like a user would: gjs -m window.js <folder of the extension>
import Adw from 'gi://Adw?version=1';
import GLib from 'gi://GLib';
import Graphene from 'gi://Graphene';
import Gtk from 'gi://Gtk?version=4.0';
import {exit, programArgs} from 'system';
import Gio from 'gi://Gio';

const dir = Gio.File.new_for_path(programArgs[0]);
const {fillWindow} = await import(dir.get_child('window.js').get_uri());
const {readSettings} = await import(dir.get_child('core.js').get_uri());
const OUT = GLib.getenv('PETCURSOR_TEST');

let result = 1;
const sleep = ms => new Promise(resolve => GLib.timeout_add(GLib.PRIORITY_DEFAULT, ms, () => {
    resolve();
    return GLib.SOURCE_REMOVE;
}));
function check(ok, what) {
    if (!ok)
        throw new Error(`failed: ${what}`);
    print(`ok: ${what}`);
}

const app = new Adw.Application({application_id: 'org.example.PetCursorTest'});
app.connect('activate', async () => {
    try {
        const window = new Adw.PreferencesWindow({application: app});
        const ui = fillWindow(window, dir);
        window.present();
        const {core} = ui;
        const field = label => ui.rows.find(r => r.label === label);
        const value = label => core.get(field(label).index, ui.pet);
        await sleep(1000);
        check(core.petCount === 3 && !ui.addButton.sensitive, 'three pets are all there can be');
        ui.removeButton.emit('clicked');
        check(core.petCount === 2, 'remove a pet');
        ui.addButton.emit('clicked');
        check(core.petCount === 3 && ui.pet === 2, 'add a pet');
        field('Look').row.selected = 9;
        check(value('Animal') === '1' && value('Name') === 'Beagle', 'choose a look');
        check(field('Animal').row.selected === 1, 'the other controls follow');
        field('Main color').button.rgba = field('Belly and paws').button.rgba;
        check(value('Main color') === value('Belly and paws'), 'choose a color');
        check(field('Look').row.selected === 0, 'which is a look of its own');
        field('Look').row.selected = 9;
        check(field('Look').row.selected === 9 && value('Main color') !== value('Belly and paws'), 'go back to a look');
        field('Size').scale.set_value(140);
        check(value('Size') === '140', 'move a slider');
        field('Name').row.text = 'Rex';
        check(value('Name') === 'Rex', 'write a name');
        field('Show on the screen').row.active = false;
        check(value('Show on the screen') === '0', 'hide a pet');
        await sleep(1000);
        check(readSettings() === core.text && core.text.includes('Rex'), 'the settings are saved');

        const paintable = new Gtk.WidgetPaintable({widget: window});
        const [w, h] = [window.get_width(), window.get_height()];
        const snapshot = new Gtk.Snapshot();
        paintable.snapshot(snapshot, w, h);
        const node = snapshot.to_node();
        // GNOME 50 has nothing to give here without a real screen
        if (node) {
            const bounds = new Graphene.Rect({size: new Graphene.Size({width: w, height: h})});
            window.get_native().get_renderer().render_texture(node, bounds).save_to_png(`${OUT}/settings.png`);
        }
        window.close();
        result = 0;
    } catch (e) {
        printerr(`${e}\n${e.stack}`);
    }
    app.quit();
});
await app.runAsync([]);
exit(result);
