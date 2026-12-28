// Simulates hours of pointer movement on two screens, also into the corners, and fails if
// the calico cat ever gets too close to the ginger one.
require('../target/brain.js');

const SIZE = 96, HOURS = 3, FPS = 60;
const MIN_GAP = SIZE * 1.1;
const SCREENS = [[0, 0, 1920, 1080, 0, 30, 1920, 1010], [1920, 0, 1280, 1024, 1920, 0, 1280, 984]];
PET.setup({screens: SCREENS, size: SIZE, ring: 150});

let x = 900, y = 500, goal = [x, y], wait = 0;
let min = Infinity, jumps = 0, last = null;
for (let n = 0; n < HOURS * 3600 * FPS; n++) {
    if (wait-- <= 0) {
        const s = SCREENS[Math.random() < 0.6 ? 0 : 1];
        const corner = Math.random() < 0.25;
        const pick = () => corner ? Math.round(Math.random()) * 0.998 + 0.001 : Math.random();
        goal = [s[0] + pick() * s[2], s[1] + pick() * s[3]];
        wait = FPS * (1 + Math.random() * 14);
    }
    const distance = Math.hypot(goal[0] - x, goal[1] - y);
    if (distance > 0) {
        const step = Math.min(distance, 22) / distance;
        x += (goal[0] - x) * step;
        y += (goal[1] - y) * step;
    }
    PET.step(1 / FPS, x, y, false);
    const [ginger, calico] = PET.cats();
    if (n > 2 * FPS)
        min = Math.min(min, Math.hypot(ginger.x - calico.x, ginger.y - calico.y));
    if (last && Math.hypot(calico.x - last[0], calico.y - last[1]) > 16)
        jumps++;
    last = [calico.x, calico.y];
}
console.log(`${HOURS} hours: closest ${min.toFixed(0)}px (limit ${MIN_GAP.toFixed(0)}px), ${(jumps / HOURS).toFixed(1)} jumps an hour`);
if (!(min >= MIN_GAP - 1))
    process.exit(1);
