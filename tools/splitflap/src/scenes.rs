//! Scene definitions. `board_at(t)` is a pure function of time: the target
//! tile grid for second `t` of the 60 s loop. The renderer animates flips.

pub type Rgb = [u8; 3];

pub const ROWS: usize = 18;
pub const COLS: usize = 72;
pub const TW: usize = 16; // tile width in px (the GIF is rendered at about 1.5x its display size)
pub const TH: usize = 22; // tile height in px
/// Tile size in the units the round art (sun, Earth, wheels) is drawn in.
const AW: usize = 22;
const AH: usize = 30;
pub const SCENE_SECS: f64 = 5.0;
pub const LOOP_SECS: f64 = 80.0;
pub const SCENES: usize = 16;

/// Ordered language loop (spec: RUST → TYPESCRIPT → JAVASCRIPT → HTML → PYTHON → GO → CSS).
pub const LANGS: [(&str, Rgb); 7] = [
    ("RUST", [0xFF, 0x8C, 0x1A]),
    ("TYPESCRIPT", [0x3B, 0x82, 0xF6]),
    ("JAVASCRIPT", [0xF7, 0xDF, 0x1E]),
    ("HTML", [0xFF, 0x4D, 0x4D]),
    ("PYTHON", [0x46, 0xC2, 0xA0]),
    ("GO", [0x5C, 0xD6, 0xFF]),
    ("CSS", [0xC0, 0x84, 0xFC]),
];

pub const ORANGE: Rgb = [0xBF, 0x57, 0x00]; // Texas burnt orange
pub const WHITE: Rgb = [0xFF, 0xFF, 0xFF];
pub const ORANGE_LIGHT: Rgb = [0xFF, 0x9A, 0x3C];
const INK: Rgb = [0x11, 0x13, 0x12];
const GREEN: Rgb = [0x33, 0xFF, 0x66];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Tile {
    pub bg: Rgb,
    pub ch: char,
    pub fg: Rgb,
    /// 9-row glyph cell so lowercase letters and descenders render (sentence-case text)
    pub tall: bool,
}

impl Tile {
    pub fn solid(bg: Rgb) -> Tile {
        Tile { bg, ch: ' ', fg: WHITE, tall: false }
    }
}

pub type Board = Vec<Tile>;

fn new_board(bg: Rgb) -> Board {
    vec![Tile::solid(bg); ROWS * COLS]
}

fn set(b: &mut Board, r: i64, c: i64, bg: Rgb) {
    set_tile(b, r, c, Tile::solid(bg));
}

fn set_tile(b: &mut Board, r: i64, c: i64, t: Tile) {
    if r >= 0 && c >= 0 && (r as usize) < ROWS && (c as usize) < COLS {
        b[r as usize * COLS + c as usize] = t;
    }
}

fn put_text(b: &mut Board, r: usize, c: usize, s: &str, fg: Rgb, bg: Rgb) {
    for (i, ch) in s.chars().enumerate() {
        set_tile(b, r as i64, (c + i) as i64, Tile { bg, ch, fg, tall: false });
    }
}

/// Stamp an ASCII sprite. `.` is transparent; `colour` maps other chars to tiles.
fn stamp(b: &mut Board, art: &[String], top: i64, left: i64, colour: &dyn Fn(char) -> Option<Tile>) {
    for (dr, line) in art.iter().enumerate() {
        for (dc, ch) in line.chars().enumerate() {
            if ch != '.' {
                if let Some(t) = colour(ch) {
                    set_tile(b, top + dr as i64, left + dc as i64, t);
                }
            }
        }
    }
}

/// Filled rectangle, inclusive tile coordinates.
fn fill(b: &mut Board, r0: i64, r1: i64, c0: i64, c1: i64, col: Rgb) {
    for r in r0..=r1 {
        for c in c0..=c1 {
            set(b, r, c, col);
        }
    }
}

/// Filled disc; tiles are taller than wide, so distance is measured in pixels.
fn disc(b: &mut Board, r: i64, c: i64, radius_px: f64, col: Rgb) {
    let (rr, rc) = ((radius_px / AH as f64).ceil() as i64, (radius_px / AW as f64).ceil() as i64);
    for dr in -rr..=rr {
        for dc in -rc..=rc {
            let (x, y) = ((dc * AW as i64) as f64, (dr * AH as i64) as f64);
            if x * x + y * y <= radius_px * radius_px {
                set(b, r + dr, c + dc, col);
            }
        }
    }
}

fn lines(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn mirror(a: &[String]) -> Vec<String> {
    a.iter().map(|s| s.chars().rev().collect()).collect()
}

/// Colour at fraction `t` (0..1) along a list of anchor colours.
fn ramp(anchors: &[Rgb], t: f64) -> Rgb {
    let x = t.clamp(0.0, 1.0) * (anchors.len() - 1) as f64;
    let i = (x.floor() as usize).min(anchors.len() - 2);
    mix(anchors[i], anchors[i + 1], x - i as f64)
}

fn mix(a: Rgb, b: Rgb, k: f64) -> Rgb {
    let f = |i: usize| (a[i] as f64 * (1.0 - k) + b[i] as f64 * k).round() as u8;
    [f(0), f(1), f(2)]
}

pub fn hash(r: usize, c: usize) -> u32 {
    let mut x = (r as u32).wrapping_mul(73856093) ^ (c as u32).wrapping_mul(19349663) ^ 0x9E3779B9;
    x ^= x >> 13;
    x = x.wrapping_mul(0x85EBCA6B);
    x ^ (x >> 16)
}

/// Returns (target board, seconds since the current scene/slot began).
pub fn board_at(t: f64) -> (Board, f64) {
    let t = t.rem_euclid(LOOP_SECS);
    let idx = ((t / SCENE_SECS) as usize).min(SCENES - 1);
    let tl = t - idx as f64 * SCENE_SECS;
    // art moves at 5 steps a second, which keeps the GIF small
    let tl = (tl * 5.0 + 1e-6).floor() / 5.0;
    let b = match idx {
        0 => peace(),
        1 => values(&[(8, "DO NO HARM.", WHITE)]),
        2 => values(&[(8, "ALWAYS DO WHAT IS RIGHT.", WHITE)]),
        3 => values(&[(7, "Culture eats strategy for breakfast.", WHITE), (10, "\u{2014} Mark Fields", ORANGE_LIGHT)]),
        4 => values(&[(7, "The joint doesn't know", WHITE), (9, "that it will be visable.", WHITE)]),
        5 => beach(tl),
        6 => earth(tl),
        7 => f1(tl),
        8 => dart(tl),
        i => language(i - 9, tl),
    };
    (b, tl)
}

// ---------- 1. PEACE WORLD! I'M ABDULLAH ----------
pub fn peace() -> Board {
    let mut b = new_board(ORANGE);
    let dark = mix(ORANGE, [0, 0, 0], 0.22);
    let light = mix(ORANGE, WHITE, 0.12);
    for r in 0..ROWS {
        for c in 0..COLS {
            if c < 3 || c >= COLS - 3 {
                set(&mut b, r as i64, c as i64, dark);
            }
        }
    }
    // chevron borders top and bottom, framing the message
    for r in [1usize, 2, ROWS - 3, ROWS - 2] {
        for c in 4..COLS - 4 {
            if (c + r) % 2 == 0 {
                set(&mut b, r as i64, c as i64, light);
            }
        }
    }
    let mid = ROWS / 2;
    put_text(&mut b, mid - 1, (COLS - 12) / 2, "PEACE WORLD!", WHITE, ORANGE);
    put_text(&mut b, mid + 1, (COLS - 12) / 2, "I'M ABDULLAH", WHITE, ORANGE);
    b
}

// ---------- 1b. Values messages ----------
/// Restrained scene: dark tiles, orange rules above and below, high-contrast
/// sentence-case lettering. `lines` = (row, text, colour); text is centred.
fn values(lines: &[(usize, &str, Rgb)]) -> Board {
    let mut b = new_board(INK);
    for c in 4..COLS - 4 {
        set(&mut b, 1, c as i64, ORANGE);
        set(&mut b, ROWS as i64 - 2, c as i64, ORANGE);
    }
    for &(row, text, fg) in lines {
        let n = text.chars().count();
        let start = (COLS - n) / 2;
        for (i, ch) in text.chars().enumerate() {
            set_tile(&mut b, row as i64, (start + i) as i64, Tile { bg: INK, ch, fg, tall: true });
        }
    }
    b
}

// ---------- 2. Tropical beach at sunset ----------
fn beach(tl: f64) -> Board {
    let sky: [Rgb; 5] = [[0x2A, 0x17, 0x5C], [0x6A, 0x2A, 0x86], [0xB8, 0x45, 0x8A], [0xE0, 0x59, 0x5A], [0xF7, 0xA4, 0x41]];
    let sea: [Rgb; 3] = [[0x2F, 0x86, 0xC4], [0x1D, 0x5E, 0x94], [0x12, 0x40, 0x6E]];
    let hz: i64 = 10; // horizon row
    let mut b = new_board(INK);
    for r in 0..hz {
        let col = ramp(&sky, (r as f64 + 0.5) / hz as f64);
        fill(&mut b, r, r, 0, COLS as i64 - 1, col);
    }
    // half sun resting on the horizon
    let (cx, cy) = (COLS as f64 * AW as f64 / 2.0, hz as f64 * AH as f64);
    for r in 0..hz {
        for c in 0..COLS {
            let (dx, dy) = ((c as f64 + 0.5) * AW as f64 - cx, cy - (r as f64 + 0.5) * AH as f64);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 150.0 {
                let col = if d > 122.0 { [0xFF, 0xC8, 0x57] } else if d > 80.0 { [0xFF, 0xE2, 0x7A] } else { [0xFF, 0xF1, 0xB8] };
                set(&mut b, r, c as i64, col);
            }
        }
    }
    // thin clouds
    for &(r, c0, len) in &[(2i64, 17i64, 9i64), (3, 20, 8), (1, 47, 7), (2, 50, 8)] {
        fill(&mut b, r, r, c0, c0 + len, [0xD9, 0x7A, 0xA6]);
    }
    // sea, waves and the sun's reflection
    for r in hz..ROWS as i64 {
        let base = ramp(&sea, (r - hz) as f64 / (ROWS as i64 - hz - 1) as f64);
        for c in 0..COLS as i64 {
            let w = ((c as f64) * 0.42 + (r as f64) * 1.3 + tl * 3.4).sin();
            let half = 8 - (r - hz);
            let glint = (c - 36).abs() < half && (c as f64 * 1.7 + r as f64 * 2.3 + tl * 4.0).sin() > 0.0;
            let col = if glint {
                [0xF7, 0xC0, 0x5A]
            } else if w > 0.97 {
                WHITE
            } else if w > 0.86 {
                [0x8F, 0xC8, 0xEA]
            } else {
                base
            };
            set(&mut b, r, c, col);
        }
    }
    // birds
    for i in 0..3i64 {
        let c = (44.0 + i as f64 * 5.0 + tl * 1.6) as i64;
        let r = 3 + (i % 2) * 2;
        let lift = if (((tl * 2.0) as i64) + i) % 2 == 0 { -1 } else { 0 };
        let bird: Rgb = [0x1A, 0x10, 0x30];
        set(&mut b, r, c, bird);
        for d in [-1i64, 1] {
            set(&mut b, r + lift, c + d, bird);
            set(&mut b, r + lift, c + 2 * d, bird);
        }
    }
    // sand with a breathing shoreline, both sides
    let shore = 11 + (1.4 * (tl * 1.6).sin()).round() as i64;
    for r in 13..ROWS as i64 {
        let edge = shore + (r - 13) * 2;
        for c in 0..=edge {
            let col = if c == edge {
                WHITE
            } else if c >= edge - 2 {
                [0xC9, 0xAE, 0x78]
            } else if hash(r as usize, c as usize) % 9 == 0 {
                [0xDD, 0xC4, 0x8C]
            } else {
                [0xEA, 0xD3, 0x9C]
            };
            set(&mut b, r, c, col);
            set(&mut b, r, COLS as i64 - 1 - c, col);
        }
    }
    // leaning palms
    let palm = lines(&[
        ".......gGGg...gGGg....",
        ".....gGGGGGg.gGGGGGg..",
        "...gGGg..gGGGGGg..gGg.",
        "..gGg..gGGGGTGGGg...g.",
        ".gg..gGGg.cTcc.gGGg...",
        ".g..gGg...cTc....gGg..",
        "...gg......TT.....gg..",
        "..g.......TTt......g..",
        "..........Tt..........",
        ".........TTt..........",
        ".........Tt...........",
        "........TTt...........",
        "........TTt...........",
    ]);
    let col = |ch: char| match ch {
        'G' => Some(Tile::solid([0x34, 0x9B, 0x3F])),
        'g' => Some(Tile::solid([0x1F, 0x6B, 0x2E])),
        'T' => Some(Tile::solid([0x8A, 0x55, 0x27])),
        't' => Some(Tile::solid([0x5C, 0x37, 0x18])),
        'c' => Some(Tile::solid([0x4A, 0x2C, 0x12])),
        _ => None,
    };
    stamp(&mut b, &palm, 3, 0, &col);
    stamp(&mut b, &mirror(&palm), 3, COLS as i64 - 22, &col);
    b
}

// ---------- 3. Earth ----------
/// Rough continent outlines as (longitude, latitude) polygons.
const LAND: [&[(f64, f64)]; 9] = [
    // North and Central America
    &[(-168.0, 66.0), (-155.0, 71.0), (-125.0, 70.0), (-95.0, 72.0), (-80.0, 63.0), (-95.0, 58.0), (-82.0, 52.0), (-64.0, 60.0), (-53.0, 47.0),
      (-70.0, 43.0), (-76.0, 35.0), (-81.0, 25.0), (-84.0, 30.0), (-97.0, 27.0), (-97.0, 19.0), (-87.0, 21.0), (-88.0, 16.0), (-78.0, 9.0),
      (-86.0, 11.0), (-105.0, 20.0), (-115.0, 30.0), (-124.0, 40.0), (-124.0, 49.0), (-135.0, 58.0), (-152.0, 60.0), (-165.0, 55.0)],
    // South America
    &[(-78.0, 9.0), (-60.0, 10.0), (-50.0, 0.0), (-35.0, -6.0), (-39.0, -15.0), (-48.0, -26.0), (-58.0, -38.0), (-65.0, -42.0), (-69.0, -55.0),
      (-74.0, -48.0), (-71.0, -30.0), (-70.0, -18.0), (-81.0, -6.0), (-78.0, 2.0)],
    // Greenland
    &[(-55.0, 60.0), (-42.0, 61.0), (-20.0, 70.0), (-18.0, 82.0), (-60.0, 82.0), (-55.0, 70.0)],
    // Africa
    &[(-17.0, 15.0), (-10.0, 31.0), (-6.0, 36.0), (10.0, 37.0), (32.0, 31.0), (43.0, 12.0), (51.0, 12.0), (40.0, -5.0), (40.0, -15.0),
      (33.0, -27.0), (20.0, -35.0), (12.0, -17.0), (9.0, -1.0), (9.0, 4.0), (-8.0, 4.0)],
    // Europe
    &[(-10.0, 36.0), (-9.0, 44.0), (-1.0, 46.0), (-5.0, 48.0), (8.0, 54.0), (5.0, 62.0), (25.0, 71.0), (40.0, 68.0), (60.0, 70.0),
      (60.0, 45.0), (40.0, 45.0), (28.0, 41.0), (22.0, 37.0), (12.0, 45.0), (15.0, 38.0), (3.0, 43.0)],
    // Asia
    &[(40.0, 45.0), (60.0, 70.0), (100.0, 77.0), (180.0, 68.0), (160.0, 60.0), (140.0, 50.0), (122.0, 40.0), (120.0, 25.0), (108.0, 20.0),
      (105.0, 2.0), (95.0, 17.0), (88.0, 22.0), (80.0, 8.0), (72.0, 20.0), (58.0, 25.0), (56.0, 18.0), (43.0, 13.0), (35.0, 30.0), (36.0, 37.0), (28.0, 41.0)],
    // Britain
    &[(-6.0, 50.0), (2.0, 51.0), (-2.0, 58.0), (-6.0, 58.0), (-4.0, 54.0)],
    // Australia
    &[(114.0, -22.0), (130.0, -12.0), (142.0, -11.0), (153.0, -28.0), (147.0, -38.0), (129.0, -32.0), (115.0, -35.0)],
    // Borneo and New Guinea
    &[(109.0, 2.0), (118.0, 6.0), (150.0, -6.0), (148.0, -10.0), (116.0, -4.0)],
];

fn is_land(lon: f64, lat: f64) -> bool {
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    LAND.iter().any(|poly| {
        let mut inside = false;
        let mut prev = poly[poly.len() - 1];
        for &(x, y) in poly.iter() {
            if (y > lat) != (prev.1 > lat) && lon < (prev.0 - x) * (lat - y) / (prev.1 - y) + x {
                inside = !inside;
            }
            prev = (x, y);
        }
        inside
    })
}

fn earth(tl: f64) -> Board {
    let space: Rgb = [0x05, 0x07, 0x14];
    let mut b = new_board(space);
    for r in 0..ROWS {
        for c in 0..COLS {
            if hash(r, c) % 37 == 0 {
                let s = if hash(c, r) % 2 == 0 { WHITE } else { [0x9F, 0xB4, 0xFF] };
                set(&mut b, r as i64, c as i64, s);
            }
        }
    }
    for &(r, c) in &[(3i64, 9i64), (13, 17), (2, 54), (14, 61), (8, 66), (14, 6), (7, 4)] {
        let s = [0xDD, 0xE6, 0xFF];
        for &(dr, dc) in &[(0i64, 0i64), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            set(&mut b, r + dr, c + dc, s);
        }
    }
    let (tw, th) = (AW as f64, AH as f64);
    let (cx, cy) = (COLS as f64 * tw / 2.0, ROWS as f64 * th / 2.0);
    let rad = 244.0;
    let view = (-92.0 + tl * 6.0_f64).to_radians(); // drifts east, Americas centred
    for r in 0..ROWS {
        for c in 0..COLS {
            let x = (c as f64 + 0.5) * tw - cx;
            let y = (r as f64 + 0.5) * th - cy;
            let d = (x * x + y * y).sqrt() / rad;
            if d > 1.0 {
                if d < 1.08 {
                    set(&mut b, r as i64, c as i64, [0x16, 0x2B, 0x5C]);
                }
                continue;
            }
            let z = (1.0 - d * d).sqrt();
            let lon = (x / rad).atan2(z) + view;
            let lat = (-y / rad).asin();
            let (lond, latd) = (lon.to_degrees(), lat.to_degrees());
            let edge = d > 0.85;
            let cloud = (lon * 5.0 + lat * 8.0 + 2.0).sin() * (lon * 4.0 - lat * 6.0).sin() > 0.78;
            let col = if latd.abs() > 74.0 || cloud {
                if edge { [0xC9, 0xD6, 0xEE] } else { [0xF2, 0xF6, 0xFF] }
            } else if is_land(lond, latd) {
                if edge { [0x2A, 0x7A, 0x3E] } else { [0x3D, 0xAA, 0x55] }
            } else if edge {
                [0x1B, 0x4D, 0xA8]
            } else {
                [0x2A, 0x6F, 0xDB]
            };
            set(&mut b, r as i64, c as i64, col);
        }
    }
    b
}

// ---------- 4. Formula 1 car, left → right ----------
fn f1(tl: f64) -> Board {
    let night: Rgb = [0x0E, 0x16, 0x30];
    let asphalt: Rgb = [0x23, 0x25, 0x2B];
    let red: Rgb = [0xE1, 0x06, 0x00];
    let dred: Rgb = [0x8E, 0x05, 0x05];
    let tyre: Rgb = [0x08, 0x08, 0x0A];
    let rim: Rgb = [0xB8, 0xBC, 0xC4];
    let yel: Rgb = [0xFF, 0xD2, 0x1F];
    let mut b = new_board(night);
    let ph = (tl * 6.0) as usize;
    fill(&mut b, 14, 16, 0, COLS as i64 - 1, asphalt);
    for c in 0..COLS {
        let kerb = if (c + ph) % 4 < 2 { [0xD9, 0x1E, 0x2B] } else { WHITE };
        set(&mut b, 17, c as i64, kerb);
    }
    // waving chequered flag, right side
    let flap = (tl * 3.0) as i64;
    for c in 60..70i64 {
        let dy = ((c + flap) / 3) % 2;
        for r in 1..7i64 {
            let on = ((r - 1) / 2 + (c - 60) / 2) % 2 == 0;
            set(&mut b, r + dy, c, if on { WHITE } else { INK });
        }
    }
    fill(&mut b, 1, 12, 70, 70, [0x8A, 0x8E, 0x99]);

    let x = (-50.0 + 122.0 * (tl / 5.0)).floor() as i64;
    // speed streaks
    for (k, r) in [6i64, 9, 12].into_iter().enumerate() {
        let col = [[0x3B, 0xA3, 0xFF], [0xFF, 0x4A, 0x2B], [0x7F, 0xC8, 0xFF]][k];
        for c in (x - 14 - k as i64 * 4)..x {
            if (c + r) % 4 != 0 {
                set(&mut b, r, c, mix(night, col, 0.7));
            }
        }
    }
    // rear wing
    fill(&mut b, 5, 5, x, x + 8, red);
    fill(&mut b, 6, 6, x, x + 7, dred);
    fill(&mut b, 7, 10, x + 2, x + 3, dred);
    // airbox and driver
    fill(&mut b, 6, 6, x + 17, x + 20, red);
    fill(&mut b, 7, 8, x + 15, x + 21, red);
    disc(&mut b, 7, x + 25, 34.0, yel);
    fill(&mut b, 7, 7, x + 25, x + 27, INK); // visor
    // halo
    fill(&mut b, 6, 6, x + 23, x + 29, rim);
    set(&mut b, 7, x + 30, rim);
    // body and tapering nose
    fill(&mut b, 9, 9, x + 9, x + 33, red);
    fill(&mut b, 10, 11, x + 4, x + 38, red);
    fill(&mut b, 11, 11, x + 39, x + 43, red);
    fill(&mut b, 12, 12, x + 39, x + 47, red);
    fill(&mut b, 12, 12, x + 9, x + 33, dred);
    fill(&mut b, 13, 13, x + 11, x + 33, tyre); // floor
    fill(&mut b, 9, 9, x + 9, x + 17, dred);
    fill(&mut b, 11, 11, x + 18, x + 31, WHITE); // sidepod stripe
    // front wing
    fill(&mut b, 13, 13, x + 43, x + 49, WHITE);
    fill(&mut b, 14, 14, x + 45, x + 49, red);
    // race number
    for (i, ch) in "F1".chars().enumerate() {
        set_tile(&mut b, 10, x + 20 + i as i64, Tile { bg: red, ch, fg: WHITE, tall: false });
    }
    // wheels with spinning spokes
    for wc in [x + 6, x + 37] {
        disc(&mut b, 13, wc, 100.0, tyre);
        disc(&mut b, 13, wc, 52.0, rim);
        let spin = ((tl * 8.0) as i64) % 2 == 0;
        for d in [-1i64, 1] {
            set(&mut b, 13 + d, wc + if spin { d } else { -d }, INK);
        }
        set(&mut b, 13, wc, yel);
    }
    b
}

// ---------- 5. DART light rail, right → left ----------
fn dart(tl: f64) -> Board {
    let sky: Rgb = [0x3A, 0x4F, 0x86];
    let bld: Rgb = [0x0A, 0x10, 0x20];
    let bld2: Rgb = [0x18, 0x22, 0x42];
    let lit: Rgb = [0xFF, 0xD1, 0x66];
    let mut b = new_board(sky);
    let ground = ROWS as i64 - 2;
    // skyline: (left column, width, roof row)
    for (i, &(c0, w, top)) in [(0i64, 5i64, 6i64), (6, 4, 4), (11, 6, 7), (18, 5, 3), (24, 4, 5), (29, 6, 2), (36, 5, 6), (42, 4, 4), (47, 6, 7), (60, 5, 3), (66, 6, 5)]
        .iter()
        .enumerate()
    {
        fill(&mut b, top, ground, c0, c0 + w - 1, if i % 2 == 0 { bld } else { bld2 });
        for r in (top + 1..ground).step_by(2) {
            for c in (c0 + 1..c0 + w - 1).step_by(2) {
                if hash(r as usize, c as usize) % 3 == 0 {
                    set(&mut b, r, c, lit);
                }
            }
        }
    }
    // Reunion Tower: shaft and lit geodesic ball
    fill(&mut b, 4, ground, 55, 55, [0x9A, 0xA6, 0xC0]);
    fill(&mut b, 4, ground, 57, 57, [0x9A, 0xA6, 0xC0]);
    disc(&mut b, 2, 56, 66.0, [0x7D, 0xD3, 0xFC]);
    disc(&mut b, 2, 56, 34.0, [0xDD, 0xF4, 0xFF]);
    // chevrons that flow right-to-left
    for i in 0..4usize {
        let on = ((tl * 3.0) as usize) % 5 > i;
        let col = if on { [0xFF, 0xC7, 0x2C] } else { [0x5A, 0x4A, 0x20] };
        set_tile(&mut b, 1, (4 + (3 - i) * 2) as i64, Tile { bg: sky, ch: '<', fg: col, tall: false });
    }
    // rails and ties
    fill(&mut b, ROWS as i64 - 1, ROWS as i64 - 1, 0, COLS as i64 - 1, [0x4A, 0x4A, 0x4A]);
    for c in 0..COLS {
        if (c + (tl * 6.0) as usize) % 4 == 0 {
            set(&mut b, ROWS as i64 - 1, c as i64, [0x8A, 0x8A, 0x8A]);
        }
    }

    let blue: Rgb = [0x2F, 0x86, 0xF0];
    let white: Rgb = [0xF2, 0xF6, 0xFF];
    let glass: Rgb = [0x16, 0x24, 0x3C];
    let yel: Rgb = [0xFF, 0xC7, 0x2C];
    let dark: Rgb = [0x10, 0x10, 0x10];
    let navy: Rgb = [0x0F, 0x2A, 0x55];
    const LEN: i64 = 26;
    let x = (COLS as f64 - (COLS as f64 + 3.0 * LEN as f64 + 2.0) * (tl / 5.0)).floor() as i64;
    for car in 0..3i64 {
        let c0 = x + car * (LEN + 1);
        let c1 = c0 + LEN - 1;
        let nose = if car == 0 { 3 } else { 0 };
        fill(&mut b, 8, 8, c0 + nose + 1, c1 - 1, [0xC9, 0xD6, 0xEE]); // roof
        for r in 9..=15i64 {
            let inset = if car == 0 { (12 - r).max(0) } else { 0 };
            let col = match r {
                9 => blue,
                10 | 11 => white,
                12 => blue,
                13 => yel,
                _ => blue,
            };
            fill(&mut b, r, r, c0 + inset, c1, col);
        }
        // windows and doors
        let mut w = c0 + nose + 2;
        while w + 3 <= c1 - 1 {
            fill(&mut b, 10, 11, w, w + 2, glass);
            w += 5;
        }
        for d in [c0 + 10, c0 + 20] {
            fill(&mut b, 10, 14, d, d + 1, navy);
        }
        if car == 0 {
            fill(&mut b, 10, 11, c0 + 2, c0 + 3, glass);
            set(&mut b, 13, c0, WHITE); // headlight
        }
        // bogies
        for wc in [c0 + 5, c0 + LEN - 6] {
            disc(&mut b, 16, wc - 2, 26.0, dark);
            disc(&mut b, 16, wc + 2, 26.0, dark);
        }
        if car < 2 {
            fill(&mut b, 10, 14, c1 + 1, c1 + 1, dark); // gangway
        }
        if car == 1 {
            for (i, ch) in "DART".chars().enumerate() {
                set_tile(&mut b, 13, c0 + 13 + i as i64, Tile { bg: yel, ch, fg: navy, tall: false });
            }
        }
    }
    b
}

// ---------- 6. WE BUILD IN [LANGUAGE] ----------
fn language(k: usize, tl: f64) -> Board {
    let (name, colour) = LANGS[k];
    let win: Rgb = [0x18, 0x1B, 0x1A];
    let bar: Rgb = [0x2E, 0x31, 0x30];
    let mut b = new_board(INK);
    for r in 1..ROWS - 1 {
        for c in 1..COLS - 1 {
            set(&mut b, r as i64, c as i64, if r == 1 { bar } else { win });
        }
    }
    for (i, col) in [[0xFF, 0x5F, 0x56], [0xFF, 0xBD, 0x2E], [0x27, 0xC9, 0x3F]].iter().enumerate() {
        set(&mut b, 1, 3 + i as i64 * 2, *col);
    }
    let prompt_bg: Rgb = [0x0F, 0x3A, 0x1F];
    set_tile(&mut b, ROWS as i64 / 2, 17, Tile { bg: prompt_bg, ch: '>', fg: GREEN, tall: false });
    set_tile(&mut b, ROWS as i64 / 2, 18, Tile { bg: prompt_bg, ch: '_', fg: GREEN, tall: false });
    let prefix = "WE BUILD IN ";
    put_text(&mut b, ROWS / 2, 21, prefix, [0xF2, 0xF2, 0xF2], win);
    let start = 21 + prefix.len();
    let len = name.len();
    let n = if tl < 0.5 { 0 } else { (((tl - 0.5) / 0.11) as usize + 1).min(len) };
    for (i, ch) in name.chars().take(n).enumerate() {
        set_tile(&mut b, ROWS as i64 / 2, (start + i) as i64, Tile { bg: colour, ch, fg: INK, tall: false });
    }
    let typing = n < len;
    if (typing || ((tl * 2.2) as i64) % 2 == 0) && start + n < COLS - 1 {
        set(&mut b, ROWS as i64 / 2, (start + n) as i64, GREEN);
    }
    b
}
