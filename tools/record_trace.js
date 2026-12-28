// Drives the JavaScript brain with a made-up user who moves, shakes, clicks, holds and
// throws, and records every input and result for crates/brain/tests/matches_js.rs.
const fs = require('fs');
const path = require('path');
require('../target/brain.js');

const STEPS = 400000;
const SEED = 41; // the one matches_js.rs gives to World::new

// The generator and the seeds of the Rust brain
const base = SEED % 2147483646 + 1;
const catRandom = i => {
    let s = (base + i * 7919) % 2147483646 + 1;
    return () => (s = s * 16807 % 2147483647) / 2147483647;
};
let state = 5;
const random = () => (state = state * 48271 % 2147483647) / 2147483647;

PET.setup({
    screens: [[0, 0, 1920, 1080, 0, 30, 1920, 1010], [1920, 0, 1280, 1024, 1920, 0, 1280, 984]],
    size: 97, ring: 150, random: [catRandom(0), catRandom(1)],
});

let x = 900, y = 500, goalX = x, goalY = y;
let wait = 0, down = false, hold = 0, shake = 0, seen = null;
const lines = [], frames = new Set();
for (let n = 0; n < STEPS; n++) {
    const dt = random() < 0.02 ? 0.03 + random() * 0.1 : 1 / 64;
    if (shake > 0) {
        shake--;
        x += (n % 8 < 4 ? 1 : -1) * 14;
    } else {
        if (wait-- <= 0) {
            const choice = random();
            wait = 40 + random() * 900;
            if (choice < 0.35 && seen) {
                // Go to a cat, sometimes to its head
                [goalX, goalY] = seen[random() < 0.5 ? 0 : 1];
                goalY -= random() < 0.4 ? 8 : 0;
                wait = 60;
            } else if (choice < 0.4) {
                shake = 40;
            } else if (choice < 0.5) {
                goalX = x + (random() - 0.5) * 60;
                goalY = y + (random() - 0.5) * 60;
            } else {
                goalX = random() * 3200;
                goalY = random() * 1020;
            }
        }
        const speed = 0.05 + 0.15 * (n % 1000) / 1000;
        x += (goalX - x) * speed;
        y += (goalY - y) * speed;
    }

    let pressed = -1;
    if (down) {
        if (--hold <= 0) {
            down = false;
        } else if (hold < 20 && random() < 0.3) {
            goalX = x + (random() - 0.5) * 600;
            goalY = y - random() * 200;
        }
    } else if (seen && random() < 0.05) {
        pressed = seen.findIndex(c => Math.hypot(c[0] - x, c[1] - y) < 18);
        if (pressed >= 0) {
            down = true;
            hold = random() < 0.5 ? 4 : 30 + random() * 60;
            PET.press(pressed, x, y);
        }
    }

    const result = PET.step(dt, x, y, down);
    const cats = result.split(';').slice(0, 2).map(c => c.split(',').map(Number));
    seen = cats.map(c => [c[2], c[3]]);
    cats.forEach(c => frames.add(c[0]));
    lines.push(`${[dt, x, y, down ? 1 : 0, pressed].join(',')}|${result}`);
}
fs.writeFileSync(path.join(__dirname, '../crates/brain/tests/trace.txt'), lines.join('\n'));
console.log(`${lines.length} steps, ${frames.size} of ${PET.frameCount} frames shown`);
if (frames.size !== PET.frameCount)
    process.exit(1);
