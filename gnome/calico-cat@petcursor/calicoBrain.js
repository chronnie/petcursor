/* calicoBrain.js - SPDX-License-Identifier: GPL-3.0-or-later
 *
 * The calico cat. It reuses CatBrain from Eye and Mouse Extended, but instead of
 * running straight to the pointer it runs to a seat on a circle around it, away
 * from where the ginger cat sits.
 */
import {BASE_SIZE, CatBrain} from './catBrain.js';

const ARRIVE = 8;               // counts as arrived, for a cat of the original size
const PUSH_SPEED = 620;         // how fast it steps aside; faster than the ginger cat runs
const LAP_CHANCE = 0.4;         // chance of running a lap in each rest
const LAP_LEAD = 0.55;          // how far ahead of the cat the lap target goes, in radians
const LAP_TIMEOUT = 20;
const STEP = Math.PI / 12;

const wrap = a => Math.atan2(Math.sin(a), Math.cos(a));
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const inside = (p, b) => p.x >= b.left && p.x <= b.right && p.y >= b.top && p.y <= b.bottom;
const around = (c, r, a) => ({x: c.x + r * Math.cos(a), y: c.y + r * Math.sin(a)});
const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);

export class CalicoBrain extends CatBrain {
    // ring - distance from the pointer to the seat, in pixels
    constructor({ring, ...options}) {
        super({...options, stopDistance: ARRIVE * options.size / BASE_SIZE});
        this._ring = Math.max(ring, options.size * 0.6);
        // The zone around the ginger cat it never enters, and the wider
        // one in which it already starts to step aside
        this._separation = options.size * 1.15;
        this._buffer = options.size * 1.4;
        this._real = {x: options.x, y: options.y};
        this._side = 1;
        this._lap = null;
        this._lapDecided = false;
        this._stuckTime = 0;
        this._settled = null;
    }

    // Shaking only counts when the real pointer is next to the cat
    _cursorShook(target, distance, dt) {
        return super._cursorShook(this._real, dist(this._real, this), dt);
    }

    // Where the ginger cat sits, or is going to sit
    _otherRest(cursor, other, bounds) {
        const d = dist(other, cursor);
        const r = Math.min(d, other.stopDistance ?? this._ring);
        const p = d > 0 ? around(cursor, r, Math.atan2(other.y - cursor.y, other.x - cursor.x)) : cursor;
        return {x: clamp(p.x, bounds.left, bounds.right), y: clamp(p.y, bounds.top, bounds.bottom)};
    }

    // The nearest free seat on the circle around the pointer
    _seat(cursor, other) {
        const bounds = this._boundsAt(cursor.x, cursor.y);
        const own = Math.atan2(this.y - cursor.y, this.x - cursor.x);
        const rest = other && this._otherRest(cursor, other, bounds);
        if (rest) {
            const diff = wrap(own - Math.atan2(rest.y - cursor.y, rest.x - cursor.x));
            if (Math.abs(diff) > 0.15)
                this._side = Math.sign(diff);
        }
        let best = null, bestGap = -1;
        for (let i = 0; i <= 12; i++) {
            for (const side of i ? [this._side, -this._side] : [1]) {
                const spot = around(cursor, this._ring, own + side * i * STEP);
                const fits = inside(spot, bounds);
                spot.x = clamp(spot.x, bounds.left, bounds.right);
                spot.y = clamp(spot.y, bounds.top, bounds.bottom);
                const gap = rest ? dist(spot, rest) : Infinity;
                if (fits && gap >= this._buffer)
                    return spot;
                if (gap > bestGap) {
                    best = spot;
                    bestGap = gap;
                }
            }
        }
        return best;
    }

    _maybeStartLap(cursor, other) {
        if (this.state !== 'groom') {
            this._lapDecided = false;
            return;
        }
        if (this._lapDecided || this._restTime < 2.5)
            return;
        this._lapDecided = true;
        const otherGap = other ? dist(other, cursor) : 0;
        const radius = Math.max(this._ring, otherGap + this._buffer * 1.05);
        const b = this._boundsAt(cursor.x, cursor.y);
        const fits = cursor.x - radius >= b.left && cursor.x + radius <= b.right &&
            cursor.y - radius >= b.top && cursor.y + radius <= b.bottom;
        if (!fits || radius > this._ring * 2.5 || this._random() >= LAP_CHANCE)
            return;
        this._lap = {
            cursor, radius, turned: 0, time: 0,
            dir: this._random() < 0.5 ? -1 : 1,
            angle: Math.atan2(this.y - cursor.y, this.x - cursor.x),
        };
    }

    _lapTarget(dt, cursor) {
        const lap = this._lap;
        const angle = Math.atan2(this.y - cursor.y, this.x - cursor.x);
        lap.turned += wrap(angle - lap.angle) * lap.dir;
        lap.angle = angle;
        lap.time += dt;
        if (lap.turned >= 2 * Math.PI || lap.time > LAP_TIMEOUT ||
            dist(cursor, lap.cursor) > 40 || !['run', 'groom', 'turn'].includes(this.state)) {
            this._lap = null;
            return null;
        }
        return around(cursor, lap.radius, angle + lap.dir * LAP_LEAD);
    }

    // The nearest point on the screen that is exactly radius away from the ginger cat
    _edgeOf(other, radius) {
        const own = Math.atan2(this.y - other.y, this.x - other.x);
        for (let i = 0; i <= 36; i++) {
            for (const side of i ? [this._side, -this._side] : [1]) {
                const p = around(other, radius, own + side * i * Math.PI / 36);
                // It may be on the next screen
                if (inside(p, this._boundsAt(p.x, p.y)))
                    return p;
            }
        }
        return null;
    }

    // Steps aside smoothly in the outer zone, and never stays in the inner one
    _keepApart(dt, other) {
        const gap = dist(this, other);
        if (gap >= this._buffer)
            return;
        const p = this._edgeOf(other, this._buffer);
        if (p) {
            const d = dist(this, p);
            const move = Math.min(d, PUSH_SPEED * this._k * Math.min(dt, 0.05) *
                (this._buffer - gap) / (this._buffer - this._separation));
            if (d > 0) {
                this.x += (p.x - this.x) * move / d;
                this.y += (p.y - this.y) * move / d;
            }
        }
        if (dist(this, other) < this._separation) {
            const edge = this._edgeOf(other, this._separation);
            if (edge) {
                this.x = edge.x;
                this.y = edge.y;
            }
        }
        if (['groom', 'sleep', 'sleep-ear'].includes(this.state) && gap < this._separation)
            this.state = 'run';
    }

    // When it runs without getting anywhere, because the ginger cat is in the
    // way, it sits down right there until the pointer or the ginger cat moves
    _checkStuck(dt, cursor, other) {
        if (this._settled && (dist(cursor, this._settled.cursor) > 30 ||
            !other || dist(other, this._settled.other) > 30))
            this._settled = null;
        const area = this._stuckFrom;
        if (this.state !== 'run' || !area || dist(this, area) > 12 * this._k) {
            this._stuckFrom = {x: this.x, y: this.y};
            this._stuckTime = 0;
            return;
        }
        this._stuckTime += dt;
        if (this._stuckTime > 0.35 && other) {
            this._settled = {cursor, other: {x: other.x, y: other.y}};
            this._stuckTime = 0;
            this._lap = null;
        }
    }

    // other - {x, y, stopDistance} of the ginger cat, or null
    step(dt, cursor, hovered, other) {
        this._real = cursor;
        const busy = this.pressing || ['held', 'thrown', 'landed', 'avoid', 'sulk-sleep'].includes(this.state);
        if (busy) {
            this._lap = null;
            this.tick(dt, cursor, hovered);
            // Leave it alone while it is held or thrown; a fleeing cat still has to step aside
            if (other && !this.pressing && ['avoid', 'sulk-sleep'].includes(this.state))
                this._keepApart(dt, other);
            return;
        }
        this._maybeStartLap(cursor, other);
        const target = (this._lap && this._lapTarget(dt, cursor)) ??
            (this._settled ? {x: this.x, y: this.y} : this._seat(cursor, other));
        this.tick(dt, target, hovered);
        if (other)
            this._keepApart(dt, other);
        this._checkStuck(dt, cursor, other);
        // At rest it faces the pointer
        if (this.state === 'groom' || this.state === 'sleep')
            this._facingLeft = cursor.x < this.x;
    }
}
