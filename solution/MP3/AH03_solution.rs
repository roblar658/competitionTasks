use std::f64::consts::PI;
use std::io::{self, Read, Write};

struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    #[inline]
    fn next_i64(&mut self) -> i64 {
        let len = self.bytes.len();
        while self.pos < len && self.bytes[self.pos] <= b' ' {
            self.pos += 1;
        }
        let mut sign = 1i64;
        if self.pos < len && self.bytes[self.pos] == b'-' {
            sign = -1;
            self.pos += 1;
        }
        let mut val = 0i64;
        while self.pos < len && self.bytes[self.pos] > b' ' {
            val = val * 10 + (self.bytes[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        val * sign
    }
}

struct LeeTables {
    inv2cos4: [f64; 2],
    inv2cos8: [f64; 4],
    inv2cos16: [f64; 8],
    inv2cos32: [f64; 16],
}

impl LeeTables {
    fn new() -> Self {
        let mut inv2cos4 = [0.0; 2];
        for k in 0..2 {
            inv2cos4[k] = 0.5 / ((2 * k + 1) as f64 * PI / 8.0).cos();
        }
        let mut inv2cos8 = [0.0; 4];
        for k in 0..4 {
            inv2cos8[k] = 0.5 / ((2 * k + 1) as f64 * PI / 16.0).cos();
        }
        let mut inv2cos16 = [0.0; 8];
        for k in 0..8 {
            inv2cos16[k] = 0.5 / ((2 * k + 1) as f64 * PI / 32.0).cos();
        }
        let mut inv2cos32 = [0.0; 16];
        for k in 0..16 {
            inv2cos32[k] = 0.5 / ((2 * k + 1) as f64 * PI / 64.0).cos();
        }
        Self {
            inv2cos4,
            inv2cos8,
            inv2cos16,
            inv2cos32,
        }
    }
}

#[inline(always)]
fn dct3_2(x: [f64; 2]) -> [f64; 2] {
    let o = x[1] * std::f64::consts::FRAC_1_SQRT_2;
    [x[0] + o, x[0] - o]
}

#[inline(always)]
fn dct3_4(x: [f64; 4], t: &LeeTables) -> [f64; 4] {
    let e = dct3_2([x[0], x[2]]);
    let o = dct3_2([x[1], x[3] + x[1]]);
    let o0 = o[0] * t.inv2cos4[0];
    let o1 = o[1] * t.inv2cos4[1];
    [e[0] + o0, e[1] + o1, e[1] - o1, e[0] - o0]
}

#[inline(always)]
fn dct3_8(x: [f64; 8], t: &LeeTables) -> [f64; 8] {
    let e = dct3_4([x[0], x[2], x[4], x[6]], t);
    let o = dct3_4([x[1], x[3] + x[1], x[5] + x[3], x[7] + x[5]], t);
    let mut out = [0.0; 8];
    for k in 0..4 {
        let ok = o[k] * t.inv2cos8[k];
        out[k] = e[k] + ok;
        out[7 - k] = e[k] - ok;
    }
    out
}

#[inline(always)]
fn dct3_16(x: [f64; 16], t: &LeeTables) -> [f64; 16] {
    let mut ev = [0.0; 8];
    let mut od = [0.0; 8];
    for m in 0..8 {
        ev[m] = x[m << 1];
    }
    od[0] = x[1];
    for m in 1..8 {
        od[m] = x[(m << 1) + 1] + x[(m << 1) - 1];
    }
    let e = dct3_8(ev, t);
    let o = dct3_8(od, t);
    let mut out = [0.0; 16];
    for k in 0..8 {
        let ok = o[k] * t.inv2cos16[k];
        out[k] = e[k] + ok;
        out[15 - k] = e[k] - ok;
    }
    out
}

#[inline(always)]
fn dct3_32(x: &[f64; 32], t: &LeeTables) -> [f64; 32] {
    let mut ev = [0.0; 16];
    let mut od = [0.0; 16];
    for m in 0..16 {
        ev[m] = x[m << 1];
    }
    od[0] = x[1];
    for m in 1..16 {
        od[m] = x[(m << 1) + 1] + x[(m << 1) - 1];
    }
    let e = dct3_16(ev, t);
    let o = dct3_16(od, t);
    let mut out = [0.0; 32];
    for k in 0..16 {
        let ok = o[k] * t.inv2cos32[k];
        out[k] = e[k] + ok;
        out[31 - k] = e[k] - ok;
    }
    out
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    if input.is_empty() {
        return;
    }
    let mut sc = Scanner::new(&input);

    let f_cnt = sc.next_i64() as usize;
    let scale = sc.next_i64() as f64;

    let mut c = [0.0f64; 512];
    for ci in &mut c {
        *ci = sc.next_i64() as f64;
    }

    // Reversed contiguous PCM buffer: frame f's FIFO X[0..512] is r_buf[off..off+512]
    // where off = 32 * (F - 1 - f), padded with 480 trailing zeros!
    let mut r_buf = vec![0.0f64; 32 * f_cnt + 480];
    for f in 0..f_cnt {
        let base = 32 * (f_cnt - 1 - f);
        for k in 0..32 {
            r_buf[base + 31 - k] = sc.next_i64() as f64;
        }
    }

    let tables = LeeTables::new();
    let mut energy = [0.0f64; 32];
    let mut y = [0.0f64; 64];
    let mut z = [0.0f64; 32];

    for f in 0..f_cnt {
        let off = 32 * (f_cnt - 1 - f);
        let x = &r_buf[off..off + 512];

        for k in 0..64 {
            if k == 48 {
                continue;
            }
            y[k] = c[k] * x[k]
                + c[k + 64] * x[k + 64]
                + c[k + 128] * x[k + 128]
                + c[k + 192] * x[k + 192]
                + c[k + 256] * x[k + 256]
                + c[k + 320] * x[k + 320]
                + c[k + 384] * x[k + 384]
                + c[k + 448] * x[k + 448];
        }

        z[0] = y[16];
        for r in 1..=16 {
            z[r] = y[16 + r] + y[16 - r];
        }
        for r in 17..32 {
            z[r] = y[16 + r] - y[80 - r];
        }

        let s = dct3_32(&z, &tables);
        for i in 0..32 {
            energy[i] += s[i] * s[i];
        }
    }

    let inv_scale = 1.0 / scale;
    let mut e_out = [0i64; 32];
    let mut peak_band = 0usize;
    let mut peak_val = i64::MIN;
    let mut total_energy = 0i64;
    for i in 0..32 {
        let ei = (energy[i] * inv_scale).round() as i64;
        e_out[i] = ei;
        total_energy += ei;
        if ei > peak_val {
            peak_val = ei;
            peak_band = i;
        }
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..32 {
        if i > 0 {
            write!(out, " ").unwrap();
        }
        write!(out, "{}", e_out[i]).unwrap();
    }
    writeln!(out).unwrap();
    writeln!(out, "{} {}", peak_band, total_energy).unwrap();
}
