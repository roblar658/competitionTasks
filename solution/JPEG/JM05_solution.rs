use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    #[inline]
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    #[inline]
    fn next_i32(&mut self) -> i32 {
        let b = self.buf;
        let n = b.len();
        let mut i = self.pos;
        while i < n && b[i] <= b' ' {
            i += 1;
        }
        let mut neg = false;
        if i < n && b[i] == b'-' {
            neg = true;
            i += 1;
        }
        let mut v = 0i32;
        while i < n && b[i] > b' ' {
            v = v * 10 + (b[i] - b'0') as i32;
            i += 1;
        }
        self.pos = i;
        if neg { -v } else { v }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let mr = sc.next_i32() as usize;
    let mc = sc.next_i32() as usize;
    let r0 = sc.next_i32() as usize;
    let r1 = sc.next_i32() as usize;
    let c0 = sc.next_i32() as usize;
    let c1 = sc.next_i32() as usize;

    let mut l_tab = [0i64; 12];
    for x in l_tab.iter_mut() {
        *x = sc.next_i32() as i64;
    }

    let mut cost = [0i64; 4096];
    cost[2048] = l_tab[0];
    for s in 1..12usize {
        let c = l_tab[s] + s as i64;
        let lo = 1usize << (s - 1);
        let hi = (1usize << s).min(2047);
        for d in lo..hi {
            cost[2048 + d] = c;
            cost[2048 - d] = c;
        }
    }

    // Single O(1)-RAM streaming pass over all MR * MC MCUs
    let mut orig_bits: i64 = 0;
    let mut crop_bits: i64 = 0;

    let mut pred_y: i32 = 0;
    let mut pred_cb: i32 = 0;
    let mut pred_cr: i32 = 0;

    let mut crop_pred_y: i32 = 0;
    let mut crop_pred_cb: i32 = 0;
    let mut crop_pred_cr: i32 = 0;

    let mut first_mcu = [0i32; 6];
    let mut last_mcu = [0i32; 6];

    for r in 0..mr {
        let in_r = r >= r0 && r < r1;
        for c in 0..mc {
            let dy0 = sc.next_i32();
            let dy1 = sc.next_i32();
            let dy2 = sc.next_i32();
            let dy3 = sc.next_i32();
            let dcb = sc.next_i32();
            let dcr = sc.next_i32();

            let c_y123 = cost[(dy1 + 2048) as usize]
                + cost[(dy2 + 2048) as usize]
                + cost[(dy3 + 2048) as usize];
            orig_bits += c_y123
                + cost[(dy0 + 2048) as usize]
                + cost[(dcb + 2048) as usize]
                + cost[(dcr + 2048) as usize];

            let y0 = pred_y + dy0;
            let y3 = y0 + dy1 + dy2 + dy3;
            pred_y = y3;
            pred_cb += dcb;
            pred_cr += dcr;

            if in_r && c >= c0 && c < c1 {
                let ny0 = y0 - crop_pred_y;
                let ncb = pred_cb - crop_pred_cb;
                let ncr = pred_cr - crop_pred_cr;
                crop_pred_y = y3;
                crop_pred_cb = pred_cb;
                crop_pred_cr = pred_cr;

                crop_bits += c_y123
                    + cost[(ny0 + 2048) as usize]
                    + cost[(ncb + 2048) as usize]
                    + cost[(ncr + 2048) as usize];

                if r == r0 && c == c0 {
                    first_mcu = [ny0, dy1, dy2, dy3, ncb, ncr];
                }
                if r == r1 - 1 && c == c1 - 1 {
                    last_mcu = [ny0, dy1, dy2, dy3, ncb, ncr];
                }
            }
        }
    }

    let out = format!(
        "{} {}\n{} {} {} {} {} {}\n{} {} {} {} {} {}\n",
        orig_bits,
        crop_bits,
        first_mcu[0],
        first_mcu[1],
        first_mcu[2],
        first_mcu[3],
        first_mcu[4],
        first_mcu[5],
        last_mcu[0],
        last_mcu[1],
        last_mcu[2],
        last_mcu[3],
        last_mcu[4],
        last_mcu[5],
    );

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(out.as_bytes()).unwrap();
}
