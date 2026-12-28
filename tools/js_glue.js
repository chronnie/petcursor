// The JavaScript twin of crates/brain/src/lib.rs, appended by bundle_brain.sh.
// Coordinates have their origin at the top left, with y pointing down.
const FIRST_FRAME = {};
let frameCount = 0;
for (const name of Object.keys(SPRITES)) {
    FIRST_FRAME[name] = frameCount;
    frameCount += SPRITES[name];
}
const HIT_SIZE = 0.4;
let screens = [], size = 96, ring = 150, cats = [null, null];

function boundsAt(x, y) {
    const m = screens.find(r => x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]) || screens[0];
    const half = size / 2;
    // m[4..7] is the work area, without the menu bar or the taskbar
    return {
        left: m[4] + half,
        top: m[5] + half,
        right: Math.max(m[4] + half, m[4] + m[6] - half),
        bottom: Math.max(m[5] + half, m[5] + m[7] - half),
    };
}

globalThis.PET = {
    frameCount,
    frameNames: () => Object.entries(SPRITES).flatMap(([name, count]) => Array.from({length: count}, (_, i) => `${name}-${i}`)),
    // random - one source of random numbers per cat
    setup(options) {
        ({screens, size, ring} = options);
        const random = options.random ?? [Math.random, Math.random];
        const b = boundsAt(screens[0][0] + 1, screens[0][1] + 1);
        cats = [
            new CatBrain({size, stopDistance: ring, x: (b.left + b.right) / 2, y: (b.top + b.bottom) / 2, boundsAt, random: random[0]}),
            new CalicoBrain({size, ring, x: b.right, y: b.bottom, boundsAt, random: random[1]}),
        ];
    },
    press(i, x, y) {
        cats[i].press({x, y});
    },
    // Returns "frame,mirrored,x,y,interactive" for each cat and whether both sleep, split by ";"
    step(dt, x, y, down) {
        const cursor = {x, y};
        const over = c => Math.abs(x - c.x) < size * HIT_SIZE / 2 && Math.abs(y - c.y) < size * HIT_SIZE / 2;
        let asleep = true;
        const out = cats.map((c, i) => {
            if (c.pressing && !down)
                c.release(cursor);
            const hovered = c.state === 'sulk-sleep' && over(c);
            if (i === 0)
                c.tick(dt, cursor, hovered);
            else
                c.step(dt, cursor, hovered, cats[0]);
            if (c.state !== 'sleep' || c.pressing)
                asleep = false;
            return [FIRST_FRAME[c.sprite] + c.frame, c.mirrored ? 1 : 0, Math.round(c.x), Math.round(c.y),
                over(c) || c.pressing ? 1 : 0].join(',');
        });
        return `${out.join(';')};${asleep ? 1 : 0}`;
    },
    cats: () => cats,
};
