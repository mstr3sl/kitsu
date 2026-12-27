//! Recreate the bundled artwork. Coordinates are the original pixel grid.
use image::{Rgba, RgbaImage};
use std::cell::Cell;
type Color = u32;
const W: i32 = 560;
const H: i32 = 320;
thread_local! {static SEED:Cell<u32> = const {Cell::new(34753)};}
fn rnd() -> f32 {
    SEED.with(|s| {
        s.set(s.get().wrapping_mul(1664525).wrapping_add(1013904223));
        (s.get() >> 8) as f32 / 16777216.
    })
}
fn n(max: i32) -> i32 {
    (rnd() * max as f32) as i32
}
fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    let mut v = 0;
    for shift in [0, 8, 16] {
        v |= ((((a >> shift) & 255) as f32 * (1. - t) + ((b >> shift) & 255) as f32 * t).round()
            as u32)
            << shift
    }
    v
}
fn grad(y: i32, ramp: &[(i32, Color)]) -> Color {
    for win in ramp.windows(2) {
        let ((ya, a), (yb, b)) = (win[0], win[1]);
        if y <= yb {
            return mix(a, b, (y - ya) as f32 / (yb - ya) as f32);
        }
    }
    ramp.last().unwrap().1
}
struct Art(RgbaImage);
impl Art {
    fn new(w: i32, h: i32) -> Self {
        Self(RgbaImage::new(w as u32, h as u32))
    }
    fn dot(&mut self, x: i32, y: i32, c: Color) {
        if let Some(p) = self.0.get_pixel_mut_checked(x as u32, y as u32) {
            *p = Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255])
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, c)
            }
        }
    }
    fn get(&self, x: i32, y: i32) -> Color {
        let [a, b, c, _] = self.0.get_pixel(x as u32, y as u32).0;
        u32::from_be_bytes([0, a, b, c])
    }
    fn glow(&mut self, x: i32, y: i32, c: Color, t: f32) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.dot(x, y, mix(self.get(x, y), c, t))
        }
    }
    fn star(&mut self, x: i32, y: i32, r: i32, c: Color) {
        for i in -r..=r {
            let s = 1. - i.abs() as f32 / (r + 1) as f32;
            self.glow(x + i, y, c, s);
            self.glow(x, y + i, c, s)
        }
    }
    fn pine(&mut self, x: i32, y: i32, h: i32, c: Color) {
        self.rect(x, y - h, 1, h, c);
        for i in 1..h - h / 10 {
            let width = (i as f32
                * 0.17
                * (0.72 + 0.53 * (i % ((h / 8).max(2))) as f32 / (h / 8).max(2) as f32))
                .ceil() as i32;
            for side in [-1, 1] {
                for j in 0..(width * (65 + n(55)) / 100) {
                    let v = y - h + i + j / 2 + n(2);
                    self.rect(x + j * side, v, 1, 1 + n(3), c);
                }
            }
        }
    }
}
fn ridge(points: &[(i32, i32)], x: i32) -> i32 {
    for p in points.windows(2) {
        let ((x1, y1), (x2, y2)) = (p[0], p[1]);
        if x <= x2 {
            return y1 + (x - x1) * (y2 - y1) / (x2 - x1);
        }
    }
    points.last().unwrap().1
}
fn landscape() {
    let mut a = Art::new(W, H);
    let (sunx, suny) = (412, 218);
    let sky = [
        (0, 0x10111f),
        (85, 0x131426),
        (136, 0x1c1a39),
        (170, 0x332652),
        (196, 0x643c73),
        (219, 0xb45683),
        (237, 0xff876e),
        (256, 0xffb276),
    ];
    for y in 0..H {
        for x in 0..W {
            let dx = (x - sunx) as f32;
            let dy = (y - suny) as f32;
            let d = (dx * dx + dy * dy).sqrt();
            let mut col = grad(y, &sky);
            col = mix(col, 0xff7862, 0.46 * (-d * d / 4800.).exp());
            col = mix(col, 0xffba78, 0.4 * (-(d - 22.).abs() / 9.).exp());
            if d < 23. {
                col = grad(y, &[(194, 0xfff5bc), (218, 0xffd18b), (241, 0xff896c)]);
            }
            a.dot(x, y, col)
        }
    }
    for _ in 0..267 {
        let x = n(W);
        let y = n(197);
        a.glow(
            x,
            y,
            0xffe6d1,
            (rnd().powi(2) * 0.63 + 0.11) * (0.52 + 0.48 * x as f32 / W as f32),
        )
    }
    for (x, y, r) in [
        (291, 67, 2),
        (510, 93, 2),
        (458, 33, 1),
        (355, 136, 1),
        (163, 168, 1),
        (46, 104, 1),
        (394, 92, 1),
        (232, 124, 1),
        (324, 23, 1),
    ] {
        a.star(x, y, r, 0xffdeb5)
    }
    for (x, y, l) in [(369, 72, 36), (492, 130, 18), (218, 161, 13)] {
        for k in 0..l {
            a.glow(
                x + k,
                y - k / 2,
                0xffc7bb,
                (1. - k as f32 / l as f32).powi(2) * 0.78,
            )
        }
    }
    // Broken, horizontal cloud banks with light-catching lower edges.
    for (cx, cy, w) in [
        (495, 181, 70),
        (543, 201, 37),
        (244, 175, 41),
        (282, 193, 65),
        (76, 178, 89),
        (146, 207, 59),
        (349, 219, 41),
        (445, 227, 36),
        (306, 232, 56),
        (384, 211, 18),
        (475, 212, 24),
    ] {
        for _ in 0..w * 2 {
            let dx = n(w * 2) - w;
            let x = cx + dx;
            let y = cy - n(((w - dx.abs()) / 6).max(1)) + n(3);
            for j in 0..(n(12) + 1) {
                a.glow(
                    x + j,
                    y,
                    if y > cy { 0xff9576 } else { 0xa05388 },
                    if y > cy { 0.22 } else { 0.12 },
                )
            }
        }
    }
    // Multiple planes of atmospheric perspective.
    type Hill<'a> = (&'a [(i32, i32)], Color, Color);
    let hills: [Hill; 4] = [
        (
            &[
                (0, 191),
                (56, 217),
                (130, 199),
                (222, 231),
                (272, 219),
                (304, 230),
                (329, 224),
                (366, 236),
                (383, 232),
                (414, 242),
                (463, 220),
                (477, 222),
                (520, 207),
                (560, 209),
            ],
            0x844478,
            0xf98b83,
        ),
        (
            &[
                (0, 215),
                (83, 197),
                (145, 223),
                (212, 207),
                (252, 221),
                (280, 210),
                (290, 211),
                (337, 235),
                (360, 239),
                (421, 247),
                (451, 232),
                (470, 227),
                (505, 211),
                (560, 200),
            ],
            0x4a346a,
            0xaf5c87,
        ),
        (
            &[
                (0, 180),
                (38, 198),
                (65, 193),
                (124, 212),
                (163, 210),
                (227, 228),
                (249, 224),
                (285, 230),
                (332, 242),
                (375, 251),
                (411, 254),
                (447, 245),
                (476, 231),
                (511, 230),
                (560, 218),
            ],
            0x302756,
            0x623d74,
        ),
        (
            &[
                (0, 202),
                (40, 224),
                (91, 229),
                (134, 240),
                (169, 229),
                (205, 232),
                (224, 238),
                (269, 239),
                (294, 248),
                (345, 256),
                (374, 263),
                (415, 264),
                (445, 254),
                (485, 246),
                (532, 232),
                (560, 233),
            ],
            0x201b40,
            0x3d2b58,
        ),
    ];
    for (i, (points, dark, light)) in hills.iter().enumerate() {
        let mut noise = 0.;
        for x in 0..W {
            noise = noise * 0.87 + (rnd() - 0.5) * 2.45;
            let top = ridge(points, x) + noise as i32;
            for y in top..262 {
                let t = (((y - 211) as f32 / 51.).clamp(0., 1.)).powi(2);
                let lit = (1. - (x - sunx).abs() as f32 / 150.).max(0.);
                let col = mix(
                    mix(*dark, *light, t),
                    0xff9275,
                    lit * (3 - i) as f32 * 0.095,
                );
                a.dot(x, y, col);
            }
            if i >= 2 && top < 256 && n(4) == 0 {
                a.pine(x, top + 1, 2 + n(2 + i as i32), a.get(x, top))
            }
        }
    }
    // Lake and light ripples.
    for y in 262..H {
        for x in 0..W {
            let t = (y - 262) as f32 / 58.;
            let d = (x - sunx).abs() as f32;
            let c = mix(0x432852, 0x151630, t);
            let c = mix(c, 0xf47683, (1. - t) * 0.82 * (-d * d / 8200.).exp());
            a.dot(x, y, c)
        }
        for _ in 0..67 {
            let x = n(W);
            let len = 1 + n(12);
            let c = if n(2) == 0 { 0xff9982 } else { 0x251636 };
            for j in 0..len {
                a.glow(x + j, y, c, rnd() * 0.24)
            }
        }
        for _ in 0..4 {
            let x = sunx + n(29) - 14 + n(17) - 8;
            let len = 2 + n(13);
            let t = 1. - (y - 262) as f32 / 58.;
            for j in 0..len {
                a.glow(x + j - 5, y, 0xffcf87, t * rnd() * 0.85)
            }
        }
    }
    for _ in 0..100 {
        let x = if n(2) == 0 { 264 + n(82) } else { 439 + n(60) };
        let y = 255 + n(6);
        a.glow(x, y, 0xffba76, rnd());
        a.glow(x, 264 + n(5), 0xffa46e, 0.42)
    }
    let shore = [
        (0, 217),
        (95, 243),
        (122, 254),
        (170, 248),
        (248, 263),
        (309, 270),
        (366, 271),
        (348 + 26, 280),
        (429, 287),
        (445, 276),
        (462, 273),
        (473, 263),
        (506, 261),
        (533, 244),
        (560, 238),
    ];
    let ink = 0x130f27;
    for x in 0..W {
        let y = ridge(&shore, x) + n(3);
        if !(371..440).contains(&x) {
            let end = if x > 276 && x < 493 {
                y + 5 + n(3)
            } else {
                H - y + 320
            };
            a.rect(x, y, 1, end - y, ink);
            if !(320..=503).contains(&x) {
                a.pine(
                    x,
                    y + 2,
                    3 + n(if x > 190 && x < 520 { 9 } else { 21 }),
                    ink,
                )
            }
        }
    }
    // A shrine gate silhouetted on the far bank.
    let (x, y) = (480, 263);
    for dx in [-10i32, 10] {
        for h in 0..34 {
            a.rect(x + dx + dx.signum() * ((34 - h) / 16) - 2, y - h, 4, 1, ink)
        }
        a.rect(x + dx - 5, y - 3, 10, 4, ink);
        a.rect(x + dx - 3, y - 27, 6, 2, ink);
    }
    a.rect(x - 17, y - 25, 35, 2, ink);
    a.rect(x - 16, y - 33, 33, 3, ink);
    a.rect(x - 2, y - 31, 5, 7, ink);
    for i in -21i32..22 {
        let k = (i.abs() - 11).max(0);
        a.rect(x + i, y - 35 - k * k / 31, 1, 3, ink);
        a.dot(x + i, y - 36 - k * k / 31, 0x8c4362)
    }
    for off in [-15, 15] {
        a.rect(x + off, y - 24, 1, 5, ink);
        a.rect(x + off - 1, y - 20, 3, 4, 0xff9b5c);
        a.dot(x + off, y - 19, 0xffeb94);
        a.rect(x + off - 1, y - 16, 3, 1, ink)
    }
    for x in 0..W {
        let y = ridge(
            &[
                (0, 243),
                (105, 262),
                (146, 277),
                (189, 276),
                (263, 293),
                (305, 291),
                (356, 311),
                (426, 331),
                (458, 312),
                (489, 309),
                (519, 288),
                (560, 272),
            ],
            x,
        ) + n(5);
        a.rect(x, y, 1, H - y, 0x0c0d1a);
        if n(4) == 0 {
            a.pine(
                x,
                y + 3,
                n(if x > 255 && x < 520 { 12 } else { 39 }) + 6,
                0x0c0d1a,
            )
        }
    }
    for (x, y, h) in [
        (8, 265, 99),
        (31, 283, 80),
        (55, 289, 109),
        (84, 279, 63),
        (144, 302, 62),
        (181, 309, 52),
        (236, 316, 40),
        (297, 317, 32),
        (522, 296, 77),
        (547, 277, 103),
        (558, 304, 81),
    ] {
        a.pine(x, y, h, 0x0c0d1a)
    }
    // Keep the left side of the shell quiet.
    for x in 0..W {
        for y in 0..H {
            let t = (1. - x as f32 / 439.).max(0.);
            a.glow(x, y, 0x111124, t * t * 0.69)
        }
    }
    a.0.save("ui/art/sundown.png").unwrap();
    // Remap the same landscape with independent luminance ramps.
    for (name, palette) in [
        (
            "glacier",
            [
                0x071120, 0x0c192a, 0x112743, 0x23406a, 0x346399, 0x4e9dbf, 0x8ae4ec, 0xe2fcff,
            ],
        ),
        (
            "canopy",
            [
                0x081419, 0x0e1b22, 0x113132, 0x1e4846, 0x3e7560, 0x8daf79, 0xffcf87, 0xfff2c2,
            ],
        ),
        (
            "orchid",
            [
                0x140f21, 0x1c152d, 0x292047, 0x4a2e78, 0x8048b4, 0xc678c7, 0xffaed2, 0xffebc1,
            ],
        ),
    ] {
        let ramp = std::array::from_fn::<_, 8, _>(|i| {
            ([10, 18, 32, 54, 83, 120, 168, 225][i], palette[i])
        });
        let mut other = Art::new(W, H);
        for x in 0..W {
            for y in 0..H {
                let c = a.get(x, y);
                let lum = ((c >> 16) * 28 + ((c >> 8) & 255) * 60 + (c & 255) * 12) / 100;
                other.dot(x, y, grad(lum as i32, &ramp))
            }
        }
        other.0.save(format!("ui/art/{name}.png")).unwrap();
    }
}
fn main() {
    landscape();
    fox();
}
fn fox() {
    let mut a = Art::new(48, 42);
    let line = 0x23192d;
    let red = 0xd35042;
    let orange = 0xff803f;
    let gold = 0xffae57;
    let ivory = 0xfff2cc;
    let cream = 0xffcc97;
    let brown = 0x683643;
    let peach = 0xff9474;
    // Fluffy tail curled to the left.
    let mut poly = |rows: &[(i32, i32, i32)], c| {
        for win in rows.windows(2) {
            let ((y, x, r), (yy, xx, rr)) = (win[0], win[1]);
            for j in y..yy {
                let l = x + ((xx - x) as f32 * (j - y) as f32 / (yy - y) as f32).round() as i32;
                let right = r + ((rr - r) as f32 * (j - y) as f32 / (yy - y) as f32).round() as i32;
                a.rect(l, j, right - l + 1, 1, c)
            }
        }
    };
    poly(
        &[
            (13, 6, 7),
            (15, 4, 9),
            (19, 2, 12),
            (23, 1, 16),
            (28, 2, 19),
            (31, 3, 24),
            (34, 5, 27),
            (37, 10, 28),
            (39, 15, 27),
            (40, 18, 24),
        ],
        line,
    );
    poly(
        &[
            (14, 6, 6),
            (18, 4, 10),
            (21, 3, 13),
            (23, 2, 15),
            (27, 3, 21),
            (31, 4, 24),
            (34, 7, 25),
            (36, 11, 26),
            (38, 15, 25),
            (39, 18, 24),
        ],
        red,
    );
    poly(
        &[
            (14, 6, 6),
            (18, 4, 10),
            (21, 3, 13),
            (23, 2, 15),
            (28, 4, 20),
            (32, 7, 21),
            (34, 10, 23),
            (36, 17, 21),
        ],
        orange,
    );
    poly(
        &[
            (14, 6, 6),
            (18, 4, 10),
            (21, 3, 13),
            (23, 2, 13),
            (24, 3, 10),
            (26, 3, 6),
            (29, 4, 4),
        ],
        cream,
    );
    poly(
        &[
            (14, 6, 6),
            (18, 4, 10),
            (21, 3, 12),
            (22, 4, 9),
            (24, 4, 6),
            (26, 4, 4),
        ],
        ivory,
    );
    // Body.
    poly(
        &[
            (19, 26, 34),
            (26, 20, 36),
            (34, 15, 37),
            (38, 16, 39),
            (40, 18, 38),
        ],
        line,
    );
    poly(
        &[
            (21, 26, 32),
            (27, 21, 35),
            (34, 16, 36),
            (38, 17, 35),
            (39, 20, 34),
        ],
        red,
    );
    poly(
        &[(23, 26, 31), (28, 21, 34), (34, 17, 31), (37, 19, 29)],
        orange,
    );
    poly(
        &[(28, 21, 23), (30, 19, 24), (32, 18, 20), (35, 17, 17)],
        gold,
    );
    poly(
        &[(24, 24, 35), (29, 26, 36), (33, 29, 35), (37, 31, 32)],
        cream,
    );
    poly(
        &[(26, 26, 35), (29, 27, 36), (32, 31, 35), (35, 32, 32)],
        ivory,
    );
    for k in [27, 35] {
        poly(
            &[
                (31, k - 2, k + 1),
                (36, k - 2, k + 2),
                (38, k - 3, k + 3),
                (40, k - 3, k + 3),
            ],
            line,
        );
        poly(
            &[
                (31, k - 2, k + 1),
                (34, k - 1, k + 1),
                (37, k - 1, k + 1),
                (38, k - 2, k + 2),
                (39, k - 2, k + 2),
            ],
            brown,
        );
        poly(
            &[(30, k - 2, k + 1), (33, k - 1, k + 1), (35, k, k + 1)],
            orange,
        );
    }
    // Ears and forehead.
    poly(
        &[
            (2, 17, 18),
            (4, 16, 21),
            (9, 16, 27),
            (15, 17, 27),
            (17, 18, 25),
        ],
        line,
    );
    poly(&[(2, 38, 39), (4, 35, 40), (9, 30, 41), (16, 32, 40)], line);
    poly(
        &[(3, 18, 18), (6, 17, 22), (10, 17, 26), (15, 18, 25)],
        gold,
    );
    poly(&[(3, 39, 39), (8, 33, 40), (14, 32, 39)], orange);
    poly(&[(6, 19, 19), (9, 18, 22), (15, 19, 24)], brown);
    poly(&[(6, 38, 38), (10, 34, 39), (15, 33, 38)], brown);
    poly(&[(8, 19, 19), (12, 19, 22), (15, 20, 21)], peach);
    poly(&[(9, 37, 37), (12, 35, 38), (14, 36, 37)], peach);
    poly(
        &[
            (8, 25, 33),
            (10, 22, 36),
            (14, 17, 40),
            (17, 16, 41),
            (20, 13, 44),
            (21, 15, 43),
            (23, 14, 44),
            (26, 19, 40),
            (28, 24, 36),
            (29, 27, 34),
        ],
        line,
    );
    poly(
        &[
            (9, 25, 33),
            (11, 22, 36),
            (14, 18, 39),
            (18, 17, 40),
            (20, 15, 42),
            (22, 17, 41),
            (23, 16, 42),
            (26, 21, 38),
            (28, 26, 34),
        ],
        orange,
    );
    poly(
        &[(9, 25, 33), (11, 22, 34), (13, 20, 24), (16, 18, 18)],
        gold,
    );
    poly(
        &[
            (19, 16, 19),
            (20, 15, 23),
            (23, 17, 28),
            (24, 18, 28),
            (26, 21, 30),
            (28, 26, 33),
        ],
        cream,
    );
    poly(
        &[(20, 17, 23), (22, 19, 26), (24, 22, 29), (26, 26, 30)],
        ivory,
    );
    poly(
        &[
            (19, 40, 41),
            (21, 37, 41),
            (23, 34, 42),
            (26, 33, 38),
            (28, 32, 34),
        ],
        ivory,
    );
    poly(
        &[(21, 29, 33), (23, 26, 36), (26, 24, 38), (28, 27, 34)],
        ivory,
    );
    a.rect(29, 9, 4, 1, gold);
    a.rect(26, 10, 4, 1, 0xffcc72);
    a.rect(30, 10, 1, 1, 0xffcc72);
    for i in [24, 36] {
        a.rect(i - 1, 17, 3, 4, line);
        a.rect(i, 16, 1, 6, line);
        a.dot(i - 1, 17, ivory);
        a.rect(i - 1, 14, 2, 1, ivory);
        a.rect(i - 1, 21, 3, 1, peach);
    }
    a.rect(29, 21, 4, 1, line);
    a.rect(30, 22, 2, 1, line);
    a.rect(30, 23, 1, 1, brown);
    a.rect(28, 24, 2, 1, brown);
    a.rect(31, 24, 2, 1, brown);
    for (x, y, c) in [
        (7, 6, 0xffbf73),
        (44, 12, 0xff9880),
        (43, 31, 0xffbd60),
        (12, 13, 0xff9484),
    ] {
        let r = if x == 7 || x == 43 { 2 } else { 1 };
        a.rect(x - r, y, 1 + r * 2, 1, c);
        a.rect(x, y - r, 1, 1 + r * 2, c);
        a.dot(x, y, ivory)
    }
    a.0.save("ui/art/fox.png").unwrap();
    let mut icon = Art::new(1024, 1024);
    for i in 0..824 {
        for j in 0..824 {
            let dx = (i - 412i32).abs() as f32 / 412.;
            let dy = (j - 412i32).abs() as f32 / 412.;
            let f = dx.powi(5) + dy.powi(5);
            if f < 1. {
                let c = grad(j, &[(0, 0x4b3866), (462, 0x282042), (824, 0x17162d)]);
                icon.dot(
                    i + 100,
                    j + 100,
                    if f > 0.96 { mix(c, ivory, 0.18) } else { c },
                );
            }
        }
    }
    for (x, y, p) in a.0.enumerate_pixels() {
        if p[3] > 0 {
            icon.rect(
                x as i32 * 16 + 128,
                y as i32 * 16 + 164,
                16,
                16,
                u32::from_be_bytes([0, p[0], p[1], p[2]]),
            )
        }
    }
    icon.0.save("resources/icon.png").unwrap();
}
