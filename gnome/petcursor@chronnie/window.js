// SPDX-License-Identifier: GPL-3.0-or-later
// The settings window. The core says which controls there are, as for the other programs.
import Adw from 'gi://Adw';
import Gdk from 'gi://Gdk';
import GLib from 'gi://GLib';
import Gtk from 'gi://Gtk';

import {Core, readSettings, writeSettings} from './core.js';

const PREVIEW_SIZE = 200;
const PREVIEW_TICK = 83;
const SAVE_DELAY = 300;

// A row of the window, with ways to show a value and to say whether it matters. `changed`
// is called with the new value, as text.
function makeRow({label, kind, options}, changed) {
    switch (kind) {
    case 'text': {
        const row = new Adw.EntryRow({title: label});
        row.connect('changed', () => changed(row.text));
        // The core trims names, which must not disturb someone who is typing
        return {row, show: value => row.text.trim() === value || (row.text = value)};
    }
    case 'check': {
        const row = new Adw.SwitchRow({title: label});
        row.connect('notify::active', () => changed(row.active ? '1' : '0'));
        return {row, show: value => (row.active = value === '1')};
    }
    case 'choice': {
        const row = new Adw.ComboRow({title: label, model: Gtk.StringList.new(options)});
        row.connect('notify::selected', () => {
            if (row.selected !== Gtk.INVALID_LIST_POSITION)
                changed(`${row.selected}`);
        });
        return {row, show: value => (row.selected = Number(value))};
    }
    case 'color': {
        const row = new Adw.ActionRow({title: label});
        const button = new Gtk.ColorDialogButton({
            dialog: new Gtk.ColorDialog({title: label, with_alpha: false}),
            valign: Gtk.Align.CENTER,
        });
        button.connect('notify::rgba', () => {
            const {red, green, blue} = button.rgba;
            changed([red, green, blue].map(v => Math.round(v * 255)).join(','));
        });
        row.add_suffix(button);
        row.activatable_widget = button;
        return {
            row,
            button,
            show: value => {
                const [red, green, blue] = value.split(',').map(v => Number(v) / 255);
                const rgba = new Gdk.RGBA({red, green, blue, alpha: 1});
                if (!button.rgba.equal(rgba))
                    button.rgba = rgba;
            },
        };
    }
    case 'slider': {
        const row = new Adw.ActionRow({title: label});
        const scale = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, Number(options[0]), Number(options[1]), 1);
        scale.set({width_request: 220, draw_value: true, value_pos: Gtk.PositionType.LEFT, valign: Gtk.Align.CENTER});
        scale.connect('value-changed', () => changed(`${Math.round(scale.get_value())}`));
        row.add_suffix(scale);
        return {row, scale, show: value => scale.set_value(Number(value))};
    }
    }
    throw new Error(`Unknown kind of field: ${kind}`);
}

// Fills an Adw.PreferencesWindow. dir is the folder of the extension.
export function fillWindow(window, dir) {
    const core = new Core(dir);
    core.text = readSettings();
    let pet = 0;
    let tick = 0;
    let saveTimer = 0;
    // Showing values also signals a change; those are not the user's
    let showing = false;

    const save = () => {
        if (saveTimer)
            GLib.source_remove(saveTimer);
        saveTimer = 0;
        writeSettings(core.text);
    };
    const saveLater = () => {
        saveTimer ||= GLib.timeout_add(GLib.PRIORITY_DEFAULT, SAVE_DELAY, () => {
            saveTimer = 0;
            save();
            return GLib.SOURCE_REMOVE;
        });
    };

    const page = new Adw.PreferencesPage();
    window.add(page);

    // Which pet, and how it looks
    const top = new Adw.PreferencesGroup();
    page.add(top);
    const box = new Gtk.Box({orientation: Gtk.Orientation.VERTICAL, spacing: 12});
    top.add(box);
    const tabs = new Gtk.Box({css_classes: ['linked'], homogeneous: true});
    box.append(tabs);
    const picture = new Gtk.Picture({
        width_request: PREVIEW_SIZE,
        height_request: PREVIEW_SIZE,
        halign: Gtk.Align.CENTER,
        css_classes: ['petcursor-preview'],
        can_shrink: true,
    });
    const css = new Gtk.CssProvider();
    css.load_from_string('.petcursor-preview { background: #94b3d1; border-radius: 12px; }');
    Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION);
    box.append(picture);
    const buttons = new Gtk.Box({spacing: 12, halign: Gtk.Align.CENTER});
    box.append(buttons);
    const addButton = new Gtk.Button({label: 'Add a pet'});
    const removeButton = new Gtk.Button({label: 'Remove this pet'});
    buttons.append(addButton);
    buttons.append(removeButton);

    const group = new Adw.PreferencesGroup();
    page.add(group);
    const rows = core.fields.map(field => {
        const row = makeRow(field, value => {
            if (showing)
                return;
            core.set(field.index, pet, value);
            refresh();
            saveLater();
        });
        group.add(row.row);
        return {...field, ...row};
    });
    const nameField = rows.find(r => r.kind === 'text').index;

    const drawPreview = () => {
        if (!core.petCount) {
            picture.paintable = null;
            return;
        }
        const n = core.imageSize;
        const {pixels} = core.draw(pet, core.previewFrame(tick));
        picture.paintable = Gdk.MemoryTexture.new(n, n, Gdk.MemoryFormat.R8G8B8A8, new GLib.Bytes(pixels), n * 4);
    };

    const refresh = () => {
        showing = true;
        pet = Math.max(0, Math.min(pet, core.petCount - 1));
        while (tabs.get_first_child())
            tabs.remove(tabs.get_first_child());
        for (let i = 0; i < core.petCount; i++) {
            const tab = new Gtk.ToggleButton({label: core.get(nameField, i) || '–', active: i === pet});
            tab.connect('clicked', () => {
                pet = i;
                refresh();
            });
            tabs.append(tab);
        }
        addButton.sensitive = core.canAdd;
        removeButton.sensitive = core.petCount > 0;
        for (const row of rows) {
            row.row.sensitive = core.enabled(row.index, pet);
            const value = core.get(row.index, pet);
            // Without pets there are no values
            if (value !== '' || row.kind === 'text')
                row.show(value);
        }
        showing = false;
        drawPreview();
    };

    addButton.connect('clicked', () => {
        pet = core.add();
        refresh();
        saveLater();
    });
    removeButton.connect('clicked', () => {
        core.remove(pet);
        refresh();
        saveLater();
    });

    const previewTimer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, PREVIEW_TICK, () => {
        tick++;
        drawPreview();
        return GLib.SOURCE_CONTINUE;
    });
    window.connect('close-request', () => {
        GLib.source_remove(previewTimer);
        if (saveTimer)
            save();
        return false;
    });
    window.title = 'PetCursor Settings';
    window.set_default_size(560, 820);
    refresh();
    // For the tests
    return {core, rows, addButton, removeButton, save, get pet() {
        return pet;
    }};
}
