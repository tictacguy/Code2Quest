//! Procedural dungeon floors.
//!
//! Rooms are placed at random without overlapping, then joined in a chain by L-shaped
//! corridors, which guarantees that every room is reachable. The up stairs go in the first
//! room and the down stairs in the room farthest from them by walking distance. Chests go in
//! other rooms. A secret room may sit behind one cracked wall. The same seed and spec always
//! give the same floor.

use crate::content::{Content, DungeonSpec};
use crate::rng::{Rng, hash_str};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Wall,
    Floor,
}

#[derive(Clone, Debug)]
pub struct GenChest {
    pub id: String,
    pub at: (i32, i32),
    pub item: Option<String>,
    pub gold: u32,
}

#[derive(Clone, Debug)]
pub struct Floor {
    pub width: i32,
    pub height: i32,
    pub cells: Vec<Cell>,
    /// Final tile index for every cell.
    pub tiles: Vec<usize>,
    pub up: (i32, i32),
    pub down: (i32, i32),
    pub chests: Vec<GenChest>,
    /// The cracked wall that opens into the secret room, if any.
    pub secret_wall: Option<(i32, i32)>,
    pub rooms: Vec<Room>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Room {
    fn center(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
    fn overlaps(&self, o: &Room, margin: i32) -> bool {
        self.x - margin < o.x + o.w
            && o.x - margin < self.x + self.w
            && self.y - margin < o.y + o.h
            && o.y - margin < self.y + self.h
    }
}

impl Floor {
    pub fn cell(&self, x: i32, y: i32) -> Cell {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            Cell::Wall
        } else {
            self.cells[(y * self.width + x) as usize]
        }
    }
    fn set(&mut self, x: i32, y: i32, c: Cell) {
        if x > 0 && y > 0 && x < self.width - 1 && y < self.height - 1 {
            self.cells[(y * self.width + x) as usize] = c;
        }
    }

    /// Walking distances from a cell (None = unreachable).
    pub fn distances(&self, from: (i32, i32), extra_open: Option<(i32, i32)>) -> Vec<Option<u32>> {
        let mut dist = vec![None; self.cells.len()];
        let mut q = VecDeque::new();
        let idx = |x: i32, y: i32| (y * self.width + x) as usize;
        dist[idx(from.0, from.1)] = Some(0);
        q.push_back(from);
        while let Some((x, y)) = q.pop_front() {
            let d = dist[idx(x, y)].unwrap();
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                let open = self.cell(nx, ny) == Cell::Floor || Some((nx, ny)) == extra_open;
                if open && dist[idx(nx, ny)].is_none() {
                    dist[idx(nx, ny)] = Some(d + 1);
                    q.push_back((nx, ny));
                }
            }
        }
        dist
    }
}

fn carve_room(f: &mut Floor, r: &Room) {
    for y in r.y..r.y + r.h {
        for x in r.x..r.x + r.w {
            f.set(x, y, Cell::Floor);
        }
    }
}

fn carve_corridor(f: &mut Floor, a: (i32, i32), b: (i32, i32), horizontal_first: bool) {
    let (mut x, mut y) = a;
    let step = |v: i32, t: i32| if v < t { v + 1 } else { v - 1 };
    if horizontal_first {
        while x != b.0 {
            f.set(x, y, Cell::Floor);
            x = step(x, b.0);
        }
        while y != b.1 {
            f.set(x, y, Cell::Floor);
            y = step(y, b.1);
        }
    } else {
        while y != b.1 {
            f.set(x, y, Cell::Floor);
            y = step(y, b.1);
        }
        while x != b.0 {
            f.set(x, y, Cell::Floor);
            x = step(x, b.0);
        }
    }
    f.set(b.0, b.1, Cell::Floor);
}

pub fn floor_seed(game_seed: u64, map_id: &str) -> u64 {
    game_seed ^ hash_str(&format!("dungeon:{map_id}"))
}

/// Generate a floor. `content` provides tile indices and loot.
pub fn generate(spec: &DungeonSpec, map_id: &str, seed: u64, content: &Content) -> Floor {
    let mut rng = Rng::new(seed);
    let (w, h) = (spec.width.max(16), spec.height.max(12));
    // Retry with derived seeds in the unlikely case the placement is too cramped.
    for attempt in 0..20 {
        if let Some(f) = try_generate(spec, map_id, w, h, &mut rng, content) {
            return f;
        }
        rng = Rng::new(seed.wrapping_add(attempt + 1));
    }
    // A last resort that always works: one big room.
    let mut f = blank(w, h);
    let r = Room {
        x: 2,
        y: 2,
        w: w - 4,
        h: h - 4,
    };
    carve_room(&mut f, &r);
    f.rooms.push(r);
    f.up = (3, 3);
    f.down = (w - 4, h - 4);
    paint(&mut f, &mut rng, content);
    f
}

fn blank(w: i32, h: i32) -> Floor {
    Floor {
        width: w,
        height: h,
        cells: vec![Cell::Wall; (w * h) as usize],
        tiles: Vec::new(),
        up: (0, 0),
        down: (0, 0),
        chests: Vec::new(),
        secret_wall: None,
        rooms: Vec::new(),
    }
}

fn try_generate(
    spec: &DungeonSpec,
    map_id: &str,
    w: i32,
    h: i32,
    rng: &mut Rng,
    content: &Content,
) -> Option<Floor> {
    let mut f = blank(w, h);
    let wanted = rng.range(spec.rooms.0 as i32, spec.rooms.1.max(spec.rooms.0) as i32);
    let mut tries = 0;
    while (f.rooms.len() as i32) < wanted && tries < 400 {
        tries += 1;
        let rw = rng.range(4, 8);
        let rh = rng.range(3, 6);
        // Rooms start on row 2 or lower so the wall above shows its face.
        let r = Room {
            x: rng.range(2, w - rw - 2),
            y: rng.range(2, h - rh - 2),
            w: rw,
            h: rh,
        };
        if f.rooms.iter().any(|o| r.overlaps(o, 2)) {
            continue;
        }
        f.rooms.push(r);
    }
    if f.rooms.len() < 3 {
        return None;
    }
    // Sort left to right so the chain of corridors reads naturally.
    f.rooms.sort_by_key(|r| (r.center().0, r.center().1));
    let rooms = f.rooms.clone();
    for r in &rooms {
        carve_room(&mut f, r);
    }
    for pair in rooms.windows(2) {
        let hf = rng.chance(0.5);
        carve_corridor(&mut f, pair[0].center(), pair[1].center(), hf);
    }
    // A loop or two makes the floor less linear.
    if rooms.len() > 3 {
        for _ in 0..rng.range(0, 2) {
            let a = rng.below(rooms.len() as u32) as usize;
            let b = rng.below(rooms.len() as u32) as usize;
            if a != b {
                carve_corridor(
                    &mut f,
                    rooms[a].center(),
                    rooms[b].center(),
                    rng.chance(0.5),
                );
            }
        }
    }
    let first = rooms[0];
    f.up = (first.x + 1, first.y + 1);
    let dist = f.distances(f.up, None);
    let idx = |x: i32, y: i32| (y * w + x) as usize;
    // Down stairs: the cell farthest away in the room farthest away.
    let far_room = rooms
        .iter()
        .skip(1)
        .max_by_key(|r| dist[idx(r.center().0, r.center().1)].unwrap_or(0))?;
    f.down = (far_room.x + far_room.w - 2, far_room.y + far_room.h - 2);
    dist[idx(f.down.0, f.down.1)]?;

    // Chests in rooms other than the first, never on stairs or in corridors' mouths.
    let mut used = vec![f.up, f.down];
    for n in 0..spec.chests {
        let room = rooms[1 + rng.below((rooms.len() - 1) as u32) as usize];
        let at = (
            room.x + rng.range(0, room.w - 1),
            room.y + rng.range(0, room.h - 1),
        );
        if used.contains(&at) || blocks_passage(&f, at) {
            continue;
        }
        used.push(at);
        let (item, gold) = loot(spec, rng);
        f.chests.push(GenChest {
            id: format!("{map_id}:chest{n}"),
            at,
            item,
            gold,
        });
    }

    // Secret room: a small chamber reached through one cracked wall next to a room.
    if spec.secret.is_some()
        && let Some((wall, room)) = find_secret_spot(&f, rng)
    {
        carve_room(&mut f, &room);
        f.secret_wall = Some(wall);
        let at = (room.x + room.w / 2, room.y + room.h / 2);
        f.chests.push(GenChest {
            id: format!("{map_id}:secret"),
            at,
            item: spec.secret.clone(),
            gold: 0,
        });
    }
    paint(&mut f, rng, content);
    clear_passages(&mut f);
    Some(f)
}

/// Move every chest that cuts the floor: with the chests counted as walls (a chest blocks the
/// way even once opened), all the floor must stay reachable from the up stairs, through the
/// secret wall at most. A chest that cuts it goes to the nearest cell of its room that cuts
/// nothing, keeping its name and what is inside; only if no room has such a cell does it go.
/// Done last and without the dice, so the rooms, the corridors and every other chest are what
/// the same seed always gave: an old save stands where it stood, and the chests it opened
/// keep their names.
fn clear_passages(f: &mut Floor) {
    loop {
        let cut = cut_off(f, &f.chests);
        if cut == 0 || f.chests.is_empty() {
            return;
        }
        // The first chest whose going opens floor that was cut off; if only two together
        // shut the way, the last one in the rooms (never the secret room's, which sits apart)
        // and the next round looks again.
        let i = (0..f.chests.len())
            .find(|&i| {
                let mut rest = f.chests.clone();
                rest.remove(i);
                cut_off(f, &rest) < cut
            })
            .or_else(|| f.chests.iter().rposition(|c| !c.id.ends_with(":secret")))
            .unwrap_or(f.chests.len() - 1);
        let mut rest = f.chests.clone();
        let chest = rest.remove(i);
        let without = cut_off(f, &rest);
        let from = chest.at;
        let near = |r: &Room| {
            let cx = from.0.clamp(r.x, r.x + r.w - 1);
            let cy = from.1.clamp(r.y, r.y + r.h - 1);
            (cx - from.0).abs() + (cy - from.1).abs()
        };
        // Its own room first (the nearest), then the others but the first, nearest first.
        let mut rooms: Vec<Room> = f.rooms.iter().skip(1).copied().collect();
        rooms.sort_by_key(|r| near(r));
        let spot = rooms.iter().find_map(|r| {
            let mut cells: Vec<(i32, i32)> = (r.y..r.y + r.h)
                .flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y)))
                .collect();
            cells.sort_by_key(|&(x, y)| ((x - from.0).abs() + (y - from.1).abs(), y, x));
            cells.into_iter().find(|&at| {
                let free = f.cell(at.0, at.1) == Cell::Floor
                    && at != f.up
                    && at != f.down
                    && !rest.iter().any(|c| c.at == at)
                    && f.secret_wall
                        .is_none_or(|(sx, sy)| (sx - at.0).abs() + (sy - at.1).abs() > 1);
                free && {
                    let mut moved = rest.clone();
                    moved.push(GenChest {
                        at,
                        ..chest.clone()
                    });
                    cut_off(f, &moved) <= without
                }
            })
        });
        // Every round either opens floor or takes a chest away, so it ends.
        match spot {
            Some(at) => {
                f.chests[i].at = at;
                if cut_off(f, &f.chests) >= cut {
                    f.chests.remove(i);
                }
            }
            None => {
                f.chests.remove(i);
            }
        }
    }
}

/// Floor cells not reachable from the up stairs with `chests` counted as walls (the secret
/// wall open), chests' own cells left out.
fn cut_off(f: &Floor, chests: &[GenChest]) -> usize {
    let chest = |x: i32, y: i32| chests.iter().any(|c| c.at == (x, y));
    let open = |x: i32, y: i32| {
        (f.cell(x, y) == Cell::Floor && !chest(x, y)) || Some((x, y)) == f.secret_wall
    };
    let idx = |x: i32, y: i32| (y * f.width + x) as usize;
    let mut seen = vec![false; f.cells.len()];
    let mut q = VecDeque::from([f.up]);
    seen[idx(f.up.0, f.up.1)] = true;
    while let Some((x, y)) = q.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if open(nx, ny) && !seen[idx(nx, ny)] {
                seen[idx(nx, ny)] = true;
                q.push_back((nx, ny));
            }
        }
    }
    (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .filter(|&(x, y)| f.cell(x, y) == Cell::Floor && !chest(x, y) && !seen[idx(x, y)])
        .count()
}

fn blocks_passage(f: &Floor, at: (i32, i32)) -> bool {
    // A chest is fine if it has at least three open neighbours (it never seals a corridor).
    let open = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .filter(|(dx, dy)| f.cell(at.0 + dx, at.1 + dy) == Cell::Floor)
        .count();
    open < 3
}

fn loot(spec: &DungeonSpec, rng: &mut Rng) -> (Option<String>, u32) {
    if spec.loot.is_empty() || rng.chance(0.3) {
        (None, rng.range(20, 60) as u32)
    } else {
        (rng.pick(&spec.loot).cloned(), 0)
    }
}

fn find_secret_spot(f: &Floor, rng: &mut Rng) -> Option<((i32, i32), Room)> {
    let mut options = Vec::new();
    for r in &f.rooms {
        // Try the four sides: wall cell just outside the room, a 3x3 chamber beyond it.
        let candidates = [
            (
                (r.x + r.w / 2, r.y - 1),
                Room {
                    x: r.x + r.w / 2 - 1,
                    y: r.y - 4,
                    w: 3,
                    h: 3,
                },
            ),
            (
                (r.x + r.w / 2, r.y + r.h),
                Room {
                    x: r.x + r.w / 2 - 1,
                    y: r.y + r.h + 1,
                    w: 3,
                    h: 3,
                },
            ),
            (
                (r.x - 1, r.y + r.h / 2),
                Room {
                    x: r.x - 4,
                    y: r.y + r.h / 2 - 1,
                    w: 3,
                    h: 3,
                },
            ),
            (
                (r.x + r.w, r.y + r.h / 2),
                Room {
                    x: r.x + r.w + 1,
                    y: r.y + r.h / 2 - 1,
                    w: 3,
                    h: 3,
                },
            ),
        ];
        for (wall, room) in candidates {
            if room.x < 1
                || room.y < 1
                || room.x + room.w >= f.width - 1
                || room.y + room.h >= f.height - 1
            {
                continue;
            }
            let clear = (room.y - 1..room.y + room.h + 1)
                .all(|y| (room.x - 1..room.x + room.w + 1).all(|x| f.cell(x, y) == Cell::Wall));
            let inside = (
                2 * wall.0 - (room.x + room.w / 2),
                2 * wall.1 - (room.y + room.h / 2),
            );
            let entry_free = !f
                .chests
                .iter()
                .any(|c| c.at == inside || (c.at.0 - wall.0).abs() + (c.at.1 - wall.1).abs() <= 1);
            if clear && entry_free && f.cell(wall.0, wall.1) == Cell::Wall {
                options.push((wall, room));
            }
        }
    }
    rng.pick(&options).copied()
}

/// Choose tiles: wall tops, wall faces (a wall above floor), torches, pillars, floor variety.
fn paint(f: &mut Floor, rng: &mut Rng, content: &Content) {
    let t = |name: &str| content.tile_index.get(name).copied().unwrap_or(0);
    let (
        dfloor,
        moss,
        cracked,
        dwall,
        face,
        torch,
        pillar,
        rune_pillar,
        up,
        down,
        rubble,
        bones,
        secret,
    ) = (
        t("dfloor"),
        t("dfloor_moss"),
        t("dfloor_cracked"),
        t("dwall"),
        t("dwall_face"),
        t("torch"),
        t("pillar"),
        t("rune_pillar"),
        t("stairs_up"),
        t("stairs_down"),
        t("rubble"),
        t("bones"),
        t("dwall_cracked"),
    );
    let mut tiles = vec![dwall; f.cells.len()];
    for y in 0..f.height {
        for x in 0..f.width {
            let i = (y * f.width + x) as usize;
            tiles[i] = match f.cells[i] {
                Cell::Floor => {
                    let roll = rng.unit();
                    if roll < 0.08 {
                        moss
                    } else if roll < 0.13 {
                        cracked
                    } else {
                        dfloor
                    }
                }
                Cell::Wall => {
                    if f.cell(x, y + 1) == Cell::Floor {
                        if rng.chance(0.12) { torch } else { face }
                    } else {
                        dwall
                    }
                }
            };
        }
    }
    // Decorations in larger rooms, never next to doors, stairs or the secret wall.
    let near_secret = |x: i32, y: i32| {
        f.secret_wall
            .is_some_and(|(sx, sy)| (sx - x).abs() + (sy - y).abs() <= 1)
    };
    for r in f.rooms.clone() {
        if r.w >= 6 && r.h >= 5 && rng.chance(0.6) {
            let deco = if rng.chance(0.4) { rune_pillar } else { pillar };
            for (x, y) in [
                (r.x + 1, r.y + 1),
                (r.x + r.w - 2, r.y + 1),
                (r.x + 1, r.y + r.h - 2),
                (r.x + r.w - 2, r.y + r.h - 2),
            ] {
                if (x, y) != f.up
                    && (x, y) != f.down
                    && !near_secret(x, y)
                    && !f.chests.iter().any(|c| c.at == (x, y))
                    && !touches_corridor(f, x, y)
                {
                    tiles[(y * f.width + x) as usize] = deco;
                    f.cells[(y * f.width + x) as usize] = Cell::Wall;
                }
            }
        } else if rng.chance(0.5) {
            let (x, y) = (r.x + rng.range(0, r.w - 1), r.y + rng.range(0, r.h - 1));
            if (x, y) != f.up
                && (x, y) != f.down
                && !near_secret(x, y)
                && !f.chests.iter().any(|c| c.at == (x, y))
                && !touches_corridor(f, x, y)
            {
                tiles[(y * f.width + x) as usize] = if rng.chance(0.5) { rubble } else { bones };
                f.cells[(y * f.width + x) as usize] = Cell::Wall;
            }
        }
    }
    tiles[(f.up.1 * f.width + f.up.0) as usize] = up;
    tiles[(f.down.1 * f.width + f.down.0) as usize] = down;
    if let Some((x, y)) = f.secret_wall {
        tiles[(y * f.width + x) as usize] = secret;
    }
    f.tiles = tiles;
}

/// True if blocking this cell could cut a path (it borders a corridor or a room edge opening).
fn touches_corridor(f: &Floor, x: i32, y: i32) -> bool {
    let open = |dx: i32, dy: i32| f.cell(x + dx, y + dy) == Cell::Floor;
    // Inside a room a cell has floor on at least 3 sides and floor diagonally; anything less
    // is next to a corridor mouth or a wall gap.
    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .filter(|(a, b)| open(*a, *b))
        .count();
    let diag = [(1, 1), (-1, 1), (1, -1), (-1, -1)]
        .iter()
        .filter(|(a, b)| open(*a, *b))
        .count();
    sides < 4 && (sides < 3 || diag < 2) || {
        // Never block a cell whose removal splits its neighbours.
        let around = [
            (0, -1),
            (1, -1),
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
        ];
        let mut transitions = 0;
        for i in 0..8 {
            let a = open(around[i].0, around[i].1);
            let b = open(around[(i + 1) % 8].0, around[(i + 1) % 8].1);
            if a != b {
                transitions += 1;
            }
        }
        transitions > 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> DungeonSpec {
        toml::from_str(
            r#"
width = 40
height = 26
rooms = [5, 8]
theme = "archive"
down = { at = [0, 0], to = "b", pos = [1, 1] }
up = { at = [0, 0], to = "a", pos = [1, 1] }
chests = 3
loot = []
secret = "x"
lore = "test"
"#,
        )
        .unwrap()
    }

    #[test]
    fn floors_are_connected_and_reproducible() {
        let content = Content::default();
        let s = spec();
        for seed in 0..200u64 {
            let f = generate(&s, "t", seed, &content);
            let dist = f.distances(f.up, f.secret_wall);
            let reach = |p: (i32, i32)| dist[(p.1 * f.width + p.0) as usize].is_some();
            assert!(reach(f.down), "seed {seed}: down stairs unreachable");
            for c in &f.chests {
                assert!(reach(c.at), "seed {seed}: chest {} unreachable", c.id);
            }
            // Every floor cell is reachable (through the secret wall at most).
            for y in 0..f.height {
                for x in 0..f.width {
                    if f.cell(x, y) == Cell::Floor {
                        assert!(reach((x, y)), "seed {seed}: island at {x},{y}");
                    }
                }
            }
            assert_ne!(f.up, f.down);
            let again = generate(&s, "t", seed, &content);
            assert_eq!(f.cells, again.cells);
            assert_eq!(f.down, again.down);
        }
    }

    #[test]
    fn different_seeds_differ() {
        let content = Content::default();
        let a = generate(&spec(), "t", 1, &content);
        let b = generate(&spec(), "t", 2, &content);
        assert_ne!(a.cells, b.cells);
    }
}
