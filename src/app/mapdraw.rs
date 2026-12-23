//! Maps drawn in layers (the contract is "Maps in layers" in docs/ART_GUIDE.md):
//!
//! 1. Ground, pixel by pixel. Where two kinds of ground meet, the border is decided per pixel
//!    from the four nearest tile centres plus a little noise, so it is organic and stays
//!    close to the tile edge. Higher terrains lie over lower ones with a thin rim; water gets
//!    lapping foam. Variants and small decals break up large areas.
//! 2. Floors walked on (bridges, docks), flat on the ground and under everything else.
//! 3. Structures (walls, doors, fences), joined to their neighbours, and the shadows
//!    buildings cast.
//! 4. Objects, roofs and people together, sorted by where their feet are, each object with a
//!    soft shadow at its base. A roof stands at the foot of its walls, so whoever walks
//!    behind a house is hidden by it.

use crate::content::{Anim, Autotile, Content, Forest, Layer, MapKind, TileDef};
use crate::field::Field;
use crate::render::{Art, Canvas, DrawOpts, Look, Palette, Rgb, Sprite};
use crate::ui::INK;

pub const TILE: i32 = crate::field::TILE;

/// How far the shadow of a building with `wall_shadow` falls from its sprite, right and
/// down, in pixels (the light comes from the top left).
pub const BUILDING_SHADOW: (i32, i32) = (8, 5);

/// How far the shadow of a sprite with `wall_shadow`, as tall as `height`, falls on a map of
/// `kind`. Outdoors always `BUILDING_SHADOW`. Indoors the furniture is small and close
/// together: the full shift from four cells up, and less for less, an eighth of the height to
/// the right and a twelfth down. A chair or a keg one cell tall casts its shadow two pixels
/// right and one down, close under it, not a block beside it half its width.
pub fn building_shadow(kind: MapKind, height: usize) -> (i32, i32) {
    let (sx, sy) = BUILDING_SHADOW;
    if kind != MapKind::Interior {
        return (sx, sy);
    }
    let h = height as i32;
    ((h / 8).min(sx), (h / 12).min(sy))
}

/// A stable pseudo-random number for a place (`a`, `b`) and a purpose (`seed`): the same
/// inputs always give the same number, so decorations stay put between frames.
pub fn mix(a: i64, b: i64, seed: u64) -> u64 {
    let mut z = (a as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(seed.wrapping_mul(0x1656_67B1_9E37_79F9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Smooth value noise in -1..1 on a 4-pixel lattice.
fn noise(x: i32, y: i32) -> f32 {
    let (ix, iy) = (x.div_euclid(4), y.div_euclid(4));
    let fx = (x.rem_euclid(4) as f32 + 0.5) / 4.0;
    let fy = (y.rem_euclid(4) as f32 + 0.5) / 4.0;
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let n = |a: i32, b: i32| unit(mix(a as i64, b as i64, 7));
    let top = n(ix, iy) * (1.0 - sx) + n(ix + 1, iy) * sx;
    let bottom = n(ix, iy + 1) * (1.0 - sx) + n(ix + 1, iy + 1) * sx;
    (top * (1.0 - sy) + bottom * sy) * 2.0 - 1.0
}

/// What the renderer needs to know about each tile kind, looked up once per frame.
struct Kind<'a> {
    def: &'a TileDef,
    sprite: Option<&'a Sprite>,
    /// How `sprite` moves, from its `[anim]` table.
    anim: Option<&'a Anim>,
    terrain: usize,
    edge: Option<Rgb>,
}

pub struct Painter<'a> {
    art: &'a Art,
    /// The map's biome palette, or the base: everything a painter draws is scenery.
    palette: &'a Palette,
    /// The same for tiles that give light: after dark they keep their warm colours.
    lit: &'a Palette,
    content: &'a Content,
    field: &'a Field,
    kinds: Vec<Kind<'a>>,
    /// Ground tile under each map tile, for the tiles in view (plus a margin): origin, width
    /// and the tiles row by row.
    grounds: (i32, i32, i32, Vec<Option<usize>>),
    frame: u64,
    /// Dusk, night and dawn: animations play their night frames.
    night: bool,
}

impl<'a> Painter<'a> {
    pub fn new(art: &'a Art, content: &'a Content, field: &'a Field, frame: u64) -> Self {
        let palette = art.scene_palette(field.biome.as_deref());
        Self::with(art, content, field, frame, palette, palette)
    }

    /// A painter for a moment outdoors: the scenery and its lights take `look`'s colours.
    pub fn new_at(
        art: &'a Art,
        content: &'a Content,
        field: &'a Field,
        frame: u64,
        look: &'a Look,
    ) -> Self {
        Self::with(art, content, field, frame, &look.scene, &look.lit)
    }

    fn with(
        art: &'a Art,
        content: &'a Content,
        field: &'a Field,
        frame: u64,
        palette: &'a Palette,
        lit: &'a Palette,
    ) -> Self {
        let mut names: Vec<String> = Vec::new();
        let kinds = content
            .tiles
            .iter()
            .map(|def| {
                let name = def.terrain.clone().unwrap_or_else(|| def.id.clone());
                let terrain = match names.iter().position(|n| *n == name) {
                    Some(i) => i,
                    None => {
                        names.push(name);
                        names.len() - 1
                    }
                };
                Kind {
                    def,
                    sprite: art.sprite(&def.sprite),
                    anim: content.anims.get(&def.sprite),
                    terrain,
                    edge: def
                        .edge
                        .and_then(|k| palette.index(k))
                        .map(|i| palette.colors[i as usize]),
                }
            })
            .collect();
        Painter {
            art,
            palette,
            lit,
            content,
            field,
            kinds,
            grounds: (0, 0, 0, Vec::new()),
            frame,
            night: false,
        }
    }

    /// Draw the night frames of animations: from dusk to dawn, when lamps and windows are lit.
    pub fn at_night(mut self, night: bool) -> Self {
        self.night = night;
        self
    }

    /// The palette scenery is drawn with on this map.
    pub fn palette(&self) -> &'a Palette {
        self.palette
    }

    /// The palettes for `paint_items`, with `people` for people and chests.
    pub fn palettes(&self, people: &'a Palette) -> Palettes<'a> {
        Palettes {
            scene: self.palette,
            lit: self.lit,
            people,
        }
    }

    fn kind(&self, idx: usize) -> &Kind<'a> {
        &self.kinds[idx]
    }

    fn tile(&self, tx: i32, ty: i32) -> Option<usize> {
        self.field.tile(tx, ty)
    }

    fn layer(&self, tx: i32, ty: i32) -> Option<Layer> {
        self.tile(tx, ty).map(|i| self.kind(i).def.layer)
    }

    /// Whether the cell is water, as its tile says.
    fn water(&self, tx: i32, ty: i32) -> bool {
        self.tile(tx, ty).is_some_and(|i| self.kind(i).def.water)
    }

    /// Work out the ground under every tile of a window.
    pub fn prepare(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (ox, oy, w) = (x0 - 2, y0 - 2, x1 - x0 + 5);
        let mut v = Vec::with_capacity((w * (y1 - y0 + 5)) as usize);
        for ty in oy..=(y1 + 2) {
            for tx in ox..=(x1 + 2) {
                v.push(self.infer_ground(tx, ty));
            }
        }
        self.grounds = (ox, oy, w, v);
    }

    fn infer_ground(&self, tx: i32, ty: i32) -> Option<usize> {
        self.field.ground_under(self.content, tx, ty)
    }

    fn ground(&self, tx: i32, ty: i32) -> Option<usize> {
        let (ox, oy, w, v) = &self.grounds;
        let (dx, dy) = (tx - ox, ty - oy);
        if dx >= 0
            && dy >= 0
            && dx < *w
            && let Some(g) = v.get((dy * w + dx) as usize)
        {
            return *g;
        }
        self.infer_ground(tx, ty)
    }

    /// The frame of a sprite standing on tile (`tx`, `ty`): by its `[anim]` table, or else
    /// animation frames (`f…`) by time and other frames as variants by place.
    fn pick<'s>(&self, sp: &'s Sprite, tx: i32, ty: i32) -> &'s crate::render::sprite::Frame {
        self.frame_of(sp, self.content.anims.get(&sp.name), tx, ty)
    }

    fn frame_of<'s>(
        &self,
        sp: &'s Sprite,
        anim: Option<&Anim>,
        tx: i32,
        ty: i32,
    ) -> &'s crate::render::sprite::Frame {
        if let Some(a) = anim {
            if a.wind && !self.field.wind {
                return &sp.frames[a.still()];
            }
            let place = || mix(tx as i64, ty as i64, 41);
            return &sp.frames[a.frame(self.frame, self.night, place)];
        }
        let n = sp.frames.len();
        if n == 1 {
            return &sp.frames[0];
        }
        if sp.frames[0].name.starts_with('f') {
            // Slow and gentle: each frame holds for half a second.
            return &sp.frames[(self.frame / 15) as usize % n];
        }
        &sp.frames[mix(tx as i64, ty as i64, 11) as usize % n]
    }

    fn texel(&self, idx: usize, tx: i32, ty: i32, wx: i32, wy: i32) -> Rgb {
        let k = self.kind(idx);
        let Some(sp) = k.sprite else {
            return INK;
        };
        let f = self.frame_of(sp, k.anim, tx, ty);
        let x = wx.rem_euclid(sp.width as i32) as usize;
        let y = wy.rem_euclid(sp.height as i32) as usize;
        f.pixels[y * sp.width + x]
            .map(|i| self.palette.colors[i as usize])
            .unwrap_or(INK)
    }

    /// The colour of the ground at a world pixel.
    pub fn ground_px(&self, wx: i32, wy: i32) -> Rgb {
        let (tx, ty) = (wx.div_euclid(TILE), wy.div_euclid(TILE));
        let Some(own) = self.ground(tx, ty) else {
            return INK;
        };
        if !self.kind(own).def.blend {
            return self.texel(own, tx, ty, wx, wy);
        }
        // The four tile centres around this pixel, weighted by closeness.
        let (gx, gy) = (wx - TILE / 2, wy - TILE / 2);
        let (cx, cy) = (gx.div_euclid(TILE), gy.div_euclid(TILE));
        let fx = (gx.rem_euclid(TILE) as f32 + 0.5) / TILE as f32;
        let fy = (gy.rem_euclid(TILE) as f32 + 0.5) / TILE as f32;
        let corners = [
            (cx, cy, (1.0 - fx) * (1.0 - fy)),
            (cx + 1, cy, fx * (1.0 - fy)),
            (cx, cy + 1, (1.0 - fx) * fy),
            (cx + 1, cy + 1, fx * fy),
        ];
        let own_t = self.kind(own).terrain;
        // (terrain, weight, a tile of that terrain)
        let mut groups: [(usize, f32, usize); 4] = [(usize::MAX, 0.0, 0); 4];
        let mut n = 0;
        for (x, y, w) in corners {
            let t = self
                .ground(x, y)
                .filter(|t| self.kind(*t).def.blend)
                .unwrap_or(own);
            let terr = self.kind(t).terrain;
            match groups[..n].iter_mut().find(|g| g.0 == terr) {
                Some(g) => g.1 += w,
                None => {
                    groups[n] = (terr, w, if terr == own_t { own } else { t });
                    n += 1;
                }
            }
        }
        if n == 1 {
            return self.texel(own, tx, ty, wx, wy);
        }
        let groups = &mut groups[..n];
        groups.sort_by_key(|g| std::cmp::Reverse(self.kind(g.2).def.priority));
        let nz = noise(wx, wy) * 0.2;
        for g in &groups[..n - 1] {
            let v = g.1 + nz;
            if v > 0.5 {
                if v < 0.58
                    && let Some(e) = self.kind(g.2).edge
                {
                    return e;
                }
                return self.texel(g.2, tx, ty, wx, wy);
            }
        }
        let low = groups[n - 1];
        let mut col = self.texel(low.2, tx, ty, wx, wy);
        if self.kind(low.2).def.water {
            // Foam laps at the shore, coming and going.
            let near = groups[..n - 1]
                .iter()
                .map(|g| g.1 + nz)
                .fold(0.0f32, f32::max);
            let t = self.frame as f32 * 0.08 + wx as f32 * 0.3 + wy as f32 * 0.17;
            let band = 0.11 + 0.04 * t.sin();
            let pal = self.palette;
            if near > 0.5 - band * 0.45 {
                col = pal.named("cream");
            } else if near > 0.5 - band {
                col = pal.named("ice");
            }
        }
        col
    }

    /// Ground for the whole canvas, a quarter of a tile at a time. Each pixel of a quarter
    /// mixes the same four tile centres (see `ground_px`): when they all blend as the tile's
    /// own terrain, or the tile does not blend at all, every pixel of the quarter is the
    /// tile's own texture, and its frame is picked once and copied. Only quarters at a border
    /// between terrains go pixel by pixel. The picture is the same as `ground_px` everywhere.
    pub fn paint_ground(&self, c: &mut Canvas, cam_x: i32, cam_y: i32) {
        const HALF: i32 = TILE / 2;
        let (w, h) = (c.width as i32, c.height as i32);
        let (qx0, qy0) = (cam_x.div_euclid(HALF), cam_y.div_euclid(HALF));
        let (qx1, qy1) = (
            (cam_x + w - 1).div_euclid(HALF),
            (cam_y + h - 1).div_euclid(HALF),
        );
        for qy in qy0..=qy1 {
            let y0 = (qy * HALF - cam_y).max(0);
            let y1 = (qy * HALF + HALF - cam_y).min(h);
            let ty = qy.div_euclid(2);
            // The row of tile centres above this quarter's pixels.
            let cy = ty - 1 + qy.rem_euclid(2);
            for qx in qx0..=qx1 {
                let x0 = (qx * HALF - cam_x).max(0);
                let x1 = (qx * HALF + HALF - cam_x).min(w);
                let tx = qx.div_euclid(2);
                let cx = tx - 1 + qx.rem_euclid(2);
                match self.plain_quarter(tx, ty, cx, cy) {
                    Some((idx, sp)) => {
                        let f = self.frame_of(sp, self.kind(idx).anim, tx, ty);
                        let (sw, sh) = (sp.width as i32, sp.height as i32);
                        for y in y0..y1 {
                            let row = (y + cam_y).rem_euclid(sh) * sw;
                            for x in x0..x1 {
                                let i = (row + (x + cam_x).rem_euclid(sw)) as usize;
                                let col = f.pixels[i]
                                    .map(|i| self.palette.colors[i as usize])
                                    .unwrap_or(INK);
                                c.set(x, y, col);
                            }
                        }
                    }
                    None => {
                        let rows = (x0, x1, y0, y1);
                        if !self.paint_mixed_quarter(c, (tx, ty), (cx, cy), rows, (cam_x, cam_y)) {
                            for y in y0..y1 {
                                for x in x0..x1 {
                                    c.set(x, y, self.ground_px(x + cam_x, y + cam_y));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// A quarter of tile `t` at a border between terrains, whose pixels all mix the tile
    /// centres from `corner` to `corner + (1, 1)`: what `ground_px` does for each pixel, with
    /// everything that is the same across the quarter worked out once. The canvas pixels
    /// `x0..x1` by `y0..y1` are painted; false, painting nothing, when the tile is not one this
    /// handles (no ground, or ground that does not blend).
    fn paint_mixed_quarter(
        &self,
        c: &mut Canvas,
        (tx, ty): (i32, i32),
        (cx, cy): (i32, i32),
        (x0, x1, y0, y1): (i32, i32, i32, i32),
        (cam_x, cam_y): (i32, i32),
    ) -> bool {
        let Some(own) = self.ground(tx, ty) else {
            return false;
        };
        if !self.kind(own).def.blend {
            return false;
        }
        let own_t = self.kind(own).terrain;
        // The groups of terrain among the four corners, in the order `ground_px` makes them,
        // and which group each corner adds its weight to.
        let corners = [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)];
        let mut groups: [(usize, usize); 4] = [(usize::MAX, 0); 4];
        let mut of = [0usize; 4];
        let mut n = 0;
        for (i, (x, y)) in corners.into_iter().enumerate() {
            let t = self
                .ground(x, y)
                .filter(|t| self.kind(*t).def.blend)
                .unwrap_or(own);
            let terr = self.kind(t).terrain;
            match groups[..n].iter().position(|g| g.0 == terr) {
                Some(k) => of[i] = k,
                None => {
                    groups[n] = (terr, if terr == own_t { own } else { t });
                    of[i] = n;
                    n += 1;
                }
            }
        }
        // Highest priority first, ties in the order met, as `ground_px` sorts them.
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&k| std::cmp::Reverse(self.kind(groups[k].1).def.priority));
        let looks: Vec<_> = order
            .iter()
            .map(|&k| {
                let idx = groups[k].1;
                let kind = self.kind(idx);
                let tex = kind
                    .sprite
                    .map(|sp| (sp, self.frame_of(sp, kind.anim, tx, ty)));
                (tex, kind.edge, kind.def.water)
            })
            .collect();
        let texel = |g: usize, wx: i32, wy: i32| match looks[g].0 {
            Some((sp, f)) => {
                let x = wx.rem_euclid(sp.width as i32) as usize;
                let y = wy.rem_euclid(sp.height as i32) as usize;
                f.pixels[y * sp.width + x]
                    .map(|i| self.palette.colors[i as usize])
                    .unwrap_or(INK)
            }
            None => INK,
        };
        // Where each corner's weight goes once sorted.
        let mut slot = [0usize; 4];
        for (i, s) in slot.iter_mut().enumerate() {
            *s = order.iter().position(|&k| k == of[i]).unwrap_or(0);
        }
        for y in y0..y1 {
            let wy = y + cam_y;
            let fy = ((wy - TILE / 2).rem_euclid(TILE) as f32 + 0.5) / TILE as f32;
            for x in x0..x1 {
                let wx = x + cam_x;
                let fx = ((wx - TILE / 2).rem_euclid(TILE) as f32 + 0.5) / TILE as f32;
                let ws = [
                    (1.0 - fx) * (1.0 - fy),
                    fx * (1.0 - fy),
                    (1.0 - fx) * fy,
                    fx * fy,
                ];
                // Each group's weight, summed in the corners' order as `ground_px` sums it.
                let mut wsum = [0.0f32; 4];
                let mut seen = [false; 4];
                for i in 0..4 {
                    let g = slot[i];
                    if seen[g] {
                        wsum[g] += ws[i];
                    } else {
                        wsum[g] = ws[i];
                        seen[g] = true;
                    }
                }
                let col = if n == 1 {
                    texel(0, wx, wy)
                } else {
                    let nz = noise(wx, wy) * 0.2;
                    let mut col = None;
                    for (g, look) in looks.iter().enumerate().take(n - 1) {
                        let v = wsum[g] + nz;
                        if v > 0.5 {
                            col = Some(match look.1 {
                                Some(e) if v < 0.58 => e,
                                _ => texel(g, wx, wy),
                            });
                            break;
                        }
                    }
                    col.unwrap_or_else(|| {
                        let low = n - 1;
                        let mut col = texel(low, wx, wy);
                        if looks[low].2 {
                            let near = (0..low).map(|g| wsum[g] + nz).fold(0.0f32, f32::max);
                            let t = self.frame as f32 * 0.08 + wx as f32 * 0.3 + wy as f32 * 0.17;
                            let band = 0.11 + 0.04 * t.sin();
                            let pal = self.palette;
                            if near > 0.5 - band * 0.45 {
                                col = pal.named("cream");
                            } else if near > 0.5 - band {
                                col = pal.named("ice");
                            }
                        }
                        col
                    })
                };
                c.set(x, y, col);
            }
        }
        true
    }

    /// The ground tile at (`tx`, `ty`) and its sprite when a quarter of it whose pixels mix
    /// the tile centres (`cx`..=`cx + 1`, `cy`..=`cy + 1`) is simply the tile's texture: the
    /// tile does not blend, or those four blend as its own terrain.
    fn plain_quarter(&self, tx: i32, ty: i32, cx: i32, cy: i32) -> Option<(usize, &'a Sprite)> {
        let own = self.ground(tx, ty)?;
        let k = self.kind(own);
        let sp = k.sprite?;
        if k.def.blend {
            for (x, y) in [(cx, cy), (cx + 1, cy), (cx, cy + 1), (cx + 1, cy + 1)] {
                let t = self
                    .ground(x, y)
                    .filter(|t| self.kind(*t).def.blend)
                    .unwrap_or(own);
                if self.kind(t).terrain != k.terrain {
                    return None;
                }
            }
        }
        Some((own, sp))
    }

    /// Small details on ground tiles away from any border.
    pub fn paint_decals(&self, c: &mut Canvas, cam_x: i32, cam_y: i32, win: (i32, i32, i32, i32)) {
        let (x0, y0, x1, y1) = win;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                if k.def.layer != Layer::Ground || k.def.decals.is_empty() {
                    continue;
                }
                let same = [(0, -1), (1, 0), (0, 1), (-1, 0)].iter().all(|(dx, dy)| {
                    self.ground(tx + dx, ty + dy)
                        .is_some_and(|g| self.kind(g).terrain == k.terrain)
                });
                if !same {
                    continue;
                }
                let mut placed = 0;
                for (i, (name, chance)) in k.def.decals.iter().enumerate() {
                    if placed == 2 {
                        break;
                    }
                    let h = mix(tx as i64, ty as i64, 100 + i as u64);
                    if unit(h) >= *chance {
                        continue;
                    }
                    let Some(sp) = self.art.sprite(name) else {
                        continue;
                    };
                    let room_x = (TILE - sp.width as i32).max(1);
                    let room_y = (TILE - sp.height as i32).max(1);
                    let ox = (h >> 8) as i32 % room_x;
                    let oy = (h >> 16) as i32 % room_y;
                    c.draw(
                        self.palette,
                        sp,
                        "base",
                        tx * TILE + ox - cam_x,
                        ty * TILE + oy - cam_y,
                        DrawOpts::default(),
                    );
                    placed += 1;
                }
            }
        }
    }

    fn structure(&self, tx: i32, ty: i32) -> Option<(Autotile, usize)> {
        let i = self.tile(tx, ty)?;
        let d = self.kind(i).def;
        (d.layer == Layer::Structure)
            .then_some(d.autotile)
            .flatten()
            .map(|a| (a, i))
    }

    fn wallish(&self, tx: i32, ty: i32) -> bool {
        matches!(
            self.structure(tx, ty),
            Some((Autotile::Wall | Autotile::Overlay, _))
        )
    }

    /// The wall sprite an overlay sits on: the nearest wall to its left or right.
    fn wall_under(&self, tx: i32, ty: i32) -> Option<usize> {
        for d in 1..=4 {
            for x in [tx - d, tx + d] {
                if let Some((Autotile::Wall, i)) = self.structure(x, ty) {
                    return Some(i);
                }
            }
        }
        None
    }

    /// The sprite of a tile at a place: its own, or one of its alternatives.
    fn sprite_name<'d>(&self, d: &'d TileDef, tx: i32, ty: i32) -> &'d str {
        if d.alt.is_empty() {
            return &d.sprite;
        }
        let all = d.alt.len() + 1;
        match (mix(tx as i64, ty as i64, 31) % all as u64) as usize {
            0 => &d.sprite,
            i => &d.alt[i - 1],
        }
    }

    /// Bridges and docks, after the ground and before anything that stands on them.
    pub fn paint_floor(&self, c: &mut Canvas, cam_x: i32, cam_y: i32, win: (i32, i32, i32, i32)) {
        let (x0, y0, x1, y1) = win;
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let d = self.kind(idx).def;
                if d.layer != Layer::Floor {
                    continue;
                }
                if let Some(sp) = self.art.sprite(self.sprite_name(d, tx, ty)) {
                    let frame = &self.pick(sp, tx, ty).name;
                    self.draw_named(c, sp, frame, tx * TILE - cam_x, ty * TILE - cam_y);
                }
            }
        }
    }

    fn draw_named(&self, c: &mut Canvas, sp: &Sprite, frame: &str, x: i32, y: i32) {
        c.draw(self.palette, sp, frame, x, y, DrawOpts::default());
    }

    /// Roofs, walls with their doors and windows, fences, and the shadows of buildings.
    pub fn paint_structures(
        &self,
        c: &mut Canvas,
        cam_x: i32,
        cam_y: i32,
        win: (i32, i32, i32, i32),
    ) {
        let (x0, y0, x1, y1) = win;
        // Shadows first, on the ground beside and below buildings (light from the top left):
        // walls in tiles, and whole buildings that ask for it (`wall_shadow`). They all go in
        // one mask, so a pixel in two shadows is darkened once.
        let mut mask = vec![false; c.width * c.height];
        let mut shade = |x: i32, y: i32| {
            if x >= 0 && y >= 0 && (x as usize) < c.width && (y as usize) < c.height {
                mask[y as usize * c.width + x as usize] = true;
            }
        };
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                if self.layer(tx, ty) == Some(Layer::Structure) {
                    continue;
                }
                let px = tx * TILE - cam_x;
                let py = ty * TILE - cam_y;
                let left = matches!(
                    self.structure(tx - 1, ty),
                    Some((Autotile::Roof | Autotile::Wall | Autotile::Overlay, _))
                );
                let above = self.wallish(tx, ty - 1);
                if !left && !above {
                    continue;
                }
                for dy in 0..TILE {
                    for dx in 0..TILE {
                        if (left && dx < 4 - dy / 8) || (above && dy < 3) {
                            shade(px + dx, py + dy);
                        }
                    }
                }
            }
        }
        self.building_shadows(win, cam_x, cam_y, &mut shade);
        for (i, _) in mask.iter().enumerate().filter(|(_, m)| **m) {
            let (x, y) = ((i % c.width) as i32, (i / c.width) as i32);
            let cell = ((x + cam_x).div_euclid(TILE), (y + cam_y).div_euclid(TILE));
            if self.layer(cell.0, cell.1) != Some(Layer::Structure) {
                let col = c.get(x as usize, y as usize).lerp(INK, 0.35);
                c.set(x, y, col);
            }
        }
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let Some((auto, idx)) = self.structure(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                let Some(sp) = k.sprite else {
                    continue;
                };
                let (px, py) = (tx * TILE - cam_x, ty * TILE - cam_y);
                match auto {
                    // Roofs stand in front of people: see `roofs`.
                    Autotile::Roof => {}
                    Autotile::Wall => {
                        let frame = match (self.wallish(tx - 1, ty), self.wallish(tx + 1, ty)) {
                            (false, _) => "l",
                            (true, false) => "r",
                            _ => "c",
                        };
                        self.draw_named(c, sp, frame, px, py);
                    }
                    Autotile::Overlay => {
                        if let Some(w) = self.wall_under(tx, ty)
                            && let Some(ws) = self.kind(w).sprite
                        {
                            self.draw_named(c, ws, "c", px, py);
                        }
                        // Anchored at the bottom: a hearth's chimney breast rises above it.
                        let f = self.pick(sp, tx, ty).name.clone();
                        let pal = if k.def.glow.is_some() {
                            self.lit
                        } else {
                            self.palette
                        };
                        let y = py + TILE - sp.height as i32;
                        c.draw(pal, sp, &f, px, y, DrawOpts::default());
                    }
                    Autotile::Fence => {
                        let fence = |x: i32, y: i32| {
                            matches!(self.structure(x, y), Some((Autotile::Fence, _)))
                        };
                        for (dir, dx, dy) in [("n", 0, -1), ("w", -1, 0), ("e", 1, 0), ("s", 0, 1)]
                        {
                            if fence(tx + dx, ty + dy) {
                                self.draw_named(c, sp, dir, px, py);
                            }
                        }
                        self.draw_named(c, sp, "post", px, py);
                    }
                }
            }
        }
    }

    /// Roof tiles and their chimneys, as items to sort with people. A roof stands at the
    /// bottom of its building (the row below the lowest wall), so anyone north of the walls
    /// is behind it and anyone in front of the house is drawn over it.
    pub fn roofs(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        let (x0, y0, x1, y1) = win;
        let mut out = Vec::new();
        for ty in y0..=(y1 + 1) {
            for tx in x0..=x1 {
                let Some((Autotile::Roof, idx)) = self.structure(tx, ty) else {
                    continue;
                };
                let k = self.kind(idx);
                let Some(sp) = k.sprite else {
                    continue;
                };
                let same = |x: i32, y: i32| {
                    self.tile(x, y)
                        .is_some_and(|i| self.kind(i).def.sprite == k.def.sprite)
                };
                let (l, r, u) = (same(tx - 1, ty), same(tx + 1, ty), same(tx, ty - 1));
                let col = match (l, r) {
                    (false, _) => "l",
                    (true, false) => "r",
                    _ => "c",
                };
                let frame = if k.def.eave {
                    format!("b{col}").replace("bc", "b")
                } else if !u {
                    format!("t{col}").replace("tc", "t")
                } else {
                    col.to_string()
                };
                let mut base = ty + 1;
                while matches!(
                    self.structure(tx, base),
                    Some((Autotile::Roof | Autotile::Wall | Autotile::Overlay, _))
                ) {
                    base += 1;
                }
                let feet = base * TILE;
                out.push(Item {
                    feet,
                    x: tx * TILE,
                    y: ty * TILE,
                    sprite: sp.name.clone(),
                    frame,
                    recolor: Vec::new(),
                    shadow: None,
                    scenery: true,
                    lit: false,
                });
                // A chimney near the right end of each roof's top row: the one the roof names.
                if let Some(ch) = k.def.chimney.as_deref().and_then(|c| self.art.sprite(c))
                    && !u
                    && !k.def.eave
                    && l
                    && r
                    && !same(tx + 2, ty)
                {
                    out.push(Item {
                        feet,
                        x: tx * TILE,
                        y: ty * TILE - (ch.height as i32 - TILE / 2),
                        sprite: ch.name.clone(),
                        frame: "base".into(),
                        recolor: Vec::new(),
                        shadow: None,
                        scenery: true,
                        lit: false,
                    });
                }
            }
        }
        out
    }

    /// How far from a window, in tiles, an object can stand and still reach into it: rows
    /// below and columns to each side, from the largest object sprite.
    fn reach(&self) -> (i32, i32) {
        let (w, h) = self.content.object_size;
        let tile = TILE as usize;
        let below = (h.div_ceil(tile) as i32).max(3);
        let side = ((w / 2 + 2).div_ceil(tile) as i32).max(2);
        (below, side)
    }

    /// What stands on a cell: an object, a wood's tree, or a wood's low bushes, each with its
    /// sprite and where it stands (see `stand`), the one behind first.
    fn placed(&self, def: &'a TileDef, tx: i32, ty: i32) -> Vec<(&'a str, &'a Sprite, (i32, i32))> {
        let sprite = |name: &'a str| self.art.sprite(name).map(|sp| (name, sp));
        match &def.forest {
            Some(f) => {
                if let Some(&(front, back)) = self.field.bushes.get(&(tx, ty)) {
                    return self.bushes(f, tx, ty, front, back);
                }
                if f.trees.is_empty() {
                    return Vec::new();
                }
                let name = f.trees[mix(tx as i64, ty as i64, 83) as usize % f.trees.len()].as_str();
                sprite(name)
                    .map(|(n, sp)| (n, sp, self.stand_in_wood(f, tx, ty)))
                    .into_iter()
                    .collect()
            }
            None if def.layer == Layer::Object => sprite(self.sprite_name(def, tx, ty))
                .map(|(n, sp)| (n, sp, self.stand(def, tx, ty)))
                .into_iter()
                .collect(),
            None => Vec::new(),
        }
    }

    /// A wood cell's low bushes (`Low`): the one in front placed like a tree, on alternate
    /// columns a little up or down, but never reaching out of the cell's top, and the one
    /// behind moved from it.
    fn bushes(
        &self,
        f: &'a Forest,
        tx: i32,
        ty: i32,
        front: usize,
        back: Option<usize>,
    ) -> Vec<(&'a str, &'a Sprite, (i32, i32))> {
        let Some(low) = &f.low else {
            return Vec::new();
        };
        let get = |i: usize| {
            self.art
                .sprite(&low.bushes[i])
                .map(|sp| (low.bushes[i].as_str(), sp))
        };
        let Some((name, sp)) = get(front) else {
            return Vec::new();
        };
        let behind = back
            .zip(low.behind.as_ref())
            .and_then(|(i, b)| Some((get(i)?, b.offset)));
        // The highest the feet may stand so that neither bush pokes out above the cell.
        let top = ty * TILE;
        let mut highest = top + sp.height as i32;
        if let Some(((_, bsp), (_, dy))) = behind {
            highest = highest.max(top + bsp.height as i32 - dy);
        }
        // As high in the cell as they go, and on odd columns `stagger` lower, so a row of them
        // zigzags instead of lining up.
        let (mid, _) = self.stand_in_wood(f, tx, ty);
        let feet = highest
            + if tx.rem_euclid(2) == 1 {
                low.stagger
            } else {
                0
            };
        let mut out = Vec::new();
        if let Some(((bname, bsp), (dx, dy))) = behind {
            out.push((bname, bsp, (mid + dx, feet + dy)));
        }
        out.push((name, sp, (mid, feet)));
        out
    }

    /// Where a wood's tree stands: on the middle of its cell's bottom edge, moved right on
    /// odd rows and strayed by its place, less upward on the wood's north edge.
    fn stand_in_wood(&self, f: &Forest, tx: i32, ty: i32) -> (i32, i32) {
        let h = mix(tx as i64, ty as i64, 89);
        let pick = |v: u64, lo: i32, hi: i32| lo + (v % (hi - lo + 1).max(1) as u64) as i32;
        let jx = pick(h >> 8, -f.jitter.0, f.jitter.0);
        let north = self
            .tile(tx, ty - 1)
            .is_some_and(|n| self.kind(n).def.forest.is_none());
        let (lo, hi) = match f.north_edge {
            Some(e) if north => e,
            _ => (-f.jitter.1, f.jitter.1),
        };
        let jy = pick(h >> 24, lo, hi);
        let shift = if ty.rem_euclid(2) == 1 { f.shift } else { 0 };
        (tx * TILE + TILE / 2 + shift + jx, ty * TILE + TILE + jy)
    }

    /// Where an object's sprite stands, in world pixels: the middle of its bottom edge and
    /// the bottom edge itself, on its tile give or take its jitter.
    fn stand(&self, d: &TileDef, tx: i32, ty: i32) -> (i32, i32) {
        let (jx, jy) = if d.jitter {
            let h = mix(tx as i64, ty as i64, 31);
            ((h >> 8) as i32 % 5 - 2, (h >> 16) as i32 % 3 - 1)
        } else {
            (0, 0)
        };
        (tx * TILE + TILE / 2 + jx, ty * TILE + TILE + jy)
    }

    /// The shadows of the buildings with `wall_shadow` that can reach the window: each one's
    /// sprite, as it is drawn, moved by `building_shadow`. `shade` takes the canvas pixels in
    /// shadow, the ones the sprite covers included (the sprite is drawn over them later).
    /// A shadow does not fall on water (tiles with `water`): the sea beside a tall lighthouse
    /// stays its own colour, by day and at night.
    fn building_shadows(
        &self,
        win: (i32, i32, i32, i32),
        cam_x: i32,
        cam_y: i32,
        shade: &mut impl FnMut(i32, i32),
    ) {
        if !self.kinds.iter().any(|k| k.def.wall_shadow) {
            return;
        }
        let (x0, y0, x1, y1) = win;
        let (below, side) = self.reach();
        for ty in (y0 - 1)..=(y1 + below) {
            for tx in (x0 - 1 - side)..=(x1 + side) {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let d = self.kind(idx).def;
                if !d.wall_shadow || d.layer != Layer::Object {
                    continue;
                }
                let Some(sp) = self.art.sprite(self.sprite_name(d, tx, ty)) else {
                    continue;
                };
                let frame = self.pick(sp, tx, ty);
                let (mid, feet) = self.stand(d, tx, ty);
                let (sx, sy) = building_shadow(self.field.kind, sp.height);
                let left = mid - sp.width as i32 / 2 - cam_x + sx;
                let top = feet - sp.height as i32 - cam_y + sy;
                for y in 0..sp.height {
                    for x in 0..sp.width {
                        let (px, py) = (left + x as i32, top + y as i32);
                        let cell = ((px + cam_x).div_euclid(TILE), (py + cam_y).div_euclid(TILE));
                        if sp.pixel(frame, x, y).is_some() && !self.water(cell.0, cell.1) {
                            shade(px, py);
                        }
                    }
                }
            }
        }
    }

    /// Objects that show in a window, with where they stand, ready to be sorted with people.
    /// One whose sprite and shadow lie wholly outside the window's tiles is left out, wherever
    /// its own tile is.
    /// The animals walking about, in view: on the bottom edge of their cell and centred, a
    /// step or a flight on its way, turned to the party while they react, and otherwise as
    /// they would stand still.
    pub fn animals(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        let (x0, y0, x1, y1) = win;
        let mut out = Vec::new();
        for a in &self.field.animals {
            if a.x < x0 - 2 || a.x > x1 + 2 || a.y < y0 - 1 || a.y > y1 + 3 {
                continue;
            }
            let d = self.kind(a.tile).def;
            let name = self.sprite_name(d, a.start.0, a.start.1);
            let Some(sp) = self.art.sprite(name) else {
                continue;
            };
            let (mut px, mut py) = (a.x * TILE, a.y * TILE);
            let mut lift = 0;
            let idle = || self.pick(sp, a.start.0, a.start.1).name.clone();
            let has = |f: &str| sp.frame(f).is_some();
            let frame = if let Some((from, left)) = a.flight {
                let k = left as i32;
                let total = crate::field::FLIGHT_FRAMES as i32;
                px += (from.0 - a.x) * TILE * k / total;
                py += (from.1 - a.y) * TILE * k / total;
                lift = 4 * 10 * k * (total - k) / (total * total);
                format!("fly_{}", (self.frame / 4) % 2)
            } else if a.step_anim > 0 {
                let (dx, dy) = a.facing.delta();
                let k = a.step_anim as i32 * TILE / a.step_frames.max(1) as i32;
                px -= dx * k;
                py -= dy * k;
                let half = u32::from(a.step_anim * 2 <= a.step_frames);
                format!("walk_{}_{half}", a.facing.name())
            } else if a.react > 0 {
                let k = (crate::field::REACT_FRAMES - a.react) * 3 / crate::field::REACT_FRAMES;
                format!("react_{}", k.min(2))
            } else {
                idle()
            };
            let frame = if has(&frame) { frame } else { idle() };
            let (mid, feet) = (px + TILE / 2, py + TILE);
            let w = sp
                .bounds(sp.frame(&frame).unwrap_or(&sp.frames[0]))
                .map(|b| b.2 as i32)
                .unwrap_or(12);
            out.push(Item {
                feet,
                x: mid - sp.width as i32 / 2,
                y: feet - sp.height as i32 - lift,
                sprite: name.to_string(),
                frame,
                recolor: Vec::new(),
                shadow: Some((mid, feet - 2, (w * 2 / 5).clamp(4, 12))),
                scenery: true,
                lit: false,
            });
        }
        out
    }

    /// What stands in the window: objects, and the trees of woods.
    pub fn objects(&self, win: (i32, i32, i32, i32)) -> Vec<Item> {
        self.items(self.standing(win))
    }

    /// The same, split: the woods' trees (and whatever stands in a wood instead of a tree),
    /// then everything else. To check what the woods hide.
    pub fn woods_and_objects(&self, win: (i32, i32, i32, i32)) -> (Vec<Item>, Vec<Item>) {
        let (woods, rest) = self
            .standing(win)
            .into_iter()
            .partition(|o| o.def.forest.is_some());
        (self.items(woods), self.items(rest))
    }

    fn items(&self, standing: Vec<Standing<'a>>) -> Vec<Item> {
        standing
            .into_iter()
            .map(|o| Item {
                feet: o.feet,
                x: o.x,
                y: o.y,
                sprite: o.name.to_string(),
                frame: self.pick(o.sprite, o.tx, o.ty).name.clone(),
                recolor: Vec::new(),
                shadow: o.def.shadow.unwrap_or(!o.def.walk).then(|| {
                    let w = o
                        .sprite
                        .bounds(self.pick(o.sprite, o.tx, o.ty))
                        .map(|b| b.2 as i32)
                        .unwrap_or(12);
                    (o.mid, o.feet - 2, (w * 2 / 5).clamp(4, 12))
                }),
                scenery: true,
                lit: o.def.glow.is_some(),
            })
            .collect()
    }

    /// The objects whose sprite, or the shadow at its feet, reaches into the window.
    fn standing(&self, win: (i32, i32, i32, i32)) -> Vec<Standing<'a>> {
        let (x0, y0, x1, y1) = win;
        let (left, top, right, bottom) = (x0 * TILE, y0 * TILE, (x1 + 1) * TILE, (y1 + 1) * TILE);
        let mut out = Vec::new();
        // Tall objects reach into view from below and wide ones from the sides: an object's
        // sprite stands on its tile's bottom edge, centred on it give or take its jitter, so
        // look as far out as the largest object sprite can reach.
        let (below, side) = self.reach();
        for ty in (y0 - 1)..=(y1 + below) {
            for tx in (x0 - side)..=(x1 + side) {
                let Some(idx) = self.tile(tx, ty) else {
                    continue;
                };
                let def = self.kind(idx).def;
                for (name, sprite, (mid, feet)) in self.placed(def, tx, ty) {
                    let (x, y) = (mid - sprite.width as i32 / 2, feet - sprite.height as i32);
                    // The sprite, and the shadow at its feet (at most 12 pixels to each side and
                    // 3 above and below `feet - 2`).
                    let (lo_x, hi_x) = (x.min(mid - 12), (x + sprite.width as i32).max(mid + 13));
                    let (lo_y, hi_y) = (y.min(feet - 5), feet + 2);
                    if hi_x <= left || lo_x >= right || hi_y <= top || lo_y >= bottom {
                        continue;
                    }
                    out.push(Standing {
                        tx,
                        ty,
                        def,
                        name,
                        sprite,
                        mid,
                        feet,
                        x,
                        y,
                    });
                }
            }
        }
        out
    }

    /// Leaves blown off the trees in view (tiles with `leaves`), on maps with wind. Now and
    /// then a tree lets one go from a point in its crown; it drifts slowly down and away with
    /// the wind, turning, and is gone. When, where and from which tree come only from places
    /// and the frame counter, so a moment always looks the same.
    ///
    /// The map is cut into blocks of `LEAF_BLOCK` tiles, and each block has at most one leaf
    /// in the air at a time, from one of its trees. A screen at the usual zoom touches at most
    /// four blocks, so no more than `LEAVES` leaves fly on it. Nothing depends on what is in
    /// view: a leaf never appears or vanishes in mid-air, even as the view moves.
    pub fn leaves(&self, win: (i32, i32, i32, i32)) -> Vec<Leaf> {
        if !self.field.wind {
            return Vec::new();
        }
        // Trees out of view to the left and above can blow a leaf into it.
        let (rx, ry) = LEAF_REACH;
        let standing = self.standing((win.0 - rx, win.1 - ry, win.2 + 1, win.3 + 1));
        let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
            standing.iter().map(|o| o.tx).min(),
            standing.iter().map(|o| o.tx).max(),
            standing.iter().map(|o| o.ty).min(),
            standing.iter().map(|o| o.ty).max(),
        ) else {
            return Vec::new();
        };
        let (bw, bh) = LEAF_BLOCK;
        let mut out = Vec::new();
        for by in y0.div_euclid(bh)..=y1.div_euclid(bh) {
            for bx in x0.div_euclid(bw)..=x1.div_euclid(bw) {
                let Some((tree, age)) = self.block_leaf(bx, by) else {
                    continue;
                };
                let Some(o) = standing.iter().find(|o| (o.tx, o.ty) == tree) else {
                    continue;
                };
                let Some((leaf, sp)) = o
                    .def
                    .leaves
                    .as_deref()
                    .and_then(|n| Some((n, self.art.sprite(n)?)))
                else {
                    continue;
                };
                let h = mix(o.tx as i64, o.ty as i64, 67);
                // From the middle half of the crown's width and its top half.
                let (w, ht) = (o.sprite.width as i32, o.sprite.height as i32);
                let from_x = o.x + w / 4 + ((h >> 4) % (w as u64 / 2).max(1)) as i32;
                let from_y = o.y + ((h >> 12) % (ht as u64 / 2).max(1)) as i32;
                let (a, turn) = (age as f32, (h % 628) as f32 / 100.0);
                let dx = a * 0.38 + 3.0 * (a * 0.07 + turn).sin();
                let dy = a * 0.16 + 2.0 * (a * 0.11 + turn).sin();
                let frame = &sp.frames[(age / 8) as usize % sp.frames.len()];
                out.push(Leaf {
                    tree,
                    age,
                    item: Item {
                        // In front of everything.
                        feet: i32::MAX,
                        x: from_x + dx as i32 - sp.width as i32 / 2,
                        y: from_y + dy as i32 - sp.height as i32 / 2,
                        sprite: leaf.to_string(),
                        frame: frame.name.clone(),
                        recolor: Vec::new(),
                        shadow: None,
                        scenery: true,
                        lit: false,
                    },
                });
            }
        }
        out
    }

    /// The leaf in the air over block (`bx`, `by`), if there is one: the tree it left and
    /// how many frames ago. The block lets one go on a beat of its own: a lone tree about
    /// once a minute, more trees more often, but never a second before the first is gone.
    /// Which of its trees it comes from changes with every leaf.
    fn block_leaf(&self, bx: i32, by: i32) -> Option<((i32, i32), i64)> {
        let (bw, bh) = LEAF_BLOCK;
        let trees: Vec<(i32, i32)> = (by * bh..(by + 1) * bh)
            .flat_map(|y| (bx * bw..(bx + 1) * bw).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                self.tile(x, y).is_some_and(|i| {
                    let d = self.kind(i).def;
                    d.layer == Layer::Object && d.leaves.is_some()
                })
            })
            .collect();
        if trees.is_empty() {
            return None;
        }
        let every = (LEAF_EVERY / trees.len() as i64).max(2 * LEAF_LIFE);
        let frame = self.frame as i64;
        let t = frame.rem_euclid(every) + (mix(bx as i64, by as i64, 67) % every as u64) as i64;
        let age = t % every;
        if age >= LEAF_LIFE {
            return None;
        }
        // Which leaf of the block this is: counts up by one with each.
        let nth = frame.div_euclid(every) + t / every;
        let pick = mix(nth, ((bx as i64) << 32) | (by as i64 & 0xffff_ffff), 71);
        Some((trees[(pick % trees.len() as u64) as usize], age))
    }
}

/// A leaf in the air.
pub struct Leaf {
    /// The tile of the tree it left.
    pub tree: (i32, i32),
    /// Frames since it left.
    pub age: i64,
    /// Where it is and how it looks, drawn in front of everything.
    pub item: Item,
}

/// An object on the map, where its sprite stands.
struct Standing<'a> {
    tx: i32,
    ty: i32,
    def: &'a TileDef,
    name: &'a str,
    sprite: &'a Sprite,
    /// The middle of its bottom edge, and that edge, in world pixels.
    mid: i32,
    feet: i32,
    /// The top left of its sprite, in world pixels.
    x: i32,
    y: i32,
}

/// The most leaves in the air at once on a screen at the usual zoom: one for each of the
/// four blocks (`LEAF_BLOCK`) it can touch.
pub const LEAVES: usize = 4;
/// How long a leaf flies, in frames (30 a second).
pub const LEAF_LIFE: i64 = 210;
/// The blocks a map is cut into for its leaves, in tiles: as wide and tall as what a screen
/// at the usual zoom shows (twenty tiles by twelve, plus the objects reaching into it from
/// the sides and from below), so a screen touches at most two by two of them.
pub const LEAF_BLOCK: (i32, i32) = (24, 16);
/// How far a leaf drifts from its tree's sprite, in tiles to the right and down: at most
/// 83 pixels across and 38 down by the end of its flight (and 3 the other way as it turns, so
/// a tile more on the other sides).
const LEAF_REACH: (i32, i32) = (6, 3);
/// How often a block with a single tree lets a leaf go, in frames: about once a minute. A
/// block with more trees divides this among them.
const LEAF_EVERY: i64 = 1800;

/// Something standing on the map: an object, a chest or a person.
#[derive(Clone)]
pub struct Item {
    /// World y of the bottom of the sprite, for sorting.
    pub feet: i32,
    pub x: i32,
    pub y: i32,
    pub sprite: String,
    pub frame: String,
    pub recolor: Vec<(u8, u8)>,
    /// A soft oval shadow: centre x, centre y and half width, in world pixels.
    pub shadow: Option<(i32, i32, i32)>,
    /// Part of the map (from tiles.toml), drawn in the map's biome; people and chests are not.
    pub scenery: bool,
    /// Scenery that gives light: keeps its warm colours after dark.
    pub lit: bool,
}

/// The palettes items are drawn with.
#[derive(Clone, Copy)]
pub struct Palettes<'p> {
    /// Scenery: the map's biome, after dark its twilight or night colours.
    pub scene: &'p Palette,
    /// Scenery that gives light.
    pub lit: &'p Palette,
    /// People and chests.
    pub people: &'p Palette,
}

/// How much of `who` the items in front of it hide: the share of its opaque pixels under an
/// opaque pixel of an item in `front` that is drawn after it (its feet lower down).
pub fn hidden(art: &Art, who: &Item, front: &[Item]) -> f32 {
    let Some((sp, f)) = art
        .sprite(&who.sprite)
        .and_then(|sp| Some((sp, sp.frame(&who.frame)?)))
    else {
        return 0.0;
    };
    let (w, h) = (sp.width as i32, sp.height as i32);
    let covers: Vec<_> = front
        .iter()
        .filter(|o| o.feet > who.feet)
        .filter_map(|o| {
            let s = art.sprite(&o.sprite)?;
            let (ow, oh) = (s.width as i32, s.height as i32);
            let apart =
                o.x >= who.x + w || o.x + ow <= who.x || o.y >= who.y + h || o.y + oh <= who.y;
            (!apart).then_some((s, s.frame(&o.frame)?, o.x, o.y))
        })
        .collect();
    let (mut all, mut under) = (0, 0);
    for (i, px) in f.pixels.iter().enumerate() {
        if px.is_none() {
            continue;
        }
        all += 1;
        let (wx, wy) = (who.x + i as i32 % w, who.y + i as i32 / w);
        under += usize::from(covers.iter().any(|(s, fr, x, y)| {
            let (lx, ly) = (wx - x, wy - y);
            lx >= 0
                && ly >= 0
                && (lx as usize) < s.width
                && (ly as usize) < s.height
                && fr.pixels[ly as usize * s.width + lx as usize].is_some()
        }));
    }
    if all == 0 {
        0.0
    } else {
        under as f32 / all as f32
    }
}

/// The party seen through the trees: someone more than half hidden by what stands in front
/// of them shows again over it as a faint checker of their own colours, so the player never
/// loses them in a wood. Draw after `paint_items`, with the ones `hidden` picked out.
pub fn paint_ghosts(
    c: &mut Canvas,
    art: &Art,
    pals: Palettes,
    ghosts: &[Item],
    cam_x: i32,
    cam_y: i32,
) {
    for it in ghosts {
        if let Some(sp) = art.sprite(&it.sprite) {
            let opts = DrawOpts {
                recolor: (!it.recolor.is_empty()).then_some(&it.recolor[..]),
                dither: true,
                ..Default::default()
            };
            c.draw(pals.people, sp, &it.frame, it.x - cam_x, it.y - cam_y, opts);
        }
    }
}

/// More than this share of someone hidden by the trees in front, and they show through.
pub const GHOST_FROM: f32 = 0.5;

/// Draw shadows, then everything sorted so nearer things overlap farther ones. Scenery takes
/// the map's palettes, people and chests theirs.
pub fn paint_items(
    c: &mut Canvas,
    art: &Art,
    pals: Palettes,
    items: &mut [Item],
    cam_x: i32,
    cam_y: i32,
) {
    for it in items.iter() {
        if let Some((sx, sy, rx)) = it.shadow {
            let ry = 2.5f32;
            for dy in -3..=3 {
                for dx in -rx..=rx {
                    let e = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry).powi(2);
                    if e > 1.0 {
                        continue;
                    }
                    let (x, y) = (sx + dx - cam_x, sy + dy - cam_y);
                    if x >= 0 && y >= 0 && (x as usize) < c.width && (y as usize) < c.height {
                        let amt = if e > 0.6 { 0.2 } else { 0.35 };
                        let col = c.get(x as usize, y as usize).lerp(INK, amt);
                        c.set(x, y, col);
                    }
                }
            }
        }
    }
    items.sort_by_key(|it| it.feet);
    for it in items.iter() {
        if let Some(sp) = art.sprite(&it.sprite) {
            let opts = DrawOpts {
                recolor: (!it.recolor.is_empty()).then_some(&it.recolor[..]),
                ..Default::default()
            };
            c.draw(
                match (it.scenery, it.lit) {
                    (false, _) => pals.people,
                    (true, false) => pals.scene,
                    (true, true) => pals.lit,
                },
                sp,
                &it.frame,
                it.x - cam_x,
                it.y - cam_y,
                opts,
            );
        }
    }
}
