use std::io::{self, Read, Write};

#[inline(always)]
fn push_u64(out: &mut Vec<u8>, mut x: u64) {
    if x == 0 {
        out.push(b'0');
        return;
    }
    let mut tmp = [0u8; 20];
    let mut len = 0usize;
    while x > 0 {
        tmp[len] = b'0' + (x % 10) as u8;
        x /= 10;
        len += 1;
    }
    while len > 0 {
        len -= 1;
        out.push(tmp[len]);
    }
}

fn main() {
    let mut enc_buf = [[0u8; 16]; 4095];
    let mut enc_len = [0u8; 4095];
    let mut enc_s = [0u8; 4095];
    let mut dec_buf = [[0u8; 8]; 4095];
    let mut dec_len = [0u8; 4095];

    for v in -2047i32..=2047i32 {
        let idx = (v + 2047) as usize;
        // Format decimal representation for decode output
        let mut dpos = 0usize;
        let mut av = v;
        if av < 0 {
            dec_buf[idx][dpos] = b'-';
            dpos += 1;
            av = -av;
        }
        if av == 0 {
            dec_buf[idx][dpos] = b'0';
            dpos += 1;
        } else {
            let mut tmp = [0u8; 5];
            let mut tlen = 0usize;
            while av > 0 {
                tmp[tlen] = b'0' + (av % 10) as u8;
                av /= 10;
                tlen += 1;
            }
            while tlen > 0 {
                tlen -= 1;
                dec_buf[idx][dpos] = tmp[tlen];
                dpos += 1;
            }
        }
        dec_buf[idx][dpos] = b'\n';
        dpos += 1;
        dec_len[idx] = dpos as u8;

        // Format JPEG SIZE AMPLITUDE representation for encode output
        if v == 0 {
            enc_buf[idx][..4].copy_from_slice(b"0 -\n");
            enc_len[idx] = 4;
            enc_s[idx] = 0;
        } else {
            let mag = v.unsigned_abs();
            let s = (32 - mag.leading_zeros()) as usize;
            let u = if v > 0 {
                mag
            } else {
                (v + ((1i32 << s) - 1)) as u32
            };
            let mut epos = 0usize;
            if s >= 10 {
                enc_buf[idx][epos] = b'1';
                enc_buf[idx][epos + 1] = b'0' + (s - 10) as u8;
                epos += 2;
            } else {
                enc_buf[idx][epos] = b'0' + s as u8;
                epos += 1;
            }
            enc_buf[idx][epos] = b' ';
            epos += 1;
            for bit in (0..s).rev() {
                enc_buf[idx][epos] = b'0' + ((u >> bit) & 1) as u8;
                epos += 1;
            }
            enc_buf[idx][epos] = b'\n';
            epos += 1;
            enc_len[idx] = epos as u8;
            enc_s[idx] = s as u8;
        }
    }

    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).unwrap();
    let len = buf.len();
    let mut pos = 0usize;

    let skip_ws = |p: &mut usize| {
        while *p < len && buf[*p] <= b' ' {
            *p += 1;
        }
    };

    skip_ws(&mut pos);
    let mut q = 0usize;
    while pos < len && buf[pos] >= b'0' && buf[pos] <= b'9' {
        q = q * 10 + (buf[pos] - b'0') as usize;
        pos += 1;
    }

    let mut out = Vec::with_capacity(len + 64);
    let mut tot_bits: u64 = 0;
    let mut cnt_e: u64 = 0;

    for _ in 0..q {
        skip_ws(&mut pos);
        let op = buf[pos];
        pos += 1;
        skip_ws(&mut pos);
        if op == b'E' {
            let neg = buf[pos] == b'-';
            if neg {
                pos += 1;
            }
            let mut val: i32 = 0;
            while pos < len && buf[pos] >= b'0' && buf[pos] <= b'9' {
                val = val * 10 + (buf[pos] - b'0') as i32;
                pos += 1;
            }
            if neg {
                val = -val;
            }
            let idx = (val + 2047) as usize;
            out.extend_from_slice(&enc_buf[idx][..enc_len[idx] as usize]);
            tot_bits += enc_s[idx] as u64;
            cnt_e += 1;
        } else {
            let mut s: u32 = 0;
            while pos < len && buf[pos] >= b'0' && buf[pos] <= b'9' {
                s = s * 10 + (buf[pos] - b'0') as u32;
                pos += 1;
            }
            skip_ws(&mut pos);
            if s == 0 {
                pos += 1; // '-'
                out.extend_from_slice(b"0\n");
            } else {
                let mut u: u32 = 0;
                for _ in 0..s {
                    u = (u << 1) | ((buf[pos] & 1) as u32);
                    pos += 1;
                }
                let v: i32 = if u >= (1u32 << (s - 1)) {
                    u as i32
                } else {
                    u as i32 - ((1i32 << s) - 1)
                };
                let idx = (v + 2047) as usize;
                out.extend_from_slice(&dec_buf[idx][..dec_len[idx] as usize]);
            }
        }
    }

    push_u64(&mut out, tot_bits);
    out.push(b' ');
    push_u64(&mut out, 11 * cnt_e - tot_bits);
    out.push(b'\n');

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    handle.write_all(&out).unwrap();
}
