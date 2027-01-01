#![no_std]
#![no_main]

use cmf_wp2_app::{Api, BUTTON, CROWN, MOTION, PAUSE, RESUME, TOUCH_DOWN};

cmf_wp2_app::entry!(main);
cmf_wp2_app::app_icon!();

// Tuning
const FRAME: u32 = 33; // ms
const GLIDE: i32 = 12; // fastest the ship slides, px per frame
const FALL: i32 = 3; // grid speed before the first boss, 1/16 px per frame
const BOSS_COUNT: u32 = 20; // unique bosses; after the last one the waves go on
const KILL: u32 = 40; // points per enemy, times the stage
const BOSS_BONUS: u32 = 5000; // times the stage
const SHAKE: i32 = 2200; // jolt that counts towards a shake, mg
const SHAKES: u32 = 4; // jolts needed to end the run
const SHAKE_WINDOW: u32 = 1200; // ms they must fit in
const FALL_FAST: i32 = 26; // when the screen is nearly clear
const STEP: i32 = 13; // px per crown click: half a column
const BUZZ: u16 = 500; // vibration strength, 0..1000
const BUZZ_MS: u32 = 40;

const CHAMPION: (&str, u32) = ("FAWZY", 5_500_000);
const LEADERS: [(&str, u32); 5] = [("RED LEADER", 3_000_000), ("GOLD LEADER", 1_500_000), ("BLUE LEADER", 600_000), ("GREEN LEADER", 200_000), ("GREY LEADER", 50_000)];
const LASER: &[&str] = &["..W..", "..R..", "R.R.R", "..R..", "..W.."];
const FREEZE: &[&str] = &["W.W.W", ".WWW.", "WWWWW", ".WWW.", "W.W.W"];
const PLAY_ICON: &[&str] = &["X....", "XXX..", "XXXXX", "XXX..", "X...."];
const STOP_ICON: &[&str] = &["XXXXX", "XXXXX", "XXXXX", "XXXXX", "XXXXX"];
const REDO_ICON: &[&str] = &[".XXXX.X", "X....XX", "X...XXX", "X......", "X.....X", "X.....X", ".XXXXX."];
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
// enemy faces: few dots, red eyes, fangs; a new one each stage
const ENEMIES: [&[&str]; 12] = [
    &[".WW.", "RWWR", ".WW.", "W..W"],
    &["W..W", "RWWR", ".WW.", ".WW."],
    &[".WW.", "R..R", "WWWW", "W..W"],
    &["W..W", ".WW.", "R..R", "W..W"],
    &["WWWW", "R..R", ".WW.", "W..W"],
    &[".WW.", "WRRW", ".WW.", "W..W"],
    &["W..W", "WWWW", "R..R", ".WW."],
    &["....", "RWWR", "WWWW", ".WW."],
    &["W..W", "R..R", ".WW.", "W..W"],
    &[".WW.", "W..W", "RWWR", "W..W"],
    &["WWWW", ".RR.", "W..W", ".WW."],
    &["W..W", ".RR.", "WWWW", "W..W"],
];
// one boss per stage, never repeated: left half and middle column, mirrored when drawn
const BOSSES: [&[&str]; 20] = [
    &["....WWW", "..WWWWW", ".WWRWWW", "WWWWWWW", "W.W...W"],
    &["W....WW", "WW..WWW", "WWWWWRW", ".WWWWWW", "...W..W"],
    &["..W....", "..WWWWW", "WWWRRWW", "W.WWWWW", "W...W.W", "....R.."],
    &["WW.....", ".WW..WW", "..WWWWW", "..WRWWW", ".WW.W.W", "WW....."],
    &["......W", "....WWW", "..WWRWR", "WWWWWWW", "..W.W.W"],
    &["W.W.W.W", "WWWWWWW", ".WRRWWW", "..WWWWW", "...W.W."],
    &["...WWWW", ".WW...W", "WW.RR.W", ".WW...W", "...WWWW"],
    &["WWW....", "W.WWWWW", "WWWWRWW", "W.WWWWW", "WWW...."],
    &[".W.....", "..W..WW", "...WWWW", "WWWRWWW", "...WWWW", "..W..WW"],
    &["....W.W", "...WWWW", ".WWWRRW", "WWWWWWW", "WW.W..W", "W......"],
    &["WWWWWWW", "W..R..W", "WWWWWWW", "..W...W", "..R...R"],
    &["......W", ".....WW", "....WRW", "...WWWW", ".WWWWWW", "WW..W.W"],
    &["WW..WWW", "WWWWW.W", "..WRWWW", "WWWWW.W", "WW..WWW"],
    &["..WWW..", ".W...WW", "W..R.WW", ".W...WW", "..WWW.."],
    &["W......", "WW.WWWW", ".WWWRWW", "..WWWWW", ".WW.W..", "WW....."],
    &["...W..W", ".W.WWWW", "..WWRRW", "WWWWWWW", "..WW.W.", ".W....W"],
    &["WWW.WWW", "..WWW.W", ".RWWWRW", "..WWWWW", "WWW.W.W", "....R.R"],
    &[".....WW", "..WWW.W", "WWW.RRW", "..WWW.W", ".....WW"],
    &["W..W..W", ".W.W.W.", "..WWWWW", "WWWRWRW", "..WWWWW", ".W.W.W.", "W..W..W"],
    &["..WWWWW", ".WW.W.W", "WWRRWWW", "WWRRWWW", "WWWWWWW", ".W.W.W.", "..R...R"],
];
const WORD_BOSS: [u16; 4] = [0x6BAE, 0x7B6F, 0x79CF, 0x79CF];
// armoured gunship, losing plating with each hit
const ROCK3: &[&str] = &["RRRR", "RWWR", "RRRR", ".RR."];
const ROCK2: &[&str] = &["RRRR", "R..R", "RRRR", ".RR."];
const ROCK1: &[&str] = &["R..R", ".RR.", "R..R", "...."];
const HEART: &[&str] = &["RR.RR", "RRRRR", ".RRR.", "..R.."];
const GUN: &[&str] = &["R.W.R", "R.W.R", "R.W.R", "R.W.R"];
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
            let v: u8 = if d & 1 << 20 != 0 { 2 } else { 1 };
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

// big 3x5 letters made of the same dots
fn word(api: &Api, letters: &[u16], cx: i32, y: i32) {
    let left = cx - (letters.len() as i32 * 32 - 10) / 2;
    for (n, bits) in letters.iter().enumerate() {
        for i in 0..15 {
            if bits & (1 << (14 - i)) != 0 {
                dot(api, left + n as i32 * 32 + (i % 3) * 8, y + (i / 3) * 8, W);
            }
        }
    }
}

fn mirrored(api: &Api, a: &[&str], cx: i32, cy: i32) {
    for (v, row) in a.iter().enumerate() {
        let y = cy - (a.len() as i32 - 1) * 28 / 10 + v as i32 * 56 / 10;
        for (u, ch) in row.bytes().enumerate() {
            if ch != b'.' {
                let c = if ch == b'W' { W } else { R };
                let off = (6 - u as i32) * 56 / 10;
                dot(api, cx - off, y, c);
                if off != 0 {
                    dot(api, cx + off, y, c);
                }
            }
        }
    }
}

fn number(api: &Api, n: u32, x: i32, y: i32) {
    let mut div = 1;
    while n / div >= 10 {
        div *= 10;
    }
    let mut at = x;
    while div > 0 {
        let bits = DIGITS[(n / div % 10) as usize];
        for i in 0..15 {
            if bits & (1 << (14 - i)) != 0 {
                dot(api, at + (i % 3) * 56 / 10, y + (i / 3) * 56 / 10, W);
            }
        }
        at += 22;
        div /= 10;
    }
}

// cell: 0 empty, 1 enemy, 2 heart, 3 multi-shot, 4..=6 rock with 1..=3 hits left, 7..=10 bomb with 1..=4
type Row = [u8; 11];

fn make(k: u32, stage: u32) -> Row {
    let mut row = [1u8; 11];
    // armour is light and rare until the first boss is beaten
    if k % if stage == 0 { 5 } else { 3 } == 0 {
        for (i, c) in row.iter_mut().enumerate() {
            if (i as u32 + k) % 7 < 2 {
                *c = if stage == 0 { 5 } else { 6 };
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
    wave: u32,   // rows sent since the last boss
    bosses: u32, // bosses beaten
    boss_hp: u32, // 0 = no boss on screen
    boss_x: i32,
    boss_y: i32,
    boss_dir: i32,
    shots: [Option<(i32, i32, i32)>; 12], // x, y, sideways speed
    shield: u32, // frames of safety after being shot
    banner: u32,
    streak: u32,
    last_hit: u32,
    buzz: bool,
}

impl Game {
    fn new() -> Game {
        let mut g = Game { rows: [[0; 11]; 14], len: 0, made: 0, off: 0, bullets: [None; 24], sx: 233, tx: 233, lives: 3, score: 0, multi: 1, multi_left: 0, tick: 0, best: 0, started: false, laser: 0, freeze: 0, streak: 0, last_hit: 0, buzz: false, booms: [(0, 0, 0); 16], next_boom: 0, lean: 0, lean_left: 0, wave: 0, bosses: 0, boss_hp: 0, boss_x: 233, boss_y: 100, boss_dir: 2, shots: [None; 12], shield: 0, banner: 0 };
        for _ in 0..6 {
            g.push();
        }
        g
    }

    fn push(&mut self) {
        self.rows.copy_within(0..13, 1);
        // no new ships once a boss is due: wait for the field to clear
        if !self.boss_due() {
            self.rows[0] = make(self.made, self.bosses);
            self.made += 1;
            self.wave += 1;
        } else {
            self.rows[0] = [0; 11];
        }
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
        self.sx += (turn / 2).clamp(-GLIDE, GLIDE);
        for boom in self.booms.iter_mut() {
            boom.2 = boom.2.saturating_sub(1);
        }
        while self.len > 0 && self.rows[self.len - 1].iter().all(|&c| c == 0) {
            self.len -= 1;
        }
        if self.boss_hp == 0 && self.boss_due() && self.len == 0 {
            self.start_boss();
        }
        // one step faster after bosses 1, 2, 5 and 10
        let speed = FALL + [1, 2, 5, 10].iter().filter(|&&b| self.bosses >= b).count() as i32;
        self.off += if self.boss_hp > 0 || self.freeze > 0 {
            0
        } else if self.len < 4 && !self.boss_due() {
            FALL_FAST
        } else {
            speed
        };
        if self.boss_hp > 0 {
            self.boss_step();
        }
        self.shield = self.shield.saturating_sub(1);
        self.banner = self.banner.saturating_sub(1);
        self.freeze = self.freeze.saturating_sub(1);
        if self.laser > 0 {
            self.laser -= 1;
            if self.laser % 8 == 0 {
                if self.boss_hp > 0 {
                    if (self.sx - self.boss_x).abs() < self.boss_half().0 {
                        self.hit_boss(2);
                    }
                } else if let Some((j, i)) = self.laser_target() {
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
            self.multi = self.guns();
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
            if self.boss_hp > 0 {
                let (hw, hh) = self.boss_half();
                if (x - self.boss_x).abs() < hw && (y - self.boss_y).abs() < hh {
                    self.bullets[b] = None;
                    self.hit_boss(1);
                }
                continue;
            }
            'hit: for j in (0..self.len).rev() {
                for i in 0..11 {
                    let c = self.rows[j][i];
                    if c != 0 && (x - (103 + i as i32 * 26)).abs() <= 13 && (y - self.row_y(j)).abs() < 13 {
                        self.bullets[b] = None;
                        self.hit(j, i);
                        break 'hit;
                    }
                }
            }
        }
    }

    // rows in this stage, then the boss
    fn boss_due(&self) -> bool {
        self.bosses < BOSS_COUNT && self.wave >= 18 + self.bosses.min(6) * 2
    }

    // one bolt at first, two once the first boss is down
    fn guns(&self) -> i32 {
        if self.bosses == 0 { 1 } else { 2 }
    }

    fn boss_kind(&self) -> usize {
        (self.bosses as usize).min(BOSSES.len() - 1)
    }

    // half width and half height in px
    fn boss_half(&self) -> (i32, i32) {
        let a = BOSSES[self.boss_kind()];
        (13 * 28 / 10, a.len() as i32 * 28 / 10)
    }

    fn boss_max(&self) -> u32 {
        40 + self.bosses * 12
    }

    fn start_boss(&mut self) {
        self.boss_hp = self.boss_max();
        self.enter_boss();
    }

    // also used when a saved fight is reopened
    fn enter_boss(&mut self) {
        self.boss_x = 233;
        self.boss_y = 100;
        self.shots = [None; 12];
        self.banner = 45;
        self.buzz = true;
    }

    fn boss_step(&mut self) {
        if self.freeze > 0 {
            return;
        }
        // glide in, then strafe
        if self.boss_y < 150 {
            self.boss_y += 1;
            return;
        }
        let n = self.bosses;
        let hw = self.boss_half().0;
        let (left, right) = (80 + hw, 386 - hw);
        match n % 4 {
            // follows the ship
            2 => self.boss_x = (self.boss_x + (self.sx - self.boss_x).clamp(-2, 2)).clamp(left, right),
            // dashes, then stops
            3 if self.tick / 30 % 2 == 0 => {}
            kind => {
                self.boss_x = (self.boss_x + if kind == 3 { self.boss_dir * 3 } else { self.boss_dir }).clamp(left, right);
                if self.boss_x == left || self.boss_x == right {
                    self.boss_dir = -self.boss_dir;
                }
            }
        }
        if n % 4 == 1 {
            self.boss_y = 150 + ((self.tick % 80) as i32 - 40).abs() / 2; // bobs
        }
        // fires faster at later bosses, and faster again below half health
        let mut every = 46 - n.min(19);
        if self.boss_hp * 2 < self.boss_max() {
            every = every * 3 / 4;
        }
        if self.tick % every == 0 {
            let y = self.boss_y + 22;
            let x = self.boss_x;
            let aim = ((self.sx - x) / 32).clamp(-5, 5);
            match n % 5 {
                0 => {
                    self.shoot(x - 28, y, 0);
                    self.shoot(x + 28, y, 0);
                }
                1 => self.shoot(x, y, aim),
                2 => {
                    for vx in [-3, 0, 3] {
                        self.shoot(x, y, vx);
                    }
                }
                // rain across the field
                3 => {
                    for k in 0..2 {
                        self.shoot(103 + ((self.tick * 7 + k * 131) % 260) as i32, y, 0);
                    }
                }
                _ => {
                    self.shoot(x - 28, y, aim + 1);
                    self.shoot(x + 28, y, aim - 1);
                }
            }
        }
        let speed = 5 + (n / 4).min(4) as i32;
        for s in 0..self.shots.len() {
            let Some((x, y, vx)) = self.shots[s] else { continue };
            let (x, y) = (x + vx, y + speed);
            self.shots[s] = if y < 425 { Some((x, y, vx)) } else { None };
            if self.shield == 0 && (x - self.sx).abs() < 20 && (y - 400).abs() < 16 {
                self.shots[s] = None;
                self.lives = self.lives.saturating_sub(1);
                self.shield = 45;
                self.buzz = true;
            }
        }
    }

    fn shoot(&mut self, x: i32, y: i32, vx: i32) {
        if let Some(free) = self.shots.iter_mut().find(|s| s.is_none()) {
            *free = Some((x, y, vx));
        }
    }

    fn boom(&mut self, x: i32, y: i32) {
        self.booms[self.next_boom] = (x, y, 8);
        self.next_boom = (self.next_boom + 1) % self.booms.len();
    }

    fn hit_boss(&mut self, damage: u32) {
        if self.boss_hp == 0 || self.boss_y < 150 {
            return; // safe while arriving
        }
        self.boss_hp = self.boss_hp.saturating_sub(damage);
        if self.boss_hp == 0 {
            for dx in [-36, 0, 36] {
                self.boom(self.boss_x + dx, self.boss_y);
            }
            self.bosses += 1;
            self.score += BOSS_BONUS * self.bosses;
            self.lives = (self.lives + 1).min(5);
            self.wave = 0;
            self.shots = [None; 12];
            self.buzz = true;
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
        self.boom(103 + i as i32 * 26, self.row_y(j));
        // combo: hits less than a second apart; every 10th gives a bonus
        self.streak = if self.tick - self.last_hit < 30 { self.streak + 1 } else { 1 };
        self.last_hit = self.tick;
        let points = KILL * (self.bosses + 1);
        self.score += points;
        if self.streak % 10 == 0 {
            self.score += 10 * points;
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
        let mut d = [0u8; 194];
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
        d[190] = self.wave.min(255) as u8;
        d[191] = self.bosses.min(255) as u8;
        d[192..194].copy_from_slice(&(self.boss_hp as u16).to_le_bytes());
        api.save(&d);
    }

    fn load(api: &Api) -> Game {
        let mut g = Game::new();
        let mut d = [0u8; 194];
        let n = api.load(&mut d);
        if (n != 176 && n != 187 && n != 190 && n != 194) || &d[..3] != b"BG1" {
            return g;
        }
        let word = |n: usize| u32::from_le_bytes([d[n], d[n + 1], d[n + 2], d[n + 3]]);
        g.best = word(4);
        if n >= 187 {
            let mut name = [b' '; 13];
            let len = (n as usize - 177).min(13);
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
            g.wave = 0; // older saves have no boss data
            if n == 194 {
                g.wave = d[190] as u32;
                g.bosses = d[191] as u32;
                g.boss_hp = u16::from_le_bytes([d[192], d[193]]) as u32;
                if g.boss_hp > 0 {
                    g.enter_boss();
                    g.buzz = false;
                }
            }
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
                    1 => ENEMIES[self.bosses as usize % ENEMIES.len()],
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
        if self.boss_hp > 0 {
            mirrored(api, BOSSES[self.boss_kind()], self.boss_x, self.boss_y);
            // health bar
            let bars = (self.boss_hp * 20).div_ceil(self.boss_max()).min(20) as i32;
            for n in 0..bars {
                dot(api, 148 + n * 9, 88, R);
            }
            for &(x, y, _) in self.shots.iter().flatten() {
                dot(api, x, y, R);
                dot(api, x, y - 6, W);
            }
            if self.banner > 0 && self.banner / 6 % 2 == 1 {
                word(api, &WORD_BOSS, 233, 250);
            }
        }
        for &(x, y) in self.bullets.iter().flatten() {
            dot(api, x, y - 3, R);
            dot(api, x, y + 3, R);
        }
        if self.laser > 0 {
            let top = if self.boss_hp > 0 && (self.sx - self.boss_x).abs() < self.boss_half().0 {
                self.boss_y + self.boss_half().1
            } else {
                self.laser_target().map_or(90, |(j, _)| self.row_y(j) + 14)
            };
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
        if self.shield / 4 % 2 == 0 {
            centred(api, ship, self.sx, 400); // blinks after a hit
        }
        art(api, HEART, 196, 18);
        art(api, TIMES, 232, 18);
        number(api, self.lives, 255, 15);
        let digits = self.score.checked_ilog10().unwrap_or(0) as i32 + 1;
        number(api, self.score, 233 - (digits * 22 - 6) / 2, 46);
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

// counts hard jolts; true once enough of them land close together
struct Shake {
    count: u32,
    first: u32,
    last: u32,
    batch: u32,
}

impl Shake {
    fn feed(&mut self, api: &Api) -> bool {
        let Some(m) = api.motion() else { return false };
        if m.ms == self.batch {
            return false;
        }
        self.batch = m.ms;
        let mut shaken = false;
        for (n, s) in m.samples().iter().enumerate() {
            let power = s.accel.iter().fold(0i32, |sum, &v| sum.saturating_add(v as i32 * v as i32));
            let at = m.ms.wrapping_add(n as u32 * 40); // 25 samples a second
            if power < SHAKE * SHAKE || (self.count > 0 && at.wrapping_sub(self.last) < 120) {
                continue;
            }
            if self.count == 0 || at.wrapping_sub(self.first) > SHAKE_WINDOW {
                self.count = 0;
                self.first = at;
            }
            self.count += 1;
            self.last = at;
            if self.count >= SHAKES {
                self.count = 0;
                shaken = true;
            }
        }
        shaken
    }
}

fn main(api: &'static Api) -> i32 {
    let mut saved_at = api.now();
    let _ = api.swipe_back(false); // dragging right must not close the game
    let _ = api.touch_moves(true);
    let _ = api.accelerometer(true); // older loaders refuse, and shaking then does nothing
    let mut shake = Shake { count: 0, first: 0, last: 0, batch: 0 };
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
            MOTION => {
                if shake.feed(api) && running {
                    g.lives = 0; // end the run and show the leaderboard
                    running = false;
                    g.save(api);
                    over_at = api.now();
                    if api.vibrate(BUZZ, 31) == 0 {
                        buzz_end = Some(api.now().wrapping_add(BUZZ_MS * 4));
                    }
                    g.draw(api, running);
                }
                continue; // motion alone must not keep the screen awake
            }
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
                // from the nearest half column, so a click after dragging still lines up
                let column = (g.tx - 103 + STEP / 2) / STEP;
                g.tx = (103 + (column + e.delta as i32) * STEP).clamp(103, 363);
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
