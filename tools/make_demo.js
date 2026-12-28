// Writes target/demo.json, a short scene for make_demo.py: the pointer runs around, the
// cats follow, and then they rest.
const fs = require('fs');
const path = require('path');
require('../target/brain.js');

const WIDTH = 720, HEIGHT = 400, FPS = 60, KEEP = 5;
const stops = [[560, 110], [330, 300], [180, 130], [400, 190]];
let seed = 12;
const random = () => (seed = seed * 16807 % 2147483647) / 2147483647;
PET.setup({screens: [[0, 0, WIDTH, HEIGHT, 0, 0, WIDTH, HEIGHT]], size: 96, ring: 120, random: [random, random]});

let [x, y] = [120, 250];
const scene = [];
for (let n = 0; n < FPS * 12; n++) {
    const [goalX, goalY] = stops[Math.min(stops.length - 1, Math.floor(n / (FPS * 1.5)))];
    x += (goalX - x) * 0.05;
    y += (goalY - y) * 0.05;
    const cats = PET.step(1 / FPS, x, y, false).split(';').slice(0, 2).map(c => c.split(',').map(Number));
    if (n % KEEP === 0)
        scene.push({pointer: [x, y], cats});
}
const names = PET.frameNames();
fs.writeFileSync(path.join(__dirname, '../target/demo.json'), JSON.stringify({WIDTH, HEIGHT, delay: 1000 * KEEP / FPS, names, scene}));
