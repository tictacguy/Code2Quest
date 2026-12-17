import { Rng } from "./rng";

export const WALL = 0;
export const FLOOR = 1;

export interface Room {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Point {
  x: number;
  y: number;
}

export interface DungeonMap {
  w: number;
  h: number;
  tiles: Uint8Array;
  rooms: Room[];
  start: Point;
  exit: Point; // stairs, or the boss's spot on the last floor
}

export function center(room: Room): Point {
  return { x: room.x + Math.floor(room.w / 2), y: room.y + Math.floor(room.h / 2) };
}

function overlaps(a: Room, b: Room): boolean {
  // One tile of wall kept between rooms.
  return a.x - 1 < b.x + b.w && a.x + a.w + 1 > b.x && a.y - 1 < b.y + b.h && a.y + a.h + 1 > b.y;
}

/**
 * Rooms joined in sequence by L-shaped corridors. The first room is the start; the exit goes in
 * the room farthest from it. With `arena`, the last room is a large hall for the boss.
 */
export function generateMap(seed: number, arena = false, w = 44, h = 30): DungeonMap {
  const rng = new Rng(seed);
  const tiles = new Uint8Array(w * h);
  const rooms: Room[] = [];
  const targetRooms = arena ? 5 : rng.int(6, 8);

  if (arena) rooms.push({ x: w - 17, y: Math.floor(h / 2) - 6, w: 14, h: 11 });
  for (let tries = 0; rooms.length < targetRooms && tries < 400; tries++) {
    const room = { x: 0, y: 0, w: rng.int(4, 8), h: rng.int(4, 6) };
    room.x = rng.int(1, w - room.w - 2);
    room.y = rng.int(1, h - room.h - 2);
    if (!rooms.some((r) => overlaps(r, room))) rooms.push(room);
  }
  if (arena) rooms.push(rooms.shift()!); // the hall is visited last

  // Order rooms left to right so corridors don't criss-cross too much (the arena stays last).
  const body = arena ? rooms.slice(0, -1) : rooms;
  body.sort((a, b) => a.x - b.x);
  const ordered = arena ? [...body, rooms[rooms.length - 1]] : body;

  const carve = (x: number, y: number) => {
    if (x > 0 && y > 0 && x < w - 1 && y < h - 1) tiles[y * w + x] = FLOOR;
  };
  for (const r of ordered) {
    for (let y = r.y; y < r.y + r.h; y++) for (let x = r.x; x < r.x + r.w; x++) carve(x, y);
  }
  for (let i = 1; i < ordered.length; i++) {
    const a = center(ordered[i - 1]);
    const b = center(ordered[i]);
    const horizontalFirst = rng.chance(0.5);
    const corner = horizontalFirst ? { x: b.x, y: a.y } : { x: a.x, y: b.y };
    for (const [p, q] of [
      [a, corner],
      [corner, b],
    ]) {
      for (let x = Math.min(p.x, q.x); x <= Math.max(p.x, q.x); x++) carve(x, p.y);
      for (let y = Math.min(p.y, q.y); y <= Math.max(p.y, q.y); y++) carve(p.x, y);
    }
  }

  const start = center(ordered[0]);
  let exit = center(ordered[ordered.length - 1]);
  if (!arena) {
    const dist = bfs(tiles, w, h, start);
    let best = -1;
    for (const r of ordered.slice(1)) {
      const c = center(r);
      const d = dist[c.y * w + c.x];
      if (d > best) {
        best = d;
        exit = c;
      }
    }
  }
  return { w, h, tiles, rooms: ordered, start, exit };
}

/** Walking distance from `from` to every tile (-1 where unreachable). */
export function bfs(tiles: Uint8Array, w: number, h: number, from: Point): Int32Array {
  const dist = new Int32Array(w * h).fill(-1);
  const queue = [from.y * w + from.x];
  dist[queue[0]] = 0;
  for (let head = 0; head < queue.length; head++) {
    const i = queue[head];
    const x = i % w;
    const y = (i - x) / w;
    for (const [dx, dy] of [
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ]) {
      const nx = x + dx;
      const ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
      const j = ny * w + nx;
      if (tiles[j] === FLOOR && dist[j] < 0) {
        dist[j] = dist[i] + 1;
        queue.push(j);
      }
    }
  }
  return dist;
}

/** Tiles visible from `from` within `radius`, by casting rays to the edge of the circle. */
export function computeVisible(map: DungeonMap, from: Point, radius: number, out: Uint8Array): void {
  out.fill(0);
  const { w, h, tiles } = map;
  out[from.y * w + from.x] = 1;
  const steps = Math.ceil(2 * Math.PI * radius * 2);
  for (let s = 0; s < steps; s++) {
    const angle = (s / steps) * 2 * Math.PI;
    const dx = Math.cos(angle);
    const dy = Math.sin(angle);
    let x = from.x + 0.5;
    let y = from.y + 0.5;
    for (let r = 0; r < radius; r += 0.5) {
      x += dx * 0.5;
      y += dy * 0.5;
      const tx = Math.floor(x);
      const ty = Math.floor(y);
      if (tx < 0 || ty < 0 || tx >= w || ty >= h) break;
      out[ty * w + tx] = 1;
      if (tiles[ty * w + tx] === WALL) break;
    }
  }
}
