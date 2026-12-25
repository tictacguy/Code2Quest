//! The map the party is standing on: effective tiles (with patches and generated floors),
//! NPCs, chests, walking rules, warps and random encounters. No drawing here.

use crate::content::{Content, EncounterTable, Gait, Layer, Lever, MapKind, Secret, Warp, Zone};
use crate::dungeon::{self, Floor};
use crate::game::{Dir, GameState};
use crate::rng::Rng;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

/// The size of a cell in pixels: the grid maps are drawn on, and where trees stand on it.
pub const TILE: i32 = 16;

/// What a tree on a wood cell would hide: the wood's low bushes, and where each thing stands
/// from the cell, columns across and rows up.
type Hides<'c> = (&'c crate::content::Low, Vec<(i32, i32)>);

mod tents;
pub use tents::{SIGHT, Tent};

/// The most low bushes a wood lines up side by side before a tree breaks the row, where a
/// tree can stand without hiding anything.
pub const LONGEST_BUSH_ROW: usize = 6;

/// Warp target meaning "the up stairs of that generated floor".
pub const AT_UP_STAIRS: (i32, i32) = (-1, -1);
/// Warp target meaning "the down stairs of that generated floor".
pub const AT_DOWN_STAIRS: (i32, i32) = (-2, -2);

#[derive(Clone, Debug)]
pub struct NpcInst {
    pub npc: String,
    pub x: i32,
    pub y: i32,
    pub home: (i32, i32),
    pub wander: i32,
    pub facing: Dir,
    /// Frames before they next do something: a step, a look around, the end of a rest.
    pub cooldown: u32,
    /// Frames left of the step they are taking, out of [`NPC_STEP_FRAMES`].
    pub step_anim: u32,
    /// Where the walk they are on ends, a few tiles from home.
    pub goal: Option<(i32, i32)>,
    /// Which way they face at their work, to turn back to after a look around.
    pub rest: Dir,
    /// Asleep at their spot (a schedule slot with `pose = "sleep"`).
    pub asleep: bool,
    /// Lying on the ground where they are placed (`pose = "fallen"`): still, and drawn in
    /// their `fallen` frame.
    pub fallen: bool,
    /// The tiles still to walk, the next first, on the way to a new spot or out of a door
    /// when the time of day changed. Empty the rest of the time.
    pub route: Vec<(i32, i32)>,
    /// On the way out: they go through the door at the end of their route.
    pub leaving: bool,
    /// They lie down when they get to the end of their route.
    pub bed: bool,
    /// Frames they have waited for someone in their way, to find another way after a while.
    pub stuck: u32,
    /// Behind the door they are coming in by, until someone else steps off the doorstep:
    /// not seen and in nobody's way.
    pub behind: bool,
}

/// An animal walking about near the cell it was drawn on (a tile with `moves`). Where it is
/// is not saved: entering the map, every animal starts from its cell.
#[derive(Clone, Debug)]
pub struct Animal {
    /// The tile it was drawn as on the map.
    pub tile: usize,
    /// Its cell on the map, the middle of its range.
    pub start: (i32, i32),
    pub x: i32,
    pub y: i32,
    pub facing: Dir,
    /// Frames left of the step it is taking, out of `step_frames`.
    pub step_anim: u32,
    pub step_frames: u32,
    /// Frames before it next does something.
    pub cooldown: u32,
    /// Frames left of turning to the party when spoken to.
    pub react: u32,
    /// In the air, on its way to its cell.
    pub flight: Option<Flight>,
}

/// A bird's flight from one cell to the one it now stands on: it climbs, flies on beating
/// its wings, and comes down. Its shadow stays on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// The cell it took off from.
    pub from: (i32, i32),
    /// Frames left, out of `frames`.
    pub left: u32,
    pub frames: u32,
}

/// Frames the shortest flight takes: a second and a half.
pub const FLIGHT_MIN_FRAMES: u32 = 45;
/// How high a bird flies once it has climbed, in pixels.
pub const FLIGHT_HEIGHT: f32 = 16.0;

impl Flight {
    /// Longer the farther it goes, and never under [`FLIGHT_MIN_FRAMES`].
    pub fn new(from: (i32, i32), to: (i32, i32)) -> Flight {
        let tiles = ((to.0 - from.0).abs() + (to.1 - from.1).abs()) as u32;
        let frames = (30 + 6 * tiles).max(FLIGHT_MIN_FRAMES);
        Flight {
            from,
            left: frames,
            frames,
        }
    }

    /// Where it is drawn, as pixels from its landing cell, and how high it is: the climb
    /// and the way down take a third of the flight each end, eased, and it goes across
    /// slowly at the start and the end.
    pub fn offset(&self, to: (i32, i32)) -> (i32, i32, i32) {
        let t = 1.0 - self.left as f32 / self.frames.max(1) as f32;
        let ease = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let back = 1.0 - ease(t);
        let dx = (self.from.0 - to.0) as f32 * TILE as f32 * back;
        let dy = (self.from.1 - to.1) as f32 * TILE as f32 * back;
        let lift = FLIGHT_HEIGHT * ease(t * 3.0).min(ease((1.0 - t) * 3.0));
        (dx.round() as i32, dy.round() as i32, lift.round() as i32)
    }
}

/// Frames an animal turns to the party when spoken to: half a second.
pub const REACT_FRAMES: u32 = 15;

/// How an animal goes: frames a step takes, and the pause after it, from and up to.
fn pace(gait: Gait) -> (u32, u32, u32) {
    match gait {
        Gait::Peck => (10, 30, 90),
        Gait::Prowl => (16, 90, 240),
        Gait::Trot => (8, 20, 60),
        Gait::Graze => (16, 120, 300),
        Gait::Stroll => (12, 40, 120),
        Gait::Scuttle => (8, 20, 80),
        Gait::Hop => (6, 30, 90),
    }
}

#[derive(Clone, Debug)]
pub struct FieldChest {
    pub id: String,
    pub at: (i32, i32),
    pub item: Option<String>,
    pub gold: u32,
    pub hidden: bool,
    /// Tiles drawn in place of the chest, closed and opened (see `content::Chest`).
    pub look: Option<String>,
    pub look_open: Option<String>,
    /// A crate or barrel that breaks (see `content::Chest`), and its scene.
    pub breaks: Option<crate::content::Breaks>,
    pub scene: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub map_id: String,
    pub name: String,
    pub region: String,
    pub kind: MapKind,
    pub width: i32,
    pub height: i32,
    /// Written only by `refresh` (and `enter`, through it): anything that changes a tile
    /// goes there, so `generation` follows every change.
    pub tiles: Vec<usize>,
    /// Changes whenever `tiles` does, and differs from every other field's: what has been
    /// worked out from the tiles (`mapdraw::GroundCache`) holds while it stays the same.
    /// A clone keeps it: whoever changes `tiles` by hand, outside `refresh`, must give the
    /// field a new generation before it is drawn with a cache.
    pub generation: u64,
    pub npcs: Vec<NpcInst>,
    pub animals: Vec<Animal>,
    pub chests: Vec<FieldChest>,
    pub floor: Option<Floor>,
    pub encounters: Option<String>,
    pub dark: bool,
    /// Drawn smaller, more of it in view (see `MapFile::wide`).
    pub wide: bool,
    /// Trees sway and lose leaves (see `MapFile::wind`).
    pub wind: bool,
    /// The cells of woods that grow low bushes instead of a tree (`Forest::low`): the bush in
    /// front and the one behind, as places in `low`.
    pub bushes: BTreeMap<(i32, i32), (usize, Option<usize>)>,
    /// The map's biome, for its scenery here and the battles fought on it.
    pub biome: Option<String>,
    /// The people a scene brought on or sent walking (`appear:`, `walk:`), until it ends:
    /// they stay where the scene put them, whatever their placement says.
    pub staged: Vec<String>,
    /// The patch sets laid over the map at the last refresh, by id (see `refresh`).
    pub sets_on: Vec<String>,
    /// The travelling merchants' tents on the map they roam, one per merchant (None: not
    /// in view yet). Empty on any other map, and until the first refresh.
    pub tents: Vec<Option<Tent>>,
    /// The last half day whose tents were worked out, and their spots.
    tents_known: Cell<Option<(u64, (usize, usize))>>,
}

/// A map next door, for people coming and going when the time of day changes.
struct NextDoor {
    /// The door to it on this map.
    door: (i32, i32),
    /// Who stood on it a moment ago, and who stands on it now.
    then: Field,
    now: Field,
}

pub enum Step {
    Blocked,
    Moved,
    Warp(String, i32, i32),
    Exit(String, i32, i32),
    WarpRefused(Refusal),
}

/// Why a warp stays shut: the words shown, and who says them, if anyone.
pub struct Refusal {
    pub speaker: Option<String>,
    pub text: String,
}

impl Field {
    pub fn enter(map_id: &str, g: &GameState, content: &Content) -> Field {
        let m = content.map(map_id);
        let (width, height, tiles, floor) = match &m.def.generator {
            Some(spec) => {
                let f =
                    dungeon::generate(spec, map_id, dungeon::floor_seed(g.seed, map_id), content);
                (f.width, f.height, f.tiles.clone(), Some(f))
            }
            None => (m.width, m.height, m.tiles.clone(), None),
        };
        let mut field = Field {
            map_id: map_id.to_string(),
            name: m.def.name.clone(),
            region: m.def.region.clone(),
            kind: m.def.kind,
            width,
            height,
            tiles,
            generation: 0,
            npcs: Vec::new(),
            animals: Vec::new(),
            chests: Vec::new(),
            floor,
            encounters: m.def.encounters.clone(),
            dark: m.def.dark,
            wide: m.def.wide,
            wind: false,
            bushes: BTreeMap::new(),
            biome: m.def.biome.clone(),
            staged: Vec::new(),
            sets_on: Vec::new(),
            tents: Vec::new(),
            tents_known: Cell::new(None),
        };
        field.wind = m.def.wind.unwrap_or(field.open_sky());
        field.refresh(g, content);
        field
    }

    /// Which wood cells grow low bushes, and which ones (see `Low`). One pass in reading
    /// order: each takes the bush its place picks, or the next one along if that is the bush
    /// of the cell on its left or the one above, so no two neighbours match.
    fn grow_bushes(&self, content: &Content) -> BTreeMap<(i32, i32), (usize, Option<usize>)> {
        let mut out = BTreeMap::new();
        if !content
            .tiles
            .iter()
            .any(|t| t.forest.as_ref().is_some_and(|f| f.low.is_some()))
        {
            return out;
        }
        let d = &content.map(&self.map_id).def;
        let day = content
            .npcs
            .values()
            .filter(|n| !n.parked)
            .flat_map(|n| &n.schedule)
            .filter(|s| s.map == self.map_id && s.time == "day")
            .map(|s| s.at);
        let seen: BTreeSet<(i32, i32)> = d
            .npcs
            .iter()
            .map(|p| p.at)
            .chain(day)
            .chain(d.signs.iter().map(|s| s.at))
            .chain(d.chests.iter().map(|c| c.at))
            .collect();
        // Whether a tree must not hide this cell: something to see on it, a way, or an object
        // in the way that is not one a tree may hide.
        let keep = |low: &crate::content::Low, x: i32, y: i32| {
            if seen.contains(&(x, y)) {
                return true;
            }
            let Some(t) = self.tile(x, y).map(|t| content.tile(t)) else {
                return false;
            };
            t.glow.is_some()
                || low.ways.contains(&t.id)
                || (t.layer == Layer::Object && !t.walk && !low.hide.contains(&t.id))
        };
        // The wood cells a tree there would hide something from, with where that something is.
        let mut cells: BTreeMap<(i32, i32), Hides> = BTreeMap::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let Some(low) = self
                    .tile(x, y)
                    .and_then(|t| content.tile(t).forest.as_ref())
                    .and_then(|f| f.low.as_ref())
                    .filter(|l| !l.bushes.is_empty())
                else {
                    continue;
                };
                let (across, up) = low.reach;
                let near: Vec<(i32, i32)> = (0..=up)
                    .flat_map(|dy| (-across..=across).map(move |dx| (dx, dy)))
                    .filter(|&(dx, dy)| (dx, dy) != (0, 0) && keep(low, x + dx, y - dy))
                    .collect();
                if !near.is_empty() {
                    cells.insert((x, y), (low, near));
                }
            }
        }
        // A row of more than `LONGEST_BUSH_ROW` bushes is broken by a tree near its middle, on a
        // cell where the tree hides nothing but ways (a party on them shows through the crown)
        // and things a column aside and a row or more up, behind the crown's edge. A column
        // aside counts from where the crown stands: on the rows the wood shifts right, a tree
        // stands between its cell and the next, so the next cell is under the crown.
        let rows: Vec<Vec<(i32, i32)>> = {
            let mut rows: Vec<Vec<(i32, i32)>> = Vec::new();
            let mut along: Vec<(i32, i32)> = cells.keys().copied().collect();
            along.sort_by_key(|&(x, y)| (y, x));
            for (x, y) in along {
                match rows.last_mut() {
                    Some(r) if r.last() == Some(&(x - 1, y)) => r.push((x, y)),
                    _ => rows.push(vec![(x, y)]),
                }
            }
            rows
        };
        let mut todo = rows;
        while let Some(row) = todo.pop() {
            if row.len() <= LONGEST_BUSH_ROW {
                continue;
            }
            let mid = row.len() / 2;
            let mut order: Vec<usize> = (1..row.len() - 1).collect();
            order.sort_by_key(|&i| i.abs_diff(mid));
            let safe = order.into_iter().find(|&i| {
                let ((x, y), (low, near)) = (row[i], &cells[&row[i]]);
                let shift = self
                    .tile(x, y)
                    .and_then(|t| content.tile(t).forest.as_ref())
                    .filter(|_| y.rem_euclid(2) == 1)
                    .map_or(0, |f| f.shift);
                near.iter().all(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y - dy);
                    let way = self
                        .tile(nx, ny)
                        .is_some_and(|t| low.ways.contains(&content.tile(t).id));
                    let aside = (dx * TILE - shift).abs() >= TILE;
                    dy > 0 && (aside || (way && !seen.contains(&(nx, ny))))
                })
            });
            if let Some(i) = safe {
                cells.remove(&row[i]);
                todo.push(row[..i].to_vec());
                todo.push(row[i + 1..].to_vec());
            }
        }
        for (&(x, y), &(low, _)) in &cells {
            let n = low.bushes.len();
            let taken = [(x - 1, y), (x, y - 1)].map(|c| out.get(&c).map(|b: &(usize, _)| b.0));
            let place = crate::rng::hash_str(&format!("{}:{x}:{y}", self.map_id));
            let mut front = (place % n as u64) as usize;
            for _ in 0..n {
                if !taken.contains(&Some(front)) {
                    break;
                }
                front = (front + 1) % n;
            }
            let back = low.behind.as_ref().and_then(|b| {
                (1..n)
                    .map(|k| (front + k) % n)
                    .find(|&i| !b.skip.contains(&low.bushes[i]))
            });
            out.insert((x, y), (front, back));
        }
        out
    }

    /// Take the map's name and region again, after the language changed.
    pub fn retitle(&mut self, content: &Content) {
        let m = content.map(&self.map_id);
        self.name = m.def.name.clone();
        self.region = m.def.region.clone();
    }

    /// Re-apply flag-dependent parts: patches, NPC presence, chests. Keeps NPC positions of
    /// those who stay.
    pub fn refresh(&mut self, g: &GameState, content: &Content) {
        let m = content.map(&self.map_id);
        let was = std::mem::take(&mut self.tiles);
        if let Some(f) = &self.floor {
            self.tiles = f.tiles.clone();
            if let Some((x, y)) = f.secret_wall
                && g.flags.contains(&secret_flag(&self.map_id))
            {
                self.tiles[(y * self.width + x) as usize] = content.tile_index["dfloor_cracked"];
            }
        } else {
            self.tiles = m.tiles.clone();
        }
        let inside =
            |at: (i32, i32)| at.0 >= 0 && at.1 >= 0 && at.0 < self.width && at.1 < self.height;
        let mut set = |at: (i32, i32), tile: &str| {
            if inside(at) {
                self.tiles[(at.1 * self.width + at.0) as usize] =
                    content.lay(&m.def, at, content.tile_index[tile]);
            }
        };
        for p in &m.def.patches {
            if g.check_all(&p.when, content) {
                set(p.at, &p.tile);
            }
        }
        // Patch sets, after the single patches. One whose condition no longer holds stays
        // while the party stands on a cell of it: the ground does not go from under them (the
        // stones of a ford at the end of dusk). The next step off it takes it away.
        let hero = (g.map == self.map_id).then_some((g.x, g.y));
        let mut on = Vec::new();
        for (ps, cells) in m.def.patch_sets.iter().zip(&m.sets) {
            let held = self.sets_on.contains(&ps.id)
                && hero.is_some_and(|h| cells.iter().any(|(at, _)| *at == h));
            if held || g.check_all(&ps.when, content) {
                for &(at, tile) in cells {
                    set(at, &content.tile(tile).id);
                }
                on.push(ps.id.clone());
            }
        }
        self.sets_on = on;
        if self.floor.is_none() {
            for sc in &m.def.secrets {
                if g.flags.contains(&found_flag(&self.map_id, &sc.id)) {
                    set(sc.at, &sc.tile);
                }
            }
            for l in &m.def.levers {
                set(l.at, l.tile(g.flags.contains(&l.flag)));
            }
            self.loose_animals(content);
            self.pitch_tents(g, content);
        }
        let mut npcs = Vec::new();
        let phase = g.time.phase().label();
        // Where a scheduled NPC is right now: (map, spot), or None if they have no plan for
        // this time of day (then their placement holds). A parked NPC's schedule counts for
        // nothing.
        let scheduled = |id: &str| {
            content.npcs.get(id).filter(|d| !d.parked).and_then(|d| {
                d.schedule
                    .iter()
                    .find(|s| s.time == phase)
                    .map(|s| (s.map.as_str(), s.at))
            })
        };
        // Story spots: a placement with a condition that holds puts that NPC there, on every
        // map and whatever their schedule says. The first one in map order wins.
        let mut story: std::collections::BTreeMap<&str, &crate::content::Placement> =
            std::collections::BTreeMap::new();
        for (map_id, md) in &content.maps {
            for p in md.def.npcs.iter().filter(|p| !p.when.is_empty()) {
                if !g.check_all(&p.when, content) {
                    continue;
                }
                match story.get(p.npc.as_str()) {
                    None => {
                        story.insert(&p.npc, p);
                    }
                    Some(first) if !std::ptr::eq(*first, p) => tracing::warn!(
                        "{} has two story spots at once; {map_id} {:?} is ignored",
                        p.npc,
                        p.at
                    ),
                    Some(_) => {}
                }
            }
        }
        let mut placements: Vec<crate::content::Placement> =
            self.keeper(g, content).into_iter().collect();
        let staged = |id: &str| self.staged.iter().any(|s| s == id);
        for p in &m.def.npcs {
            if staged(&p.npc) {
                continue;
            }
            if let Some(spot) = story.get(p.npc.as_str()) {
                if std::ptr::eq(*spot, p) {
                    placements.push(p.clone());
                }
                continue;
            }
            match scheduled(&p.npc) {
                Some((map, _)) if map != self.map_id => {}
                Some((_, at)) => placements.push(crate::content::Placement {
                    at,
                    wander: p.wander.min(1),
                    ..p.clone()
                }),
                None => placements.push(p.clone()),
            }
        }
        for d in content.npcs.values() {
            if let Some((map, at)) = scheduled(&d.id)
                && map == self.map_id
                && !story.contains_key(d.id.as_str())
                && !staged(&d.id)
                && !placements.iter().any(|p| p.npc == d.id)
            {
                placements.push(crate::content::Placement {
                    npc: d.id.clone(),
                    at,
                    when: Vec::new(),
                    wander: 1,
                    facing: None,
                    pose: Default::default(),
                });
            }
        }
        for p in &placements {
            // A parked NPC appears nowhere, whatever places them.
            if !g.check_all(&p.when, content) || content.npcs[&p.npc].parked {
                continue;
            }
            // Companions already in the party don't stand around in town.
            if content.npcs[&p.npc]
                .companion
                .as_ref()
                .is_some_and(|c| g.member(c).is_some())
            {
                continue;
            }
            // Keep where they wandered to, unless their schedule moved them.
            let kept = self
                .npcs
                .iter()
                .find(|n| n.npc == p.npc && n.home == p.at)
                .cloned();
            let fallen = p.pose == crate::content::Pose::Fallen;
            let mut n = kept.unwrap_or(NpcInst {
                npc: p.npc.clone(),
                x: p.at.0,
                y: p.at.1,
                home: p.at,
                wander: if fallen { 0 } else { p.wander },
                facing: placed_facing(p),
                cooldown: 20,
                step_anim: 0,
                goal: None,
                rest: placed_facing(p),
                asleep: false,
                fallen,
                route: Vec::new(),
                leaving: false,
                bed: false,
                stuck: 0,
                behind: false,
            });
            // On the ground they stay where they lie, whatever they were doing before.
            n.fallen = fallen;
            if fallen {
                (n.x, n.y, n.wander, n.step_anim) = (p.at.0, p.at.1, 0, 0);
            }
            npcs.push(n);
        }
        // Whoever a scene has on stage stays as they are.
        npcs.extend(self.npcs.iter().filter(|n| staged(&n.npc)).cloned());
        // Whoever is on the way out of a door keeps going.
        let leaving: Vec<NpcInst> = self
            .npcs
            .iter()
            .filter(|n| n.leaving && !npcs.iter().any(|o: &NpcInst| o.npc == n.npc))
            .cloned()
            .collect();
        npcs.extend(leaving);
        // Whoever this time of day has in bed at their spot lies still there, once they get
        // there.
        for n in npcs
            .iter_mut()
            .filter(|n| n.route.is_empty() && !self.staged.contains(&n.npc))
        {
            n.asleep = !story.contains_key(n.npc.as_str())
                && content.npcs.get(&n.npc).is_some_and(|d| {
                    !d.parked
                        && d.schedule.iter().any(|s| {
                            s.time == phase
                                && s.pose == crate::content::Pose::Sleep
                                && s.map == self.map_id
                                && s.at == n.home
                        })
                });
            if n.asleep {
                (n.x, n.y) = n.home;
                n.wander = 0;
                n.step_anim = 0;
            }
        }
        self.npcs = npcs;
        let mut chests: Vec<FieldChest> = m
            .def
            .chests
            .iter()
            // A crate or barrel once broken is gone, and a chest whose conditions fail is
            // not there.
            .filter(|c| c.breaks.is_none() || !g.chests.contains(&c.id))
            .filter(|c| g.check_all(&c.when, content))
            .map(|c| FieldChest {
                id: c.id.clone(),
                at: c.at,
                item: c.item.clone(),
                gold: c.gold,
                hidden: c.hidden,
                look: c
                    .look
                    .clone()
                    .or_else(|| c.breaks.map(|b| b.tile().to_string())),
                look_open: c.look_open.clone(),
                breaks: c.breaks,
                scene: c.scene.clone(),
            })
            .collect();
        if let Some(f) = &self.floor {
            chests.extend(f.chests.iter().map(|c| FieldChest {
                id: c.id.clone(),
                at: c.at,
                item: c.item.clone(),
                gold: c.gold,
                hidden: false,
                look: None,
                look_open: None,
                breaks: None,
                scene: None,
            }));
        }
        self.chests = chests;
        self.bushes = self.grow_bushes(content);
        // A new number for new tiles, and for the first ones of a field.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        if self.generation == 0 || self.tiles != was {
            self.generation = NEXT.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Every animal drawn on the map walks off its cell, which shows the ground under it.
    /// Those already about keep where they are.
    fn loose_animals(&mut self, content: &Content) {
        let mut found = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let t = self.tiles[(y * self.width + x) as usize];
                if content.tile(t).moves.is_some() {
                    found.push((t, (x, y), self.ground_under(content, x, y)));
                }
            }
        }
        let old = std::mem::take(&mut self.animals);
        for (tile, start, ground) in found {
            if let Some(g) = ground {
                self.tiles[(start.1 * self.width + start.0) as usize] = g;
            }
            let a = old
                .iter()
                .find(|a| a.start == start && a.tile == tile)
                .cloned();
            self.animals.push(a.unwrap_or(Animal {
                tile,
                start,
                x: start.0,
                y: start.1,
                facing: Dir::Down,
                step_anim: 0,
                step_frames: 1,
                cooldown: 30 + ((start.0 * 7 + start.1 * 13) as u32 % 60),
                react: 0,
                flight: None,
            }));
        }
    }

    /// The ground under a cell: its own tile if it is ground, else the object's `ground`,
    /// else the ground around it, ring by ring (the nearest ring that has any). Off the map,
    /// the nearest edge. Only a map with no ground at all leaves it `None`.
    ///
    /// Around an object the neighbours vote: a ground tile for itself, an object for the
    /// `ground` it declares. A wood votes apart. An object ringed mostly by wood stands in it
    /// and takes the wood's ground; otherwise the most votes among the other grounds win,
    /// except that water, if the ground tiles around are mostly water, beats what the
    /// neighbouring objects declare (a cliff's foot in the sea stands in the sea). With no
    /// other ground near, the wood's again.
    ///
    /// A wood's own cell shows its ground between the trees only at its edge, and there it
    /// is the ground around the wood, as for an object.
    pub fn ground_under(&self, content: &Content, x: i32, y: i32) -> Option<usize> {
        let (cx, cy) = (x.clamp(0, self.width - 1), y.clamp(0, self.height - 1));
        let idx = self.tile(cx, cy)?;
        let d = content.tile(idx);
        let wood = |x: i32, y: i32| {
            self.tile(x, y)
                .is_none_or(|n| content.tile(n).forest.is_some())
        };
        let edge = d.forest.is_some()
            && (self.bushes.contains_key(&(cx, cy))
                || !(wood(cx - 1, cy) && wood(cx + 1, cy) && wood(cx, cy - 1) && wood(cx, cy + 1)));
        if d.layer == Layer::Ground && !edge {
            return Some(idx);
        }
        if let Some(id) = &d.ground {
            return content.tile_index.get(id).copied();
        }
        let mut woods = None;
        for r in 1..=self.width.max(self.height) {
            let (mut tiles, mut said, mut trees) =
                (Votes::default(), Votes::default(), Votes::default());
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let Some(n) = self.tile(cx + dx, cy + dy) else {
                        continue;
                    };
                    let t = content.tile(n);
                    let ground = match (&t.ground, t.layer) {
                        (_, Layer::Ground) => Some(n),
                        (Some(id), _) => content.tile_index.get(id).copied(),
                        _ => None,
                    };
                    let Some(g) = ground.filter(|&g| content.tile(g).layer == Layer::Ground) else {
                        continue;
                    };
                    if content.tile(g).forest.is_some() {
                        trees.add(g, 1);
                    } else if t.layer == Layer::Ground {
                        tiles.add(g, 1);
                    } else {
                        said.add(g, 1);
                    }
                }
            }
            if r == 1 && d.layer != Layer::Ground && trees.total() > tiles.total() + said.total() {
                return trees.best(content);
            }
            woods = woods.or(trees.best(content));
            let water = tiles.best(content).filter(|&w| content.tile(w).water);
            if water.is_some() {
                return water;
            }
            for (n, k) in said.0 {
                tiles.add(n, k);
            }
            if let Some(best) = tiles.best(content) {
                return Some(best);
            }
            // Three rings and no other ground: low bushes deep in a wood keep the wood's own,
            // an object takes the wood around it. Past that, deep in a mountain range, the
            // nearest ground of any kind.
            if r >= 3 {
                if d.layer == Layer::Ground {
                    return Some(idx);
                }
                if woods.is_some() {
                    return woods;
                }
            }
        }
        None
    }

    pub fn animal_at(&self, x: i32, y: i32) -> Option<usize> {
        self.animals.iter().position(|a| (a.x, a.y) == (x, y))
    }

    /// A cell the animal `i` may go to: in its range, on ground it walks (and keeps to), with
    /// no one and nothing there and no door.
    fn good_for(&self, i: usize, to: (i32, i32), player: &[(i32, i32)], content: &Content) -> bool {
        let a = &self.animals[i];
        let Some(m) = content.tile(a.tile).moves.as_ref() else {
            return false;
        };
        let Some(t) = self.tile(to.0, to.1) else {
            return false;
        };
        let d = content.tile(t);
        (to.0 - a.start.0).abs() <= m.range
            && (to.1 - a.start.1).abs() <= m.range
            && d.walk
            && !d.water
            && d.autotile != Some(crate::content::Autotile::Roof)
            && (m.on.is_empty()
                || m.on
                    .iter()
                    .any(|g| *g == d.id || d.terrain.as_deref() == Some(g)))
            && !player.contains(&to)
            && self.npc_at(to.0, to.1).is_none()
            && self.animal_at(to.0, to.1).is_none_or(|j| j == i)
            && self.chest_at(to.0, to.1).is_none()
            && !content
                .map(&self.map_id)
                .def
                .warps
                .iter()
                .any(|w| w.at == to)
    }

    /// Bring the animals to life, a frame at a time. `player` is every tile the party
    /// stands on or is stepping into, `hero` the hero's own. At night they sleep, all but
    /// the crabs; the party never has to walk round them, since they make way.
    pub fn tick_animals(
        &mut self,
        rng: &mut Rng,
        player: &[(i32, i32)],
        hero: (i32, i32),
        night: bool,
        content: &Content,
    ) {
        for i in 0..self.animals.len() {
            let a = &mut self.animals[i];
            let Some(m) = content.tile(a.tile).moves.clone() else {
                continue;
            };
            if let Some(f) = &mut a.flight {
                f.left -= 1;
                if f.left == 0 {
                    a.flight = None;
                }
                continue;
            }
            if a.step_anim > 0 {
                a.step_anim -= 1;
                continue;
            }
            if a.react > 0 {
                a.react -= 1;
                continue;
            }
            let at = (a.x, a.y);
            let near = |to: (i32, i32)| (to.0 - hero.0).abs() + (to.1 - hero.1).abs();
            // Someone walks into it, or near a bird: it makes way.
            if player.contains(&at) || (m.flies && near(at) <= 2) {
                if m.flies {
                    self.fly(i, player, hero, rng, content);
                } else {
                    self.step_animal(i, None, player, rng, content, 6);
                }
                continue;
            }
            if night && m.gait != Gait::Scuttle {
                continue;
            }
            if a.cooldown > 0 {
                a.cooldown -= 1;
                continue;
            }
            // A dog comes to meet the party, up to two cells from the hero.
            let toward = (m.gait == Gait::Trot && (3..=5).contains(&near(at))).then(|| {
                let (dx, dy) = (hero.0 - at.0, hero.1 - at.1);
                if dx.abs() >= dy.abs() {
                    if dx > 0 { Dir::Right } else { Dir::Left }
                } else if dy > 0 {
                    Dir::Down
                } else {
                    Dir::Up
                }
            });
            let (step, _, _) = pace(m.gait);
            self.step_animal(i, toward, player, rng, content, step);
            let (_, lo, hi) = pace(m.gait);
            self.animals[i].cooldown = lo + rng.below(hi - lo + 1);
        }
    }

    /// A step for the animal `i`: the way given if it can go there, else one picked at
    /// random among those it can. Crabs only go sideways.
    fn step_animal(
        &mut self,
        i: usize,
        way: Option<Dir>,
        player: &[(i32, i32)],
        rng: &mut Rng,
        content: &Content,
        frames: u32,
    ) {
        let gait = content
            .tile(self.animals[i].tile)
            .moves
            .as_ref()
            .map(|m| m.gait);
        let ways: &[Dir] = if gait == Some(Gait::Scuttle) {
            &[Dir::Left, Dir::Right]
        } else {
            &[Dir::Down, Dir::Up, Dir::Left, Dir::Right]
        };
        let at = (self.animals[i].x, self.animals[i].y);
        let to = |d: Dir| (at.0 + d.delta().0, at.1 + d.delta().1);
        let open: Vec<Dir> = ways
            .iter()
            .copied()
            .filter(|&d| {
                self.good_for(i, to(d), player, content) && self.joined(content, at, to(d))
            })
            .collect();
        let pick = match way {
            Some(d) if open.contains(&d) => Some(d),
            _ if open.is_empty() => None,
            _ => Some(open[rng.below(open.len() as u32) as usize]),
        };
        let Some(d) = pick else {
            return;
        };
        let a = &mut self.animals[i];
        a.facing = d;
        (a.x, a.y) = to(d);
        a.step_anim = frames;
        a.step_frames = frames;
    }

    /// The bird `i` takes off and lands on a free cell of its range, away from the hero.
    fn fly(
        &mut self,
        i: usize,
        player: &[(i32, i32)],
        hero: (i32, i32),
        rng: &mut Rng,
        content: &Content,
    ) {
        let Some(range) = content
            .tile(self.animals[i].tile)
            .moves
            .as_ref()
            .map(|m| m.range)
        else {
            return;
        };
        let start = self.animals[i].start;
        let side = (2 * range + 1) as u32;
        for _ in 0..16 {
            let to = (
                start.0 - range + rng.below(side) as i32,
                start.1 - range + rng.below(side) as i32,
            );
            let far = (to.0 - hero.0).abs() + (to.1 - hero.1).abs() > 2;
            if far && self.good_for(i, to, player, content) {
                let a = &mut self.animals[i];
                let from = (a.x, a.y);
                if to.0 != from.0 {
                    a.facing = if to.0 > from.0 { Dir::Right } else { Dir::Left };
                }
                (a.x, a.y) = to;
                a.flight = Some(Flight::new(from, to));
                a.cooldown = 60 + rng.below(60);
                return;
            }
        }
    }

    /// Whether the map is under the open sky: outdoors and not dark. Indoors, underground and
    /// on dark maps it is always day for the colours, since those have their own light.
    pub fn open_sky(&self) -> bool {
        matches!(self.kind, MapKind::Overworld | MapKind::Town) && !self.dark
    }

    pub fn tile(&self, x: i32, y: i32) -> Option<usize> {
        self.try_index((x, y)).map(|i| self.tiles[i])
    }

    pub fn npc_at(&self, x: i32, y: i32) -> Option<usize> {
        self.npcs
            .iter()
            .position(|n| n.x == x && n.y == y && !n.behind)
    }

    pub fn chest_at(&self, x: i32, y: i32) -> Option<&FieldChest> {
        self.chests.iter().find(|c| c.at == (x, y))
    }

    pub fn walkable(&self, x: i32, y: i32, content: &Content, g: &GameState) -> bool {
        content.walk_at(|x, y| self.tile(x, y), x, y) && self.free(x, y, g)
    }

    /// Whether one can step between two cells next to each other, by the sides of their tiles
    /// (`Content::joined`).
    pub fn joined(&self, content: &Content, a: (i32, i32), b: (i32, i32)) -> bool {
        content.joined(|x, y| self.tile(x, y), a, b)
    }

    /// Whether a patch set stays on the map only because the party stands on it, its condition
    /// gone: then the next refresh takes it away once they step off.
    pub fn sets_held(&self, g: &GameState, content: &Content) -> bool {
        let m = content.map(&self.map_id);
        m.def
            .patch_sets
            .iter()
            .any(|ps| self.sets_on.contains(&ps.id) && !g.check_all(&ps.when, content))
    }

    /// Where the party goes if the ground it stands on was a patch that is gone, or a patch
    /// has put water over it, while it was away (a load at a later hour), or if on a generated
    /// floor it cannot walk there from the stairs it came in by (a chest moved there off a
    /// passage it cut, or the floor drawn anew with other data put rock there or shut it in a
    /// pocket): the nearest cell it can stand on, on a floor one it can walk to from those
    /// stairs. None if it can stand where it is, if no patch touches its cell (then it stays
    /// wherever it was saved, as before), or if there is nowhere to go.
    pub fn ground_for_party(&self, content: &Content, at: (i32, i32)) -> Option<(i32, i32)> {
        let ok = |p: (i32, i32)| {
            content.walk_at(|x, y| self.tile(x, y), p.0, p.1) && self.chest_at(p.0, p.1).is_none()
        };
        if let Some(f) = &self.floor {
            let reach = self.reach(f.up, ok);
            let reached = |p: (i32, i32)| self.tile(p.0, p.1).is_some() && reach[self.index(p)];
            return if reached(at) {
                None
            } else {
                self.nearest(at, reached)
            };
        }
        let m = content.map(&self.map_id);
        self.tile(at.0, at.1)?;
        let patched = m.def.patches.iter().any(|p| p.at == at)
            || m.sets.iter().flatten().any(|(c, _)| *c == at);
        if !patched || content.walk_at(|x, y| self.tile(x, y), at.0, at.1) {
            return None;
        }
        self.nearest(at, |p| self.tile(p.0, p.1).is_some() && ok(p))
    }

    /// The cells reachable from `from` stepping only on cells `open` says, `from` among them.
    fn reach(&self, from: (i32, i32), open: impl Fn((i32, i32)) -> bool) -> Vec<bool> {
        let mut seen = vec![false; (self.width * self.height) as usize];
        if self.tile(from.0, from.1).is_none() {
            return seen;
        }
        seen[self.index(from)] = true;
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            for dir in [Dir::Down, Dir::Up, Dir::Left, Dir::Right] {
                let (dx, dy) = dir.delta();
                let next = (at.0 + dx, at.1 + dy);
                if self.tile(next.0, next.1).is_some() && !seen[self.index(next)] && open(next) {
                    seen[self.index(next)] = true;
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    /// The nearest cell to `at` (in steps across the grid, not counting walls) that `good`
    /// takes, `at` itself left out.
    fn nearest(&self, at: (i32, i32), good: impl Fn((i32, i32)) -> bool) -> Option<(i32, i32)> {
        (1..self.width + self.height).find_map(|r| {
            // The ring at distance r, from the top going round.
            (-r..=r)
                .flat_map(|dx| {
                    let dy = r - dx.abs();
                    [(at.0 + dx, at.1 - dy), (at.0 + dx, at.1 + dy)]
                })
                .find(|&p| good(p))
        })
    }

    /// Where cell `at`, on the map, lies in the field's rows of cells.
    fn index(&self, at: (i32, i32)) -> usize {
        (at.1 * self.width + at.0) as usize
    }

    /// Where cell `at` lies in the field's rows of cells, or None off the map.
    fn try_index(&self, at: (i32, i32)) -> Option<usize> {
        (at.0 >= 0 && at.1 >= 0 && at.0 < self.width && at.1 < self.height).then(|| self.index(at))
    }

    /// Nobody and no visible chest stands at (`x`, `y`).
    fn free(&self, x: i32, y: i32, g: &GameState) -> bool {
        self.npc_at(x, y).is_none()
            && self
                .chest_at(x, y)
                .is_none_or(|c| c.hidden && c.look.is_none() && !g.chests.contains(&c.id))
    }

    pub fn up_stairs(&self) -> Option<(i32, i32)> {
        self.floor.as_ref().map(|f| f.up)
    }
    pub fn down_stairs(&self) -> Option<(i32, i32)> {
        self.floor.as_ref().map(|f| f.down)
    }

    /// The way to face on arriving at `at` in front of a stair entered by one side: away from
    /// it, as whoever has just come off it. None anywhere else.
    pub fn off_a_stair(&self, content: &Content, at: (i32, i32)) -> Option<Dir> {
        [Dir::Left, Dir::Right].into_iter().find(|d| {
            let stair = (at.0 - d.delta().0, at.1);
            self.tile(stair.0, stair.1)
                .and_then(|t| content.tile(t).enter_from)
                .is_some_and(|side| side.of(stair) == at)
        })
    }

    /// Resolve a warp target that may point at generated stairs, given the target field.
    pub fn resolve_pos(&self, pos: (i32, i32)) -> (i32, i32) {
        let near = |p: (i32, i32)| {
            // Arrive next to the stairs, not on them, so you don't bounce straight back.
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let (x, y) = (p.0 + dx, p.1 + dy);
                if self
                    .floor
                    .as_ref()
                    .is_some_and(|f| f.cell(x, y) == dungeon::Cell::Floor)
                {
                    return (x, y);
                }
            }
            p
        };
        match pos {
            AT_UP_STAIRS => self.up_stairs().map(near).unwrap_or((1, 1)),
            AT_DOWN_STAIRS => self.down_stairs().map(near).unwrap_or((1, 1)),
            p => p,
        }
    }

    /// Try to step from the party's position in a direction.
    pub fn step(&self, g: &GameState, dir: Dir, content: &Content) -> Step {
        let (dx, dy) = dir.delta();
        let (nx, ny) = (g.x + dx, g.y + dy);
        let m = content.map(&self.map_id);
        if self.tile(nx, ny).is_none() {
            if let Some(back) = self.camp_exit(g, content) {
                return back;
            }
            if let Some(exit) = &m.def.exit {
                return Step::Exit(exit.to.clone(), exit.pos.0, exit.pos.1);
            }
            return Step::Blocked;
        }
        // A game saved when every roof row could be walked may stand deeper under one: it
        // walks on any walkable tile until it is out.
        let deep = !content.walk_at(|x, y| self.tile(x, y), g.x, g.y);
        let open = if deep {
            self.tile(nx, ny).is_some_and(|t| content.tile(t).walk) && self.free(nx, ny, g)
        } else {
            self.walkable(nx, ny, content, g)
        };
        if !open || !self.joined(content, (g.x, g.y), (nx, ny)) {
            return Step::Blocked;
        }
        if let Some(w) = self.warp_at(nx, ny, content) {
            if !g.check_all(&w.when, content) {
                return Step::WarpRefused(Refusal {
                    speaker: w.blocked_speaker,
                    text: w
                        .blocked
                        .unwrap_or_else(|| crate::lang::tr("The way is shut.").into()),
                });
            }
            return Step::Warp(w.to.clone(), w.pos.0, w.pos.1);
        }
        Step::Moved
    }

    fn warp_at(&self, x: i32, y: i32, content: &Content) -> Option<Warp> {
        let m = content.map(&self.map_id);
        if let (Some(f), Some(spec)) = (&self.floor, &m.def.generator) {
            if (x, y) == f.up {
                return Some(spec.up.clone());
            }
            if (x, y) == f.down {
                return Some(spec.down.clone());
            }
        }
        self.tent_warp(x, y, content)
            .or_else(|| m.def.warps.iter().find(|w| w.at == (x, y)).cloned())
    }

    /// The lever at a tile, on a drawn map.
    pub fn lever_at<'c>(&self, content: &'c Content, x: i32, y: i32) -> Option<&'c Lever> {
        match self.floor {
            Some(_) => None,
            None => content
                .map(&self.map_id)
                .def
                .levers
                .iter()
                .find(|l| l.at == (x, y)),
        }
    }

    /// The secret at a tile, on a drawn map.
    pub fn secret_at<'c>(&self, content: &'c Content, x: i32, y: i32) -> Option<&'c Secret> {
        match self.floor {
            Some(_) => None,
            None => content
                .map(&self.map_id)
                .def
                .secrets
                .iter()
                .find(|s| s.at == (x, y)),
        }
    }

    /// The zones of this map: none on a generated floor.
    pub fn zones<'c>(&self, content: &'c Content) -> &'c [Zone] {
        match self.floor {
            Some(_) => &[],
            None => &content.map(&self.map_id).def.zones,
        }
    }

    /// The zone at a tile, on a drawn map.
    pub fn zone<'c>(&self, content: &'c Content, x: i32, y: i32) -> Option<&'c Zone> {
        match self.floor {
            Some(_) => None,
            None => content.map(&self.map_id).zone_at(x, y),
        }
    }

    /// The encounter table at a tile: its zone's, or the map's.
    pub fn table<'c>(&self, content: &'c Content, x: i32, y: i32) -> Option<&'c EncounterTable> {
        let id = match self.zone(content, x, y) {
            Some(z) => z.encounters.as_ref()?,
            None => self.encounters.as_ref()?,
        };
        content.encounters.get(id)
    }

    /// Advance the encounter meter after a step; true if a battle starts here.
    pub fn roll_encounter(&self, g: &mut GameState, content: &Content) -> Option<Vec<String>> {
        // A repellent: every step counts it down, and while it lasts the meter stays put.
        if g.repel_steps > 0 {
            g.repel_steps -= 1;
            if g.repel_steps == 0 {
                g.say(crate::lang::tr("The repellent wears off."));
            }
            return None;
        }
        let table = self.table(content, g.x, g.y)?;
        let t = content.tile(self.tile(g.x, g.y)?);
        if t.encounter <= 0.0 {
            return None;
        }
        let night = matches!(g.time.phase(), crate::game::DayPhase::Night);
        let at_night = content.map(&self.map_id).def.night_encounters;
        let rate = t.encounter
            * if night { at_night.unwrap_or(1.3) } else { 1.0 }
            * g.world.encounter_factor(&self.map_id, content);
        g.encounter_meter += rate;
        // No battle in the first few steps after the last one, then a rising chance.
        let grace = (f64::from(table.steps) * 0.35).max(3.0);
        if g.encounter_meter < grace {
            return None;
        }
        let p = (1.0 / f64::from(table.steps.max(1))) * rate * 1.6;
        if !g.rng.chance(p) {
            return None;
        }
        g.encounter_meter = 0.0;
        // Only groups whose every enemy is out at this hour.
        let groups: Vec<&crate::content::EncounterGroup> = table
            .groups
            .iter()
            .filter(|gr| gr.enemies.iter().all(|e| content.enemy(e).out(night)))
            .collect();
        let weights: Vec<f64> = groups.iter().map(|gr| gr.weight).collect();
        let pick = g.rng.weighted(&weights)?;
        Some(rare_forms(
            groups[pick].enemies.clone(),
            g.seed,
            g.steps,
            content,
        ))
    }

    /// Bring the people on the map to life, a frame at a time. Those who may wander take a
    /// short walk to somewhere near home at an easy pace, rest a while, and set off again;
    /// those kept to one spot stay at their work and now and then look around before turning
    /// back to it. `player` is every tile the party stands on or is stepping into. The same
    /// random stream gives the same day in town.
    pub fn tick_npcs(&mut self, rng: &mut Rng, player: &[(i32, i32)], content: &Content) {
        for i in 0..self.npcs.len() {
            let n = &mut self.npcs[i];
            if n.step_anim > 0 {
                n.step_anim -= 1;
                if n.step_anim == 0 && n.route.is_empty() {
                    self.face_hero(i, player);
                }
                continue;
            }
            // In bed or on the ground: they keep still.
            if n.asleep || n.fallen {
                continue;
            }
            if n.cooldown > 0 {
                n.cooldown -= 1;
                continue;
            }
            if n.behind {
                let at = (n.x, n.y);
                // Someone still stepping off the doorstep is in the way too.
                let leaving_it = self.npcs.iter().any(|o| {
                    let (dx, dy) = o.facing.delta();
                    o.step_anim > 0 && !o.behind && (o.x - dx, o.y - dy) == at
                });
                if player.contains(&at) || self.npc_at(at.0, at.1).is_some() || leaving_it {
                    continue;
                }
                self.npcs[i].behind = false;
            }
            if !self.npcs[i].route.is_empty() {
                self.walk_route(i, player, content);
                continue;
            }
            if self.staged.contains(&self.npcs[i].npc) {
                // On stage: they stand where the scene put them, facing the hero.
                continue;
            }
            let n = &mut self.npcs[i];
            if n.wander == 0 {
                // At work: a glance to one side, then back to the work for a good while.
                if n.facing == n.rest {
                    let sides = match n.rest {
                        Dir::Down | Dir::Up => [Dir::Left, Dir::Right],
                        Dir::Left | Dir::Right => [Dir::Down, Dir::Up],
                    };
                    n.facing = sides[rng.below(2) as usize];
                    n.cooldown = 40 + rng.below(50);
                } else {
                    n.facing = n.rest;
                    n.cooldown = 150 + rng.below(240);
                }
                continue;
            }
            let (x, y) = (n.x, n.y);
            let Some(goal) = n.goal else {
                // Rested: somewhere else near home to walk to, or only a look around.
                if rng.below(3) == 0 {
                    n.facing = [Dir::Down, Dir::Up, Dir::Left, Dir::Right][rng.below(4) as usize];
                    n.cooldown = 45 + rng.below(60);
                } else {
                    let w = n.wander as u32;
                    let gx = n.home.0 + rng.below(2 * w + 1) as i32 - n.wander;
                    let gy = n.home.1 + rng.below(2 * w + 1) as i32 - n.wander;
                    n.goal = ((gx, gy) != (x, y)).then_some((gx, gy));
                }
                continue;
            };
            if goal == (x, y) {
                n.goal = None;
                n.cooldown = 75 + rng.below(150);
                continue;
            }
            // A step along the longer way to go first, else along the other.
            let (dx, dy) = (goal.0 - x, goal.1 - y);
            let along_x = (dx != 0).then_some(if dx > 0 { Dir::Right } else { Dir::Left });
            let along_y = (dy != 0).then_some(if dy > 0 { Dir::Down } else { Dir::Up });
            let ways = if dx.abs() >= dy.abs() {
                [along_x, along_y]
            } else {
                [along_y, along_x]
            };
            let mut moved = false;
            let mut waiting = false;
            for dir in ways.into_iter().flatten() {
                let (sx, sy) = dir.delta();
                let to = (x + sx, y + sy);
                if player.contains(&to) {
                    // Someone in the way: wait for them, facing them.
                    self.npcs[i].facing = dir;
                    waiting = true;
                    break;
                }
                if self.free_for(i, to, content) {
                    let n = &mut self.npcs[i];
                    n.facing = dir;
                    (n.x, n.y) = to;
                    n.step_anim = NPC_STEP_FRAMES;
                    moved = true;
                    break;
                }
            }
            let n = &mut self.npcs[i];
            if waiting {
                n.cooldown = 15;
            } else if !moved {
                // Nowhere to go from here: rest, and think of somewhere else.
                n.goal = None;
                n.cooldown = 60 + rng.below(90);
            }
        }
        // Through the door: gone to the other map.
        self.npcs
            .retain(|n| !(n.leaving && n.route.is_empty() && n.step_anim == 0));
    }

    /// The time of day turned: `was` is the game a moment before, `g` now. Instead of jumping
    /// to their new places, the people on this map walk there. Those going to a map next door
    /// walk out of the door to it, and those coming from one walk in from the door they come
    /// through, whatever put them there (their schedule or a spot kept for a time of day).
    /// Whoever finds no way is moved at once, as before. The ways are found here, once, not
    /// every frame.
    pub fn change_phase(&mut self, was: &GameState, g: &GameState, content: &Content) {
        self.walk_home(was, g, content, false);
    }

    /// A scene with people walking closed: `was` is the game before it, `g` now. Whoever it
    /// had on stage walks to where they belong now, as at a change of the time of day, but
    /// round the people standing near them (they stand close together in front of the
    /// party, and would otherwise wait for each other).
    pub fn end_scene(&mut self, was: &GameState, g: &GameState, content: &Content) {
        self.staged.clear();
        self.walk_home(was, g, content, true);
    }

    /// People walk from where they stand to where `g` has them, against `was`. With
    /// `around`, each way goes round where the others and the hero stand, if it can.
    fn walk_home(&mut self, was: &GameState, g: &GameState, content: &Content, around: bool) {
        let old = self.npcs.clone();
        self.refresh(g, content);
        if self.floor.is_some() {
            return;
        }
        // The maps next door, and who stands on each of them then and now; looked at only
        // when someone comes or goes.
        let mut near: Option<Vec<NextDoor>> = None;
        let hero = (g.map == self.map_id).then_some((g.x, g.y));
        let mut stagger = 0u32;
        for i in 0..self.npcs.len() {
            let n = &self.npcs[i];
            if n.leaving || !n.route.is_empty() {
                continue;
            }
            let start = match old.iter().find(|o| o.npc == n.npc) {
                Some(o) if (o.x, o.y) == (n.x, n.y) => continue,
                Some(o) => (o.x, o.y),
                None => {
                    let id = n.npc.clone();
                    match near
                        .get_or_insert_with(|| self.next_door(was, g, content))
                        .iter()
                        .find(|d| d.then.npcs.iter().any(|m| m.npc == id))
                    {
                        Some(d) => d.door,
                        None => continue,
                    }
                }
            };
            let n = &self.npcs[i];
            if start == n.home {
                continue;
            }
            // Someone on the doorstep: wait behind the door for them to step off it.
            let behind = Some(start) == hero || self.npc_at(start.0, start.1).is_some();
            if behind && old.iter().any(|o| o.npc == n.npc) {
                continue;
            }
            let standing: Vec<(i32, i32)> = if around {
                old.iter()
                    .filter(|o| o.npc != n.npc)
                    .map(|o| (o.x, o.y))
                    .chain(hero)
                    .filter(|&at| at != n.home)
                    .collect()
            } else {
                Vec::new()
            };
            let Some(route) = self
                .route(content, start, n.home, &standing)
                .or_else(|| self.route(content, start, n.home, &[]))
            else {
                continue;
            };
            let facing = old.iter().find(|o| o.npc == n.npc).map(|o| o.facing);
            stagger += 1;
            let n = &mut self.npcs[i];
            (n.x, n.y) = start;
            n.facing = facing.unwrap_or(n.facing);
            n.route = route;
            n.bed = n.asleep;
            n.asleep = false;
            n.goal = None;
            n.step_anim = 0;
            n.stuck = 0;
            n.behind = behind;
            n.cooldown = 10 + (stagger * 17) % 40;
        }
        for o in &old {
            if o.leaving || self.npcs.iter().any(|n| n.npc == o.npc) {
                continue;
            }
            let Some(door) = near
                .get_or_insert_with(|| self.next_door(was, g, content))
                .iter()
                .find(|d| d.now.npcs.iter().any(|m| m.npc == o.npc))
                .map(|d| d.door)
            else {
                continue;
            };
            let Some(route) = self.route(content, (o.x, o.y), door, &[]) else {
                continue;
            };
            stagger += 1;
            self.npcs.push(NpcInst {
                route,
                leaving: true,
                asleep: false,
                fallen: false,
                bed: false,
                goal: None,
                step_anim: 0,
                stuck: 0,
                cooldown: 10 + (stagger * 17) % 40,
                ..o.clone()
            });
        }
    }

    /// The drawn maps with a door to or from this one, laid out for `was` and for `g`.
    fn next_door(&self, was: &GameState, g: &GameState, content: &Content) -> Vec<NextDoor> {
        let here = &content.map(&self.map_id).def;
        let mut ids: Vec<&str> = here.warps.iter().map(|w| w.to.as_str()).collect();
        if let Some(e) = &here.exit {
            ids.push(&e.to);
        }
        for (id, m) in &content.maps {
            let leads_here = m.def.warps.iter().any(|w| w.to == self.map_id)
                || m.def.exit.as_ref().is_some_and(|e| e.to == self.map_id);
            if leads_here {
                ids.push(id);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .filter(|id| *id != self.map_id)
            .filter(|id| {
                content
                    .maps
                    .get(*id)
                    .is_some_and(|m| m.def.generator.is_none())
            })
            .filter_map(|id| {
                let door = self.door(content, id)?;
                Some(NextDoor {
                    door,
                    then: Field::enter(id, was, content),
                    now: Field::enter(id, g, content),
                })
            })
            .collect()
    }

    /// Where someone going to (or coming from) the map `to` goes through on this map: this
    /// map's warp to it, or else where that map's warp or exit leads in here, and from there
    /// the doorstep on the edge of the map next to it, if there is one to stand on.
    fn door(&self, content: &Content, to: &str) -> Option<(i32, i32)> {
        let here = content.map(&self.map_id);
        if let Some(w) = here.def.warps.iter().find(|w| w.to == to) {
            return self.tile(w.at.0, w.at.1).is_some().then_some(w.at);
        }
        let there = &content.maps.get(to)?.def;
        let arrive = there
            .warps
            .iter()
            .find(|w| w.to == self.map_id)
            .map(|w| w.pos)
            .or_else(|| {
                there
                    .exit
                    .as_ref()
                    .filter(|e| e.to == self.map_id)
                    .map(|e| e.pos)
            })
            .filter(|&(x, y)| self.tile(x, y).is_some())?;
        let edge =
            |(x, y): (i32, i32)| x == 0 || y == 0 || x == self.width - 1 || y == self.height - 1;
        let doorstep = [Dir::Down, Dir::Up, Dir::Left, Dir::Right]
            .into_iter()
            .map(|d| (arrive.0 + d.delta().0, arrive.1 + d.delta().1))
            .find(|&(x, y)| edge((x, y)) && self.tile(x, y).is_some_and(|t| content.tile(t).walk));
        Some(doorstep.unwrap_or(arrive))
    }

    /// The shortest walk from `from` to `to` for a person, the tiles after `from` in order:
    /// on the ground, off the roofs, past no chest and through no door but the one at `to`,
    /// and around the tiles in `avoid`. None if there is no way.
    fn route(
        &self,
        content: &Content,
        from: (i32, i32),
        to: (i32, i32),
        avoid: &[(i32, i32)],
    ) -> Option<Vec<(i32, i32)>> {
        let warps = &content.map(&self.map_id).def.warps;
        let open = |at: (i32, i32)| {
            at == to
                || (self.tile(at.0, at.1).is_some_and(|t| {
                    let d = content.tile(t);
                    d.walk && d.autotile != Some(crate::content::Autotile::Roof)
                }) && self.chest_at(at.0, at.1).is_none()
                    && !warps.iter().any(|w| w.at == at)
                    && !avoid.contains(&at))
        };
        let index = |(x, y): (i32, i32)| (y * self.width + x) as usize;
        if self.tile(from.0, from.1).is_none() || self.tile(to.0, to.1).is_none() {
            return None;
        }
        let mut came: Vec<Option<(i32, i32)>> = vec![None; (self.width * self.height) as usize];
        came[index(from)] = Some(from);
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            if at == to {
                let mut path = vec![to];
                let mut back = to;
                while let Some(prev) = came[index(back)].filter(|&p| p != from) {
                    path.push(prev);
                    back = prev;
                }
                path.reverse();
                return Some(path);
            }
            for dir in [Dir::Down, Dir::Up, Dir::Left, Dir::Right] {
                let (dx, dy) = dir.delta();
                let next = (at.0 + dx, at.1 + dy);
                if self.tile(next.0, next.1).is_some()
                    && came[index(next)].is_none()
                    && open(next)
                    && self.joined(content, at, next)
                {
                    came[index(next)] = Some(at);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// A step along the route of the NPC `i`, or a wait for whoever is in the way. After a
    /// while in the way they look for another way round; if none comes they go at once.
    fn walk_route(&mut self, i: usize, player: &[(i32, i32)], content: &Content) {
        let n = &self.npcs[i];
        let (at, next) = ((n.x, n.y), n.route[0]);
        let dir = Dir::toward(at, next).unwrap_or(n.facing);
        let goal = *n.route.last().unwrap();
        // The way went over ground that has changed since (a lake risen over it): another
        // way, or straight there if there is none. The goal itself is always open, as in
        // `route`: a bed or a seat is not ground to walk on, but it is where they are going.
        if next != goal
            && !self
                .tile(next.0, next.1)
                .is_some_and(|t| content.tile(t).walk)
        {
            let other = self.route(content, at, goal, &[]);
            let n = &mut self.npcs[i];
            match other {
                Some(r) => n.route = r,
                None => {
                    n.route.clear();
                    if !n.leaving {
                        (n.x, n.y) = goal;
                        n.asleep = n.bed;
                        n.bed = false;
                    }
                }
            }
            return;
        }
        let blocked = player.contains(&next)
            || self.npc_at(next.0, next.1).is_some()
            || self.animal_at(next.0, next.1).is_some();
        if blocked {
            let n = &mut self.npcs[i];
            n.facing = dir;
            n.cooldown = 15;
            n.stuck += 15;
            if n.stuck >= STUCK_FRAMES {
                let mut avoid: Vec<(i32, i32)> = player.to_vec();
                avoid.extend(
                    self.npcs
                        .iter()
                        .enumerate()
                        .filter(|&(j, _)| j != i)
                        .map(|(_, o)| (o.x, o.y)),
                );
                avoid.extend(self.animals.iter().map(|a| (a.x, a.y)));
                avoid.retain(|&t| t != goal);
                let other = self.route(content, at, goal, &avoid);
                let n = &mut self.npcs[i];
                match other {
                    Some(r) => {
                        n.route = r;
                        n.stuck = 0;
                    }
                    None if n.stuck >= GIVE_UP_FRAMES => {
                        n.route.clear();
                        if !n.leaving {
                            (n.x, n.y) = goal;
                            n.asleep = n.bed;
                            n.bed = false;
                        }
                        self.face_hero(i, player);
                    }
                    None => {}
                }
            }
            return;
        }
        let n = &mut self.npcs[i];
        n.facing = dir;
        (n.x, n.y) = next;
        n.route.remove(0);
        n.step_anim = NPC_STEP_FRAMES;
        n.stuck = 0;
        if n.route.is_empty() && n.bed {
            n.asleep = true;
            n.bed = false;
        }
    }

    /// `appear:` in a scene: `npc` shows at `at` and is on stage until the scene ends. Whoever
    /// is already on the map starts from where they are. On a cell someone stands on they
    /// wait behind it, out of sight, and come out once it is free, so several who come in
    /// by the same cell come out one after another.
    pub fn appear(&mut self, npc: &str, at: (i32, i32), player: &[(i32, i32)]) {
        if !self.staged.iter().any(|s| s == npc) {
            self.staged.push(npc.to_string());
        }
        if let Some(n) = self.npcs.iter_mut().find(|n| n.npc == npc) {
            n.leaving = false;
            n.asleep = false;
            n.bed = false;
            return;
        }
        let behind = player.contains(&at) || self.npc_at(at.0, at.1).is_some();
        let facing = player.first().map_or(Dir::Down, |&h| facing_to(at, h));
        self.npcs.push(NpcInst {
            npc: npc.to_string(),
            x: at.0,
            y: at.1,
            home: at,
            wander: 0,
            facing,
            cooldown: 0,
            step_anim: 0,
            goal: None,
            rest: facing,
            asleep: false,
            fallen: false,
            route: Vec::new(),
            leaving: false,
            bed: false,
            stuck: 0,
            behind,
        });
    }

    /// `walk:` in a scene: `npc` walks to `to`, or to the nearest free cell they can get to
    /// if someone stands there, someone else is on their way there, or it is no ground.
    /// They stay there, facing the hero, until the scene ends. False if they are not on the
    /// map.
    pub fn walk_to(
        &mut self,
        npc: &str,
        to: (i32, i32),
        player: &[(i32, i32)],
        content: &Content,
    ) -> bool {
        let Some(i) = self.npcs.iter().position(|n| n.npc == npc) else {
            return false;
        };
        if !self.staged.iter().any(|s| s == npc) {
            self.staged.push(npc.to_string());
        }
        let from = (self.npcs[i].x, self.npcs[i].y);
        let goal = self.free_spot(i, to, player, content).unwrap_or(from);
        let route = if goal == from {
            Vec::new()
        } else {
            self.route(content, from, goal, &[]).unwrap_or_default()
        };
        let n = &mut self.npcs[i];
        n.home = goal;
        n.wander = 0;
        n.goal = None;
        n.leaving = false;
        n.asleep = false;
        n.bed = false;
        n.stuck = 0;
        n.route = route;
        if n.route.is_empty() && n.step_anim == 0 {
            self.face_hero(i, player);
        }
        true
    }

    /// The cell nearest `to` (`to` itself first) where the NPC `i` can end a walk: open
    /// ground nobody stands on or is walking to, with a way to it from where they are.
    fn free_spot(
        &self,
        i: usize,
        to: (i32, i32),
        player: &[(i32, i32)],
        content: &Content,
    ) -> Option<(i32, i32)> {
        let from = (self.npcs[i].x, self.npcs[i].y);
        let warps = &content.map(&self.map_id).def.warps;
        let open = |at: (i32, i32)| {
            self.tile(at.0, at.1).is_some_and(|t| {
                let d = content.tile(t);
                d.walk && d.autotile != Some(crate::content::Autotile::Roof)
            }) && self.chest_at(at.0, at.1).is_none()
                && !warps.iter().any(|w| w.at == at)
        };
        let taken = |at: (i32, i32)| {
            player.contains(&at)
                || self.npcs.iter().enumerate().any(|(j, o)| {
                    j != i
                        && (o.route.last() == Some(&at)
                            || (o.route.is_empty() && !o.behind && (o.x, o.y) == at))
                })
        };
        let index = |(x, y): (i32, i32)| (y * self.width + x) as usize;
        self.tile(to.0, to.1)?;
        let mut seen = vec![false; (self.width * self.height) as usize];
        seen[index(to)] = true;
        let mut queue = std::collections::VecDeque::from([to]);
        while let Some(at) = queue.pop_front() {
            if open(at)
                && !taken(at)
                && (at == from || self.route(content, from, at, &[]).is_some())
            {
                return Some(at);
            }
            for dir in [Dir::Down, Dir::Up, Dir::Left, Dir::Right] {
                let (dx, dy) = dir.delta();
                let next = (at.0 + dx, at.1 + dy);
                if self.tile(next.0, next.1).is_some() && !seen[index(next)] {
                    seen[index(next)] = true;
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// Whether anyone on stage is still on the way, or waiting to come out.
    pub fn walking(&self) -> bool {
        self.npcs.iter().any(|n| {
            self.staged.contains(&n.npc) && (!n.route.is_empty() || n.behind || n.step_anim > 0)
        })
    }

    /// Everyone on stage gets where they are going at once, facing the hero.
    pub fn arrive_all(&mut self, player: &[(i32, i32)]) {
        for i in 0..self.npcs.len() {
            if !self.staged.contains(&self.npcs[i].npc) {
                continue;
            }
            let n = &mut self.npcs[i];
            if let Some(&end) = n.route.last() {
                (n.x, n.y) = end;
            }
            n.route.clear();
            n.behind = false;
            n.step_anim = 0;
            n.stuck = 0;
            self.face_hero(i, player);
        }
    }

    /// Someone on stage who has got where they were going turns to the hero, the first
    /// tile in `player`.
    fn face_hero(&mut self, i: usize, player: &[(i32, i32)]) {
        let n = &mut self.npcs[i];
        if let Some(&hero) = player.first()
            && self.staged.contains(&n.npc)
            && (n.x, n.y) != hero
        {
            n.facing = facing_to((n.x, n.y), hero);
            n.rest = n.facing;
        }
    }

    /// Whether the NPC `i` may step onto `to`: open ground off the roofs, near their home,
    /// with no one and nothing there and no door.
    fn free_for(&self, i: usize, to: (i32, i32), content: &Content) -> bool {
        let n = &self.npcs[i];
        let (nx, ny) = to;
        // People in the village keep to the ground: a roof hides whoever walks under it.
        self.tile(nx, ny).is_some_and(|t| {
            let d = content.tile(t);
            d.walk && d.autotile != Some(crate::content::Autotile::Roof)
        }) && self.joined(content, (n.x, n.y), to)
            && (nx - n.home.0).abs() <= n.wander
            && (ny - n.home.1).abs() <= n.wander
            && self.npc_at(nx, ny).is_none()
            && !self.npcs.iter().any(|o| o.route.last() == Some(&to))
            && self.animal_at(nx, ny).is_none()
            && self.chest_at(nx, ny).is_none()
            && !content
                .map(&self.map_id)
                .def
                .warps
                .iter()
                .any(|w| w.at == (nx, ny))
    }
}

/// Make a loaded game stand somewhere real before it is played.
///
/// - A save made on an older layout of the maps moves with `data/save_moves.toml`, its
///   position and its last inn alike. The table's `restart`, if it has one, then takes
///   whoever is not on the maps it leaves alone to where a story begins again.
/// - A position on a map that no longer exists, or on a tile that cannot be walked, goes to
///   the last inn; if the inn is no good either, to the start of the game. The last inn falls
///   back to the start the same way, so the homing thread and a defeat never lead nowhere.
///
/// Returns what was moved, for the log; nothing for a save that was fine.
pub fn settle(g: &mut GameState, content: &Content) -> Vec<String> {
    let mut notes = Vec::new();
    if g.layout < content.layout.layout {
        let restart = content.restart_for(g.layout, &g.map, &g.flags);
        for layout in g.layout + 1..=content.layout.layout {
            if let Some(to) = content.layout.moved(layout, &g.map, (g.x, g.y)) {
                notes.push(format!(
                    "{} {:?} -> {to:?} (layout {layout})",
                    g.map,
                    (g.x, g.y)
                ));
                (g.x, g.y) = to;
            }
            let (map, x, y) = &g.last_inn;
            if let Some(to) = content.layout.moved(layout, map, (*x, *y)) {
                (g.last_inn.1, g.last_inn.2) = to;
            }
            if let Some(r) = restart.filter(|r| r.layout == layout) {
                notes.push(format!(
                    "{} {:?} -> {:?} (layout {layout}, restart)",
                    g.map,
                    (g.x, g.y),
                    r.to
                ));
                (g.map, g.x, g.y) = r.to.clone();
                g.last_inn = r.inn.clone();
                g.flags.extend(r.set.iter().cloned());
                if let Some(h) = r.hour {
                    g.time.wake(u64::from(h));
                }
            }
        }
        g.layout = content.layout.layout;
    }
    let stands = |map: &str, x: i32, y: i32, g: &GameState| {
        content.maps.contains_key(map) && {
            let f = Field::enter(map, g, content);
            let (x, y) = f.resolve_pos((x, y));
            content.walk_at(|x, y| f.tile(x, y), x, y)
        }
    };
    let start = (
        content.start.map.clone(),
        content.start.pos.0,
        content.start.pos.1,
    );
    if !stands(&g.last_inn.0, g.last_inn.1, g.last_inn.2, g) {
        notes.push(format!("last inn {:?} -> start", g.last_inn));
        g.last_inn = start.clone();
    }
    if !stands(&g.map, g.x, g.y, g) {
        notes.push(format!(
            "{} {:?} -> last inn {:?}",
            g.map,
            (g.x, g.y),
            g.last_inn
        ));
        (g.map, g.x, g.y) = g.last_inn.clone();
    }
    notes
}

/// The flag of the cracked wall on a generated floor.
pub fn secret_flag(map_id: &str) -> String {
    format!("secret:{map_id}")
}

/// The flag of a secret found on a drawn map.
pub fn found_flag(map_id: &str, secret: &str) -> String {
    format!("secret:{map_id}:{secret}")
}

/// Frames an NPC takes over one step: an easy stroll, slower than the party.
pub const NPC_STEP_FRAMES: u32 = 12;
/// Frames someone on their way waits for whoever is in it before looking for another way.
const STUCK_FRAMES: u32 = 90;
/// Frames after which someone who finds no way round goes at once: 10 seconds.
const GIVE_UP_FRAMES: u32 = 300;

/// The way a placement has its NPC face, down unless it says otherwise.
/// The way to face from `from` to look at `to`: along the longer of the two distances.
fn facing_to(from: (i32, i32), to: (i32, i32)) -> Dir {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if dx.abs() > dy.abs() {
        if dx > 0 { Dir::Right } else { Dir::Left }
    } else if dy < 0 {
        Dir::Up
    } else {
        Dir::Down
    }
}

fn placed_facing(p: &crate::content::Placement) -> Dir {
    match p.facing.as_deref() {
        Some("up") => Dir::Up,
        Some("left") => Dir::Left,
        Some("right") => Dir::Right,
        _ => Dir::Down,
    }
}

/// A random battle's enemies, with at most one of them in its rare form. The dice come from
/// their own stream, picked by the step count, so the main stream (and every battle after this
/// one in a game saved before rare forms) is the same as without them.
pub fn rare_forms(
    mut enemies: Vec<String>,
    seed: u64,
    step: u64,
    content: &Content,
) -> Vec<String> {
    let mut rng = Rng::derive(seed, &format!("rare:{step}"));
    for e in enemies.iter_mut() {
        if let Some(rare) = content.rare_form(e)
            && rng.chance(rare.rare_chance)
        {
            *e = rare.id.clone();
            break;
        }
    }
    enemies
}

/// Votes for grounds around a cell: each ground and how many neighbours give it.
#[derive(Default)]
struct Votes(Vec<(usize, i32)>);

impl Votes {
    fn add(&mut self, ground: usize, k: i32) {
        match self.0.iter_mut().find(|c| c.0 == ground) {
            Some(c) => c.1 += k,
            None => self.0.push((ground, k)),
        }
    }

    fn total(&self) -> i32 {
        self.0.iter().map(|c| c.1).sum()
    }

    /// The most voted, ties to the higher `priority`, then the lower index.
    fn best(&self, content: &Content) -> Option<usize> {
        self.0
            .iter()
            .max_by_key(|(n, c)| (*c, content.tile(*n).priority, std::cmp::Reverse(*n)))
            .map(|c| c.0)
    }
}
