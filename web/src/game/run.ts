import { bfs, computeVisible, FLOOR, generateMap, type DungeonMap, type Point } from "./dungeon";
import { Rng, hashString } from "./rng";
import type { EnemyKind, Foe, VaultPlan } from "./world";

export type ActorKind = "hero" | EnemyKind | "boss";

export interface Actor {
  id: number;
  kind: ActorKind;
  name: string;
  file: string;
  x: number;
  y: number;
  hp: number;
  maxHp: number;
  atk: number;
  def: number;
  facing: 1 | -1;
  awake: boolean;
  summoned?: boolean;
}

export type ItemKind = "potion" | "spark" | "chest";

export interface Item {
  kind: ItemKind;
  x: number;
  y: number;
  value: number; // sparks inside, for sparks and chests
}

export interface Floor {
  index: number;
  title: string;
  map: DungeonMap;
  visible: Uint8Array;
  explored: Uint8Array;
  actors: Actor[]; // enemies only; the hero lives on the run
  items: Item[];
  stairs: Point | null;
  isBoss: boolean;
}

export interface HeroStats {
  maxHp: number;
  atk: number;
  potions: number;
}

export type RunEvent =
  | { type: "step" }
  | { type: "bump" }
  | { type: "hit"; target: Actor; damage: number }
  | { type: "hurt"; by: Actor; damage: number }
  | { type: "kill"; target: Actor }
  | { type: "pickup"; item: Item }
  | { type: "chest"; item: Item }
  | { type: "potion"; healed: number }
  | { type: "stairs" }
  | { type: "summon"; actor: Actor }
  | { type: "boss" }
  | { type: "death" }
  | { type: "victory" };

export type Action = { type: "move"; dx: number; dy: number } | { type: "wait" } | { type: "potion" };

export const SIGHT = 7;
export const POTION_HEAL = 12;
export const REGEN_EVERY = 4; // turns per HP recovered while exploring
export const STAIRS_HEAL = 1 / 3; // share of max HP recovered on reaching a new floor
export const SUMMON_EVERY = 5;

const FOE_STATS: Record<EnemyKind, { hp: number; atk: number; def: number }> = {
  mite: { hp: 3, atk: 1, def: 0 },
  looper: { hp: 6, atk: 2, def: 0 },
  knot: { hp: 10, atk: 3, def: 1 },
};

export class Run {
  readonly rng: Rng;
  readonly hero: Actor;
  floor!: Floor;
  potions: number;
  sparks = 0;
  kills = 0;
  turn = 0;
  state: "playing" | "dead" | "won" = "playing";
  log: string[] = [];
  private nextId = 1;

  constructor(
    readonly plan: VaultPlan,
    readonly seed: number,
    stats: HeroStats,
    heroName = "Tinker",
  ) {
    this.rng = new Rng(seed);
    this.potions = stats.potions;
    this.hero = {
      id: 0,
      kind: "hero",
      name: heroName,
      file: "",
      x: 0,
      y: 0,
      hp: stats.maxHp,
      maxHp: stats.maxHp,
      atk: stats.atk,
      def: 0,
      facing: 1,
      awake: true,
    };
    this.enterFloor(0);
  }

  get isLastFloor(): boolean {
    return this.floor.index === this.plan.floors.length - 1;
  }

  private say(message: string): void {
    this.log.push(message);
    if (this.log.length > 30) this.log.shift();
  }

  private makeFoe(foe: Foe, floorIndex: number, at: Point): Actor {
    const base = FOE_STATS[foe.kind];
    const bonus = Math.floor(foe.complexity / 4) + floorIndex;
    return {
      id: this.nextId++,
      kind: foe.kind,
      name: foe.name,
      file: foe.file,
      x: at.x,
      y: at.y,
      hp: base.hp + bonus,
      maxHp: base.hp + bonus,
      atk: base.atk + Math.floor(floorIndex / 2),
      def: base.def,
      facing: -1,
      awake: false,
    };
  }

  private enterFloor(index: number): void {
    const plan = this.plan.floors[index];
    const isBoss = index === this.plan.floors.length - 1;
    const map = generateMap(hashString(`${this.seed}:${index}`), isBoss);
    const size = map.w * map.h;
    const floor: Floor = {
      index,
      title: plan.title,
      map,
      visible: new Uint8Array(size),
      explored: new Uint8Array(size),
      actors: [],
      items: [],
      stairs: isBoss ? null : map.exit,
      isBoss,
    };
    this.floor = floor;
    this.hero.x = map.start.x;
    this.hero.y = map.start.y;

    // Free floor tiles away from the start, for foes and loot.
    const dist = bfs(map.tiles, map.w, map.h, map.start);
    const spots: Point[] = [];
    for (let i = 0; i < size; i++) {
      if (map.tiles[i] === FLOOR && dist[i] > 4) spots.push({ x: i % map.w, y: Math.floor(i / map.w) });
    }
    this.rng.shuffle(spots);
    const taken = new Set<number>([map.exit.y * map.w + map.exit.x]);
    const take = (): Point | null => {
      while (spots.length) {
        const p = spots.pop()!;
        const key = p.y * map.w + p.x;
        if (!taken.has(key)) {
          taken.add(key);
          return p;
        }
      }
      return null;
    };

    for (const foe of plan.foes) {
      const at = take();
      if (at) floor.actors.push(this.makeFoe(foe, index, at));
    }
    if (isBoss) {
      const c = this.plan.boss.complexity;
      floor.actors.push({
        id: this.nextId++,
        kind: "boss",
        name: this.plan.boss.name,
        file: this.plan.boss.file,
        x: map.exit.x,
        y: map.exit.y,
        hp: 20 + Math.round(c * 1.5),
        maxHp: 20 + Math.round(c * 1.5),
        atk: 4,
        def: 1,
        facing: -1,
        awake: false,
      });
    }
    const loot: [ItemKind, number][] = [
      ["chest", 1],
      ["potion", index === 0 ? 1 : 0],
      ["spark", 3 + index],
    ];
    for (const [kind, n] of loot) {
      for (let i = 0; i < n; i++) {
        const at = take();
        if (!at) break;
        const value = kind === "chest" ? this.rng.int(15, 30) : kind === "spark" ? this.rng.int(3, 8) : 0;
        floor.items.push({ kind, x: at.x, y: at.y, value });
      }
    }
    this.updateVision();
    this.say(`Floor ${index + 1}: ${plan.title}`);
  }

  private updateVision(): void {
    const f = this.floor;
    computeVisible(f.map, this.hero, SIGHT, f.visible);
    for (let i = 0; i < f.visible.length; i++) if (f.visible[i]) f.explored[i] = 1;
  }

  isVisible(x: number, y: number): boolean {
    return this.floor.visible[y * this.floor.map.w + x] === 1;
  }

  private walkable(x: number, y: number): boolean {
    const m = this.floor.map;
    return x >= 0 && y >= 0 && x < m.w && y < m.h && m.tiles[y * m.w + x] === FLOOR;
  }

  actorAt(x: number, y: number): Actor | undefined {
    return this.floor.actors.find((a) => a.x === x && a.y === y);
  }

  private damage(attacker: Actor, defender: Actor): number {
    return Math.max(1, attacker.atk - defender.def + this.rng.int(-1, 1));
  }

  /** Runs one player action and the foes' replies. Returns what happened, for sound and animation. */
  act(action: Action): RunEvent[] {
    if (this.state !== "playing") return [];
    const events: RunEvent[] = [];
    const hero = this.hero;

    if (action.type === "potion") {
      if (this.potions <= 0 || hero.hp >= hero.maxHp) {
        this.say(this.potions <= 0 ? "No tonics left." : "You are already at full health.");
        return [{ type: "bump" }];
      }
      this.potions--;
      const healed = Math.min(POTION_HEAL, hero.maxHp - hero.hp);
      hero.hp += healed;
      this.say(`You drink a tonic: +${healed} HP.`);
      events.push({ type: "potion", healed });
    } else if (action.type === "move") {
      if (action.dx) hero.facing = action.dx > 0 ? 1 : -1;
      const nx = hero.x + action.dx;
      const ny = hero.y + action.dy;
      const foe = this.actorAt(nx, ny);
      if (foe) {
        this.attack(hero, foe, events);
      } else if (this.walkable(nx, ny)) {
        hero.x = nx;
        hero.y = ny;
        events.push({ type: "step" });
        this.pickUp(events);
        if (this.floor.stairs && nx === this.floor.stairs.x && ny === this.floor.stairs.y) {
          events.push({ type: "stairs" });
          hero.hp = Math.min(hero.maxHp, hero.hp + Math.ceil(hero.maxHp * STAIRS_HEAL));
          this.enterFloor(this.floor.index + 1);
          this.turn++;
          return events;
        }
      } else {
        return [{ type: "bump" }];
      }
    }

    this.turn++;
    if (this.turn % REGEN_EVERY === 0 && hero.hp < hero.maxHp) hero.hp++;
    this.updateVision();
    if (this.state === "playing") this.foesAct(events);
    return events;
  }

  private pickUp(events: RunEvent[]): void {
    const f = this.floor;
    const i = f.items.findIndex((it) => it.x === this.hero.x && it.y === this.hero.y);
    if (i < 0) return;
    const [item] = f.items.splice(i, 1);
    if (item.kind === "potion") {
      this.potions++;
      this.say("You find a tonic.");
      events.push({ type: "pickup", item });
    } else {
      this.sparks += item.value;
      this.say(item.kind === "chest" ? `The chest holds ${item.value} sparks.` : `+${item.value} sparks.`);
      events.push({ type: item.kind === "chest" ? "chest" : "pickup", item });
    }
  }

  private attack(attacker: Actor, defender: Actor, events: RunEvent[]): void {
    const dmg = this.damage(attacker, defender);
    defender.hp -= dmg;
    if (attacker === this.hero) {
      defender.awake = true;
      events.push({ type: "hit", target: defender, damage: dmg });
      if (defender.hp <= 0) this.kill(defender, events);
    } else {
      events.push({ type: "hurt", by: attacker, damage: dmg });
      if (defender.hp <= 0) {
        defender.hp = 0;
        this.state = "dead";
        this.say(`${attacker.name} got the better of you.`);
        events.push({ type: "death" });
      }
    }
  }

  private kill(foe: Actor, events: RunEvent[]): void {
    const f = this.floor;
    f.actors = f.actors.filter((a) => a !== foe);
    this.kills++;
    events.push({ type: "kill", target: foe });
    if (foe.kind === "boss") {
      // Summoned threads unravel with their maker.
      f.actors = f.actors.filter((a) => !a.summoned);
      this.state = "won";
      this.sparks += 50;
      this.say(`${foe.name} comes undone. The vault is clear! +50 sparks.`);
      events.push({ type: "victory" });
    } else {
      this.say(`You untangle ${foe.name}.`);
      if (!foe.summoned && this.rng.chance(0.35)) {
        f.items.push({ kind: "spark", x: foe.x, y: foe.y, value: this.rng.int(2, 5) });
      }
    }
  }

  private foesAct(events: RunEvent[]): void {
    const hero = this.hero;
    const f = this.floor;
    const map = f.map;
    const toHero = bfs(map.tiles, map.w, map.h, hero);
    for (const foe of [...f.actors]) {
      if (this.state !== "playing") break;
      if (!f.actors.includes(foe)) continue;
      if (!foe.awake && this.isVisible(foe.x, foe.y)) {
        foe.awake = true;
        if (foe.kind === "boss") {
          this.say(`${foe.name}, the Tangle, stirs.`);
          events.push({ type: "boss" });
        }
      }
      if (!foe.awake) continue;
      // Knots and the boss are heavy: they only act every other turn, so you can hit and step back.
      const slow = foe.kind === "knot" || foe.kind === "boss";
      if (slow && this.turn % 2 === 1) continue;
      const adjacent = Math.abs(foe.x - hero.x) + Math.abs(foe.y - hero.y) === 1;
      if (adjacent) {
        foe.facing = hero.x >= foe.x ? 1 : -1;
        this.attack(foe, hero, events);
        continue;
      }
      if (foe.kind === "boss" && this.turn % SUMMON_EVERY === 0) {
        this.summon(foe, events);
        continue;
      }
      if (foe.kind === "mite" && this.rng.chance(0.4)) {
        const [dx, dy] = this.rng.pick([
          [1, 0],
          [-1, 0],
          [0, 1],
          [0, -1],
        ]);
        this.moveFoe(foe, foe.x + dx, foe.y + dy);
        continue;
      }
      // Step to the neighbour closest to the hero.
      let best: Point | null = null;
      let bestD = toHero[foe.y * map.w + foe.x];
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        const d = toHero[(foe.y + dy) * map.w + foe.x + dx];
        if (d >= 0 && d < bestD) {
          bestD = d;
          best = { x: foe.x + dx, y: foe.y + dy };
        }
      }
      if (best) this.moveFoe(foe, best.x, best.y);
    }
  }

  private moveFoe(foe: Actor, x: number, y: number): void {
    if (!this.walkable(x, y) || this.actorAt(x, y) || (x === this.hero.x && y === this.hero.y)) return;
    if (x !== foe.x) foe.facing = x > foe.x ? 1 : -1;
    foe.x = x;
    foe.y = y;
  }

  private summon(boss: Actor, events: RunEvent[]): void {
    if (this.floor.actors.filter((a) => a.summoned).length >= 3) return;
    for (const [dx, dy] of this.rng.shuffle([
      [1, 0],
      [-1, 0],
      [0, 1],
      [0, -1],
    ])) {
      const x = boss.x + dx;
      const y = boss.y + dy;
      if (this.walkable(x, y) && !this.actorAt(x, y) && !(x === this.hero.x && y === this.hero.y)) {
        const thread = this.makeFoe({ kind: "mite", name: "loose_thread", file: "", complexity: 1 }, 0, { x, y });
        thread.awake = true;
        thread.summoned = true;
        this.floor.actors.push(thread);
        this.say(`${boss.name} pulls a loose thread free.`);
        events.push({ type: "summon", actor: thread });
        return;
      }
    }
  }
}
