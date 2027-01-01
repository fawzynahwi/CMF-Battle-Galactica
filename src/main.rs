#![no_std]
#![no_main]

use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};

cmf_wp2_app::entry!(main);
cmf_wp2_app::app_icon!();

// Tuning
const FRAME: u32 = 33; // ms
const FALL: i32 = 5; // grid speed, 1/16 px per frame
const FALL_FAST: i32 = 26; // when the screen is nearly clear
const STEP: i32 = 44; // px per crown click
const BUZZ: u16 = 500; // vibration strength, 0..1000
const BUZZ_MS: u32 = 40;

const CHAMPION: (&str, u32) = ("FAWZY", 5_500_000);
const LEADERS: [(&str, u32); 5] = [("RED LEADER", 10_000), ("GOLD LEADER", 5_000), ("BLUE LEADER", 2_500), ("GREEN LEADER", 1_000), ("GREY LEADER", 500)];
const LASER: &[&str] = &["..W..", "..R..", "R.R.R", "..R..", "..W.."];
const FREEZE: &[&str] = &["W.W.W", ".WWW.", "WWWWW", ".WWW.", "W.W.W"];
const PLAY_ICON: &[&str] = &["X....", "XXX..", "XXXXX", "XXX..", "X...."];
const STOP_ICON: &[&str] = &["XXXXX", "XXXXX", "XXXXX", "XXXXX", "XXXXX"];
const REDO_ICON: &[&str] = &[".XXXX.X", "X....XX", "X...XXX", "X......", "X.....X", "X.....X", ".XXXXX."];
const BOSS: [&[u8; 11]; 5] = [b"..#.....#..", b"...#...#...", b"..#######..", b".##.###.##.", b"###########"];
const BOMB: &[&str] = &["..R.", ".WW.", "WRRW", ".WW."];
const ABC: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const ACCENTS: [(&str, u16); 8] = [("RED", 0xF8C3), ("ORANGE", 0xFC00), ("YELLOW", 0xFFE0), ("GREEN", 0x3EED), ("TEAL", 0x0659), ("BLUE", 0x3C7F), ("VIOLET", 0xA2DF), ("PINK", 0xFAD6)];
static mut ACCENT: u8 = 0;
static mut NAME: [u8; 13] = *b"RED LEADER   ";

// any "... LEADER" name takes the accent's colour; other names are left alone
fn follow_accent() {
    let name = unsafe { NAME };
    let end = name.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    if !name[..end].ends_with(b"LEADER") {
        return;
    }
    let colour = ACCENTS[unsafe { ACCENT } as usize % ACCENTS.len()].0.as_bytes();
    let mut new = [b' '; 13];
    new[..colour.len()].copy_from_slice(colour);
    new[colour.len()..colour.len() + 7].copy_from_slice(b" LEADER");
    unsafe { NAME = new };
}
const TOUCH_MOVE: u8 = 12;
const W: u16 = 0xFFFF;
const R: u16 = 0xF8C3;

const SHIP: &[&str] = &["....W....", "....W....", "...WWW...", "...WRW...", "..WWRWW..", ".WWWWWWW.", "WWW.W.WWW", "W..R.R..W"];
const SHIP_L: &[&str] = &["....W....", "....W....", "...WWW...", "...RWW...", "..WRWWW..", "..WWWWWW.", "WWWW.WW..", "W..R.R..."];
const SHIP_R: &[&str] = &["....W....", "....W....", "...WWW...", "...WWR...", "..WWWRW..", ".WWWWWW..", "..WW.WWWW", "...R.R..W"];
const ENEMY: &[&str] = &[".WW.", "WWWW", "WWWW", ".WW."];
const ROCK3: &[&str] = &["RRRR", "RRRR", "RRRR", "RRRR"];
const ROCK2: &[&str] = &["RRRR", "R..R", "R..R", "RRRR"];
const ROCK1: &[&str] = &["R..R", "....", "....", "R..R"];
const HEART: &[&str] = &["RR.RR", "RRRRR", ".RRR.", "..R.."];
const GUN: &[&str] = &["R.W.R", "R.W.R", "R.W.R", "R.W.R"];
const STAR: &[&str] = &["..R..", "..R..", "RRRRR", ".RRR.", ".R.R."];
const TIMES: &[&str] = &["...", "W.W", ".W.", "W.W"];
const DIGITS: [u16; 10] = [0x7B6F, 0x2C97, 0x73E7, 0x73CF, 0x5BC9, 0x79CF, 0x79EF, 0x7249, 0x7BEF, 0x7BCF];

// Flicker-free drawing: collect the dots, then repaint only the pixels that changed.
// Each changed pixel is written once, so the screen is never blanked between frames.
const X0: i32 = 72;
const Y0: i32 = 40;
const BW: usize = 82; // bytes per row, 4 pixels each
const HT: usize = 392;
const BAND: usize = 28;
const MAX_DOTS: usize = 2200;

static mut PREV: [[u8; BW]; HT] = [[0; BW]; HT];
static mut CUR: [[u8; BW]; BAND] = [[0; BW]; BAND];
static mut DOTS: [u32; MAX_DOTS] = [0; MAX_DOTS];
static mut COUNT: usize = 0;
static mut DIM: bool = false;
static mut SHOWN: u8 = 0; // which message is on screen

fn dot(_api: &Api, x: i32, y: i32, c: u16) {
    unsafe {
        if COUNT < MAX_DOTS {
            DOTS[COUNT] = x as u32 | (y as u32) << 10 | ((c == R) as u32) << 20;
            COUNT += 1;
        }
    }
}

fn pixel(row: &[u8; BW], x: usize) -> u8 {
    (row[x / 4] >> ((x % 4) * 2)) & 3
}

fn present(api: &Api) {
    let cur = unsafe { &mut *core::ptr::addr_of_mut!(CUR) };
    let prev = unsafe { &mut *core::ptr::addr_of_mut!(PREV) };
    let dots = unsafe { &*core::ptr::addr_of!(DOTS) };
    let count = unsafe { COUNT };
    for top in (0..HT).step_by(BAND) {
        for row in cur.iter_mut() {
            *row = [0; BW];
        }
        for &d in &dots[..count] {
            let x = (d & 1023) as i32 - X0;
            let y = ((d >> 10) & 1023) as i32 - Y0 - top as i32;
            if y + 2 < 0 || y - 2 >= BAND as i32 {
                continue;
            }
            let v: u8 = if d >> 20 != 0 { 2 } else { 1 };
            for dy in -2..=2i32 {
                let r = y + dy;
                if r < 0 || r >= BAND as i32 {
                    continue;
                }
                let half = if dy.abs() == 2 { 1 } else { 2 };
                for px in (x - half)..=(x + half) {
                    if px >= 0 && px < (BW * 4) as i32 {
                        let shift = (px % 4) * 2;
                        let b = &mut cur[r as usize][(px / 4) as usize];
                        *b = (*b & !(3 << shift)) | (v << shift);
                    }
                }
            }
        }
        for r in 0..BAND {
            let old = &mut prev[top + r];
            if *old == cur[r] {
                continue;
            }
            let mut x = 0;
            while x < BW * 4 {
                let v = pixel(&cur[r], x);
                if v == pixel(old, x) {
                    x += 1;
                    continue;
                }
                let from = x;
                while x < BW * 4 && pixel(&cur[r], x) == v && pixel(old, x) != v {
                    x += 1;
                }
                let colour = match v {
                    1 if unsafe { DIM } => 0x39E7,
                    2 if unsafe { DIM } => (accent() >> 2) & 0x39E7,
                    1 => W,
                    2 => accent(),
                    _ => 0,
                };
                api.rect((X0 + from as i32) as i16, (Y0 + (top + r) as i32) as i16, (x - from) as u16, 1, colour);
            }
            *old = cur[r];
        }
    }
}

fn art(api: &Api, a: &[&str], x: i32, y: i32) {
    for (v, row) in a.iter().enumerate() {
        for (u, ch) in row.bytes().enumerate() {
            if ch != b'.' {
                dot(api, x + u as i32 * 56 / 10, y + v as i32 * 56 / 10, if ch == b'W' { W } else { R });
            }
        }
    }
}

fn centred(api: &Api, a: &[&str], cx: i32, cy: i32) {
    art(api, a, cx - (a[0].len() as i32 - 1) * 28 / 10, cy - (a.len() as i32 - 1) * 28 / 10);
}

fn number(api: &Api, n: u32, x: i32) {
    let mut div = 1;
    while n / div >= 10 {
        div *= 10;
    }
    let mut at = x;
    while div > 0 {
        let bits = DIGITS[(n / div % 10) as usize];
        for i in 0..15 {
            if bits & (1 << (14 - i)) != 0 {
                dot(api, at + (i % 3) * 56 / 10, 46 + (i / 3) * 56 / 10, W);
            }
        }
        at += 22;
        div /= 10;
    }
}

// cell: 0 empty, 1 enemy, 2 heart, 3 multi-shot, 4..=6 rock with 1..=3 hits left, 7..=10 bomb with 1..=4
type Row = [u8; 11];

fn make(k: u32) -> Row {
    let phase = k % 24;
    if phase >= 18 {
        let mut row = [0u8; 11];
        if phase <= 22 {
            for (c, &b) in row.iter_mut().zip(BOSS[(22 - phase) as usize].iter()) {
                if b == b'#' {
                    *c = 5; // boss blocks take two hits
                }
            }
        }
        return row;
    }
    let mut row = [1u8; 11];
    if k % 3 == 0 {
        for (i, c) in row.iter_mut().enumerate() {
            if (i as u32 + k) % 7 < 2 {
                *c = 6;
            }
        }
    }
    let special = match k % 10 {
        1 => 3,
        3 => 2,
        5 => 11,
        7 => 10,
        9 => 12,
        _ => 0,
    };
    if special != 0 {
        row[((k * 4 + 2) % 11) as usize] = special;
    }
    row
}

struct Game {
    rows: [Row; 14],
    len: usize,
    made: u32,
    off: i32, // 1/16 px
    bullets: [Option<(i32, i32)>; 24],
    sx: i32,
    tx: i32,
    lives: u32,
    score: u32,
    multi: i32,
    multi_left: u32,
    tick: u32,
    best: u32,
    started: bool,
    laser: u32,
    booms: [(i32, i32, u8); 16], // x, y, frames left
    next_boom: usize,
    lean: i32, // -1 banking left, 1 banking right
    lean_left: u32,
    freeze: u32,
    streak: u32,
    last_hit: u32,
    buzz: bool,
}

impl Game {
    fn new() -> Game {
        let mut g = Game { rows: [[0; 11]; 14], len: 0, made: 0, off: 0, bullets: [None; 24], sx: 233, tx: 233, lives: 3, score: 0, multi: 1, multi_left: 0, tick: 0, best: 0, started: false, laser: 0, freeze: 0, streak: 0, last_hit: 0, buzz: false, booms: [(0, 0, 0); 16], next_boom: 0, lean: 0, lean_left: 0 };
        for _ in 0..6 {
            g.push();
        }
        g
    }

    fn push(&mut self) {
        self.rows.copy_within(0..13, 1);
        self.rows[0] = make(self.made);
        self.made += 1;
        self.len += 1;
    }

    fn row_y(&self, j: usize) -> i32 {
        96 + j as i32 * 26 + self.off / 16
    }

    fn step(&mut self) {
        self.tick += 1;
        let turn = self.tx - self.sx;
        if turn.abs() > 1 {
            self.lean = turn.signum();
            self.lean_left = 5;
        } else if self.lean_left > 0 {
            self.lean_left -= 1;
        } else {
            self.lean = 0;
        }
        self.sx += turn / 2;
        for boom in self.booms.iter_mut() {
            boom.2 = boom.2.saturating_sub(1);
        }
        while self.len > 0 && self.rows[self.len - 1].iter().all(|&c| c == 0) {
            self.len -= 1;
        }
        self.off += if self.len < 4 {
            FALL_FAST
        } else if self.freeze > 0 {
            0
        } else {
            FALL
        };
        self.freeze = self.freeze.saturating_sub(1);
        if self.laser > 0 {
            self.laser -= 1;
            if self.laser % 8 == 0 {
                if let Some((j, i)) = self.laser_target() {
                    self.hit(j, i);
                }
            }
        }
        if self.off >= 26 * 16 {
            self.off -= 26 * 16;
            self.push();
        }
        if self.len > 0 && self.row_y(self.len - 1) >= 375 {
            self.len = self.len.saturating_sub(4);
            self.lives = self.lives.saturating_sub(1);
        }
        if self.multi_left > 0 {
            self.multi_left -= 1;
        } else {
            self.multi = 1;
        }
        if self.tick % 7 == 0 {
            for n in 0..self.multi {
                let x = self.sx + (2 * n - (self.multi - 1)) * 13;
                if let Some(free) = self.bullets.iter_mut().find(|b| b.is_none()) {
                    *free = Some((x, 380));
                }
            }
        }
        for b in 0..self.bullets.len() {
            let Some((x, mut y)) = self.bullets[b] else { continue };
            y -= 16;
            self.bullets[b] = if y > 80 { Some((x, y)) } else { None };
            'hit: for j in (0..self.len).rev() {
                for i in 0..11 {
                    let c = self.rows[j][i];
                    if c != 0 && (x - (103 + i as i32 * 26)).abs() < 13 && (y - self.row_y(j)).abs() < 13 {
                        self.bullets[b] = None;
                        self.hit(j, i);
                        break 'hit;
                    }
                }
            }
        }
    }

    // one point of damage: rocks and bombs need several
    fn hit(&mut self, j: usize, i: usize) {
        let c = self.rows[j][i];
        if c == 5 || c == 6 || (8..=10).contains(&c) {
            self.rows[j][i] = c - 1;
        } else if c == 7 {
            self.explode(j, i);
        } else {
            self.destroy(j, i);
        }
    }

    // the lowest block above the ship
    fn laser_target(&self) -> Option<(usize, usize)> {
        let i = ((self.sx - 90) / 26).clamp(0, 10) as usize;
        (0..self.len).rev().find(|&j| self.rows[j][i] != 0).map(|j| (j, i))
    }

    fn destroy(&mut self, j: usize, i: usize) {
        match self.rows[j][i] {
            2 => self.lives = (self.lives + 1).min(5),
            3 => {
                self.multi = (self.multi + 1).min(3);
                self.multi_left = 240;
            }
            11 => self.laser = 45,   // 1.5 seconds
            12 => self.freeze = 150, // 5 seconds
            _ => {}
        }
        self.rows[j][i] = 0;
        self.booms[self.next_boom] = (103 + i as i32 * 26, self.row_y(j), 8);
        self.next_boom = (self.next_boom + 1) % self.booms.len();
        // combo: hits less than a second apart; every 10th gives a bonus
        self.streak = if self.tick - self.last_hit < 30 { self.streak + 1 } else { 1 };
        self.last_hit = self.tick;
        self.score += 1;
        if self.streak % 10 == 0 {
            self.score += 10;
            self.buzz = true;
        }
    }

    // clears the 5x5 around a bomb and collects any power-ups in it
    fn explode(&mut self, j: usize, i: usize) {
        for y in j.saturating_sub(2)..(j + 3).min(self.len) {
            for x in i.saturating_sub(2)..(i + 3).min(11) {
                if self.rows[y][x] != 0 {
                    self.destroy(y, x);
                }
            }
        }
    }

    fn save(&mut self, api: &Api) {
        if self.lives == 0 {
            self.best = self.best.max(self.score);
        }
        let mut d = [0u8; 190];
        d[..3].copy_from_slice(b"BG1");
        d[3] = (self.started && self.lives > 0) as u8;
        for (n, v) in [self.best, self.score, self.made, self.off as u32].iter().enumerate() {
            d[4 + n * 4..8 + n * 4].copy_from_slice(&v.to_le_bytes());
        }
        d[20] = self.lives as u8;
        d[21] = self.len as u8;
        for (j, row) in self.rows.iter().enumerate() {
            d[22 + j * 11..33 + j * 11].copy_from_slice(row);
        }
        d[176] = unsafe { ACCENT };
        let name = unsafe { NAME };
        d[177..190].copy_from_slice(&name);
        api.save(&d);
    }

    fn load(api: &Api) -> Game {
        let mut g = Game::new();
        let mut d = [0u8; 190];
        let n = api.load(&mut d);
        if (n != 176 && n != 187 && n != 190) || &d[..3] != b"BG1" {
            return g;
        }
        let word = |n: usize| u32::from_le_bytes([d[n], d[n + 1], d[n + 2], d[n + 3]]);
        g.best = word(4);
        if n >= 187 {
            let mut name = [b' '; 13];
            let len = n as usize - 177;
            name[..len].copy_from_slice(&d[177..177 + len]);
            unsafe {
                ACCENT = d[176];
                NAME = name;
            }
            follow_accent();
        }
        if d[3] == 1 {
            g.score = word(8);
            g.made = word(12);
            g.off = word(16) as i32;
            g.lives = d[20] as u32;
            g.len = (d[21] as usize).min(14);
            for (j, row) in g.rows.iter_mut().enumerate() {
                row.copy_from_slice(&d[22 + j * 11..33 + j * 11]);
            }
            g.started = true;
        }
        g
    }

    fn board(&self, api: &Api) {
        unsafe { SHOWN = 2 };
        api.rect(0, 0, api.width, api.height, 0);
        api.text(161, 70, "GAME OVER", accent());
        entry(api, 110, b' ', "SCORE", self.score, W);
        let name_now = unsafe { NAME };
        let player = core::str::from_utf8(&name_now).unwrap_or("PLAYER");
        let mut placed = false;
        let mut rank = b'1';
        let mut y = 160;
        // the champion, then four colour leaders, skipping the one that shares your name
        let others = LEADERS.iter().filter(|l| l.0 != player.trim_end()).take(4);
        for &(name, score) in core::iter::once(&CHAMPION).chain(others) {
            if !placed && self.best >= score {
                entry(api, y, rank, player, self.best, accent());
                placed = true;
                rank += 1;
                y += 30;
            }
            entry(api, y, rank, name, score, W);
            rank += 1;
            y += 30;
        }
        if !placed {
            entry(api, y, rank, player, self.best, accent());
        }
        api.text(145, 370, "TAP TO PLAY", W);
        api.show();
    }

    fn draw(&self, api: &Api, running: bool) {
        if self.lives == 0 {
            self.board(api);
            return;
        }
        let paused = !running && self.started;
        let msg: u8 = if paused { 3 } else if !running { 1 } else { 0 };
        unsafe {
            COUNT = 0;
            DIM = paused;
            if msg != SHOWN || paused {
                // the text is not tracked, so start from a black screen
                api.rect(0, 0, api.width, api.height, 0);
                PREV = [[0; BW]; HT];
                SHOWN = msg;
            }
        }
        for j in 0..self.len {
            for i in 0..11 {
                let a = match self.rows[j][i] {
                    1 => ENEMY,
                    2 => HEART,
                    3 => GUN,
                    4 => ROCK1,
                    5 => ROCK2,
                    6 => ROCK3,
                    7..=10 => BOMB,
                    11 => LASER,
                    12 => FREEZE,
                    _ => continue,
                };
                centred(api, a, 103 + i as i32 * 26, self.row_y(j));
            }
        }
        for &(x, y) in self.bullets.iter().flatten() {
            dot(api, x, y - 3, R);
            dot(api, x, y + 3, R);
        }
        if self.laser > 0 {
            let top = self.laser_target().map_or(90, |(j, _)| self.row_y(j) + 14);
            for y in (top..375).step_by(11) {
                dot(api, self.sx, y, R);
            }
        }
        // sparks fly outwards from destroyed blocks, white then accent
        for &(x, y, left) in self.booms.iter().filter(|b| b.2 > 0) {
            let r = 3 + (8 - left as i32) * 3;
            let c = if left > 4 { W } else { R };
            for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                dot(api, x + dx * r, y + dy * r, c);
            }
            if left > 4 {
                dot(api, x, y - r - 4, c);
                dot(api, x, y + r + 4, c);
                dot(api, x - r - 4, y, c);
                dot(api, x + r + 4, y, c);
            }
        }
        let ship = match self.lean {
            -1 => SHIP_L,
            1 => SHIP_R,
            _ => SHIP,
        };
        centred(api, ship, self.sx, 400);
        art(api, HEART, 113, 49);
        art(api, TIMES, 149, 49);
        number(api, self.lives, 172);
        art(api, STAR, 243, 46);
        number(api, self.score, 281);
        present(api);
        if paused {
            button(api, 108, 120, 250, 56, accent());
            icon(api, PLAY_ICON, 140, 133, 6, W);
            api.text(202, 140, "RESUME", W);
            button(api, 108, 186, 250, 56, W);
            icon(api, REDO_ICON, 140, 200, 4, accent());
            api.text(202, 206, "RESTART", accent());
            button(api, 108, 252, 250, 56, W);
            button(api, 111, 255, 244, 50, 0);
            icon(api, STOP_ICON, 142, 268, 5, W);
            api.text(202, 272, "END RUN", W);
        } else if !running {
            api.text(145, 280, "TAP TO PLAY", W);
        }
        if !running {
            button(api, 153, 322, 160, 44, W);
            button(api, 156, 325, 154, 38, 0);
            api.text(169, 336, "SETTINGS", W);
        }
        api.show();
    }
}

fn icon(api: &Api, a: &[&str], x: i16, y: i16, size: u16, c: u16) {
    for (v, row) in a.iter().enumerate() {
        for (u, ch) in row.bytes().enumerate() {
            if ch == b'X' {
                api.rect(x + u as i16 * size as i16, y + v as i16 * size as i16, size, size, c);
            }
        }
    }
}

// a filled rectangle with rounded corners, drawn row by row
fn button(api: &Api, x: i16, y: i16, w: u16, h: u16, c: u16) {
    let r = (h as i32 / 3).min(20);
    for row in 0..h as i32 {
        let d = (r - row).max(row - (h as i32 - r - 1)).max(0);
        let mut half = 0;
        while (half + 1) * (half + 1) <= r * r - d * d {
            half += 1;
        }
        let inset = (r - half) as i16;
        api.rect(x + inset, y + row as i16, w - 2 * inset as u16, 1, c);
    }
}

fn accent() -> u16 {
    ACCENTS[unsafe { ACCENT } as usize % ACCENTS.len()].1
}

fn settings_screen(api: &Api, cursor: usize) {
    unsafe { SHOWN = 4 };
    let name = unsafe { NAME };
    let (colour, _) = ACCENTS[unsafe { ACCENT } as usize % ACCENTS.len()];
    api.rect(0, 0, api.width, api.height, 0);
    api.text(169, 70, "SETTINGS", W);
    api.text(201, 115, "NAME", W);
    if let Ok(text) = core::str::from_utf8(&name) {
        api.text(129, 148, text, W);
    }
    api.rect(129 + cursor as i16 * 16, 168, 16, 4, accent());
    button(api, 133, 185, 70, 44, W);
    api.text(160, 199, "<", accent());
    button(api, 263, 185, 70, 44, W);
    api.text(290, 199, ">", accent());
    button(api, 133, 250, 200, 48, accent());
    api.text(233 - 8 * colour.len() as i16, 266, colour, W);
    button(api, 163, 325, 140, 46, W);
    api.text(201, 340, "DONE", accent());
    api.show();
}

// one leaderboard line: rank, name, score
fn entry(api: &Api, y: i16, rank: u8, name: &str, score: u32, c: u16) {
    let mut t = [b' '; 23];
    t[0] = rank;
    for (i, ch) in name.bytes().take(13).enumerate() {
        t[2 + i] = ch;
    }
    let mut n = score.min(9_999_999);
    let mut i = 22;
    loop {
        t[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
        i -= 1;
    }
    if let Ok(text) = core::str::from_utf8(&t) {
        api.text(49, y, text, c);
    }
}

fn main(api: &'static Api) -> i32 {
    let mut saved_at = api.now();
    let _ = api.swipe_back(false); // dragging right must not close the game
    let _ = api.touch_moves(true);
    let mut g = Game::load(api);
    let mut over_at = 0u32;
    let mut settings: Option<usize> = None; // name cursor while the screen is open
    let mut running = false;
    let mut last_x = 0i32;
    let mut buzz_end: Option<u32> = None;
    let mut awake_until = api.now();
    let mut next = api.now();
    g.draw(api, running);
    loop {
        let now = api.now();
        if buzz_end.is_some_and(|t| now.wrapping_sub(t) as i32 >= 0) {
            api.vibrate(0, 31);
            buzz_end = None;
        }
        if now.wrapping_sub(next) as i32 >= 0 {
            next = now.wrapping_add(FRAME);
            api.keep_screen_on(running && (awake_until.wrapping_sub(now) as i32) > 0);
            if running {
                let lives = g.lives;
                g.step();
                if g.buzz {
                    g.buzz = false;
                    if api.vibrate(BUZZ, 31) == 0 {
                        buzz_end = Some(api.now().wrapping_add(BUZZ_MS));
                    }
                }
                if g.lives != lives {
                    g.save(api);
                    over_at = api.now();
                }
                running = g.lives > 0;
                // the app can be closed without warning, so keep the save fresh
                if now.wrapping_sub(saved_at) >= 3000 {
                    g.save(api);
                    saved_at = now;
                }
                g.draw(api, running);
            }
        }
        let mut wait = (next.wrapping_sub(api.now()) as i32).max(0) as u32;
        if let Some(t) = buzz_end {
            wait = wait.min((t.wrapping_sub(api.now()) as i32).max(0) as u32);
        }
        let Some(e) = api.event(wait) else { continue };
        match e.kind {
            BUTTON => {
                g.save(api);
                break;
            }
            PAUSE => {
                settings = None;
                g.save(api);
                api.vibrate(0, 31);
                buzz_end = None;
                loop {
                    match api.event(u32::MAX).map(|e| e.kind) {
                        Some(RESUME) => break,
                        Some(BUTTON) => return 0,
                        _ => {}
                    }
                }
                running = false;
                g.draw(api, running);
                continue;
            }
            TOUCH_DOWN if settings.is_some() => {
                let mut cursor = settings.unwrap_or(0);
                let (x, y) = (e.x, e.y);
                if (185..229).contains(&y) && (133..203).contains(&x) {
                    cursor = (cursor + 12) % 13;
                } else if (185..229).contains(&y) && (263..333).contains(&x) {
                    cursor = (cursor + 1) % 13;
                } else if (250..298).contains(&y) && (133..333).contains(&x) {
                    unsafe { ACCENT = (ACCENT + 1) % ACCENTS.len() as u8 };
                    follow_accent();
                } else if (318..380).contains(&y) && (150..316).contains(&x) {
                    g.save(api);
                    settings = None;
                    g.draw(api, running);
                    continue;
                }
                settings = Some(cursor);
                settings_screen(api, cursor);
            }
            TOUCH_MOVE if settings.is_some() => continue,
            CROWN if settings.is_some() => {
                let cursor = settings.unwrap_or(0);
                unsafe {
                    let now_at = ABC.iter().position(|&c| c == NAME[cursor]).unwrap_or(0) as i32;
                    NAME[cursor] = ABC[(now_at + e.delta as i32).rem_euclid(ABC.len() as i32) as usize];
                }
                if api.vibrate(BUZZ, 31) == 0 {
                    buzz_end = Some(api.now().wrapping_add(BUZZ_MS));
                }
                settings_screen(api, cursor);
            }
            TOUCH_DOWN if !running && g.lives > 0 && (153..313).contains(&e.x) && (318..372).contains(&e.y) => {
                settings = Some(0);
                settings_screen(api, 0);
            }
            TOUCH_DOWN => {
                last_x = e.x as i32;
                if g.lives == 0 {
                    if api.now().wrapping_sub(over_at) < 1000 {
                        continue; // don't skip the leaderboard by accident
                    }
                    let best = g.best;
                    g = Game::new();
                    g.best = best;
                }
                if g.started && !running {
                    let in_x = (108..358).contains(&e.x);
                    if in_x && (186..242).contains(&e.y) {
                        let best = g.best.max(g.score); // a restarted run still counts
                        g = Game::new();
                        g.best = best;
                    } else if in_x && (252..308).contains(&e.y) {
                        g.lives = 0; // end the run and show the leaderboard
                        g.save(api);
                        over_at = api.now();
                        g.draw(api, running);
                        continue;
                    } else if !(in_x && (120..176).contains(&e.y)) {
                        continue;
                    }
                }
                g.started = true;
                running = true;
            }
            TOUCH_MOVE => {
                g.tx = (g.tx + e.x as i32 - last_x).clamp(103, 363);
                last_x = e.x as i32;
            }
            CROWN => {
                g.tx = (g.tx + e.delta as i32 * STEP).clamp(103, 363);
                if api.vibrate(BUZZ, 31) == 0 {
                    buzz_end = Some(api.now().wrapping_add(BUZZ_MS));
                } else {
                    api.vibrate(0, 31);
                }
                if !running {
                    g.sx = g.tx;
                    g.draw(api, running);
                }
            }
            _ => continue,
        }
        awake_until = api.now().wrapping_add(30_000);
    }
    api.vibrate(0, 31);
    0
}
