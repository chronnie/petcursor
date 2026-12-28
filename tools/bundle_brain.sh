#!/bin/bash
# Bundles the JavaScript brain of the GNOME extension into target/brain.js, which
# runs in Node. The other tools and the parity test need it.
set -eu
cd "$(dirname "$0")/.."
ext=gnome/calico-cat@petcursor
mkdir -p target
{
    echo "(function () { 'use strict';"
    sed -E 's/^export //' "$ext/catBrain.js"
    # clamp is already defined by catBrain.js
    sed -E '/^import /d; s/^export //; s/^const clamp = .*$//' "$ext/calicoBrain.js"
    cat tools/js_glue.js
    echo "})();"
} > target/brain.js
