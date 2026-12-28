// SPDX-License-Identifier: GPL-3.0-or-later
import {ExtensionPreferences} from 'resource:///org/gnome/Shell/Extensions/js/extensions/prefs.js';
import {fillWindow} from './window.js';

export default class PetCursorPreferences extends ExtensionPreferences {
    fillPreferencesWindow(window) {
        fillWindow(window, this.dir);
    }
}
