// Lớp nối giữa não mèo và vỏ của từng hệ điều hành. Toạ độ: gốc trên-trái, y hướng xuống.
const FRAMES = [], FRAME_AT = {};
for (const name of Object.keys(SPRITES)) {
    FRAME_AT[name] = FRAMES.length;
    for (let i = 0; i < SPRITES[name]; i++)
        FRAMES.push(name + '-' + i);
}
const HIT = 0.4;
let monitors = [], size = 96, ring = 150, cats = [null, null], on = [true, true];

function boundsAt(x, y) {
    const m = monitors.find(r => x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]) || monitors[0];
    const half = size / 2;
    // m[4..7] là vùng làm việc, đã trừ thanh menu / taskbar
    return {left: m[4] + half, top: m[5] + half,
        right: Math.max(m[4] + half, m[4] + m[6] - half), bottom: Math.max(m[5] + half, m[5] + m[7] - half)};
}
function make(i) {
    const m = monitors[0], b = boundsAt(m[0] + 1, m[1] + 1);
    return i === 0
        ? new CatBrain({size, stopDistance: ring, x: (b.left + b.right) / 2, y: (b.top + b.bottom) / 2, boundsAt})
        : new TamTheBrain({size, ring, x: b.right, y: b.bottom, boundsAt});
}
globalThis.MEO = {
    frames: () => FRAMES.join(','),
    // neo của mỗi hình khi phóng: chân chạm đất, riêng lúc bị nhấc là chỗ gáy
    anchor: name => name === 'held' ? 0.5 - HELD_OFFSET / BASE_SIZE : 300 / 384,
    setMonitors(json) { monitors = JSON.parse(json); },
    setup(newSize, newRing, orange, calico) {
        const changed = newSize !== size || newRing !== ring;
        size = newSize; ring = newRing; on = [orange, calico];
        for (const i of [0, 1])
            cats[i] = on[i] ? (changed || !cats[i] ? make(i) : cats[i]) : null;
    },
    press(i, x, y) { if (cats[i]) cats[i].press({x, y}); },
    // Trả về "khung,lật,x,y,trong_vùng_bấm;..." cho từng mèo, rỗng nếu tắt; cuối là 1 nếu tất cả đang ngủ
    step(dt, x, y, down) {
        const cursor = {x, y};
        const over = c => Math.abs(x - c.x) < size * HIT / 2 && Math.abs(y - c.y) < size * HIT / 2;
        let asleep = true;
        const out = [];
        for (const i of [0, 1]) {
            const c = cats[i];
            if (!c) { out.push(''); continue; }
            if (c.pressing && !down) c.release(cursor);
            const hovered = c.state === 'sulk-sleep' && over(c);
            if (i === 0) c.tick(dt, cursor, hovered);
            else c.step(dt, cursor, hovered, cats[0]);
            if (c.state !== 'sleep' || c.pressing) asleep = false;
            out.push([FRAME_AT[c.sprite] + c.frame, c.mirrored ? 1 : 0, Math.round(c.x), Math.round(c.y), over(c) || c.pressing ? 1 : 0].join(','));
        }
        return out.join(';') + ';' + (asleep ? 1 : 0);
    },
    gap: () => cats[0] && cats[1] ? Math.hypot(cats[0].x - cats[1].x, cats[0].y - cats[1].y) : -1,
};
