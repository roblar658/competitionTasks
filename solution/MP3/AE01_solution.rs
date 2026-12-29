use std::io::{self, Read, Write};

fn main() {
    let mut raw = Vec::new();
    io::stdin().read_to_end(&mut raw).unwrap();

    let mut i = 0usize;
    let len = raw.len();
    while i < len && raw[i] <= b' ' {
        i += 1;
    }
    let mut n = 0usize;
    while i < len && raw[i].is_ascii_digit() {
        n = n * 10 + (raw[i] - b'0') as usize;
        i += 1;
    }
    while i < len && raw[i] <= b' ' {
        i += 1;
    }
    let n2 = n << 1;
    let hx = &raw[i..i + n2];

    let mut hex_val = [0u8; 256];
    let mut d = 0u8;
    while d < 10 {
        hex_val[(b'0' + d) as usize] = d;
        d += 1;
    }
    let mut c = 0u8;
    while c < 6 {
        hex_val[(b'A' + c) as usize] = 10 + c;
        hex_val[(b'a' + c) as usize] = 10 + c;
        c += 1;
    }

    const BITRATES: [u64; 14] = [
        32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
    ];
    const SRS: [u64; 3] = [44100, 48000, 32000];

    let mut flen2 = [0usize; 256];
    let mut bmap = [0u64; 256];
    for b2 in 0..256usize {
        let bi = b2 >> 4;
        let si = (b2 >> 2) & 3;
        if (1..=14).contains(&bi) && si <= 2 {
            let br = BITRATES[bi - 1];
            let fl = ((144000 * br) / SRS[si] + ((b2 >> 1) & 1) as u64) as usize;
            flen2[b2] = fl << 1;
            bmap[b2] = br;
        }
    }

    const FFFA: u32 = u32::from_ne_bytes(*b"FFFA");
    const FFFB: u32 = u32::from_ne_bytes(*b"FFFB");

    let limit2 = n2.saturating_sub(192);
    let mut bad = vec![0u8; n];
    let mut path = Vec::with_capacity(640);

    let mut start2 = 0usize;
    while start2 <= limit2 {
        let w = u32::from_ne_bytes([
            hx[start2],
            hx[start2 + 1],
            hx[start2 + 2],
            hx[start2 + 3],
        ]);
        if (w == FFFB || w == FFFA) && bad[start2 >> 1] == 0 {
            let mut pos2 = start2;
            let mut cnt = 0u64;
            let mut total_br = 0u64;
            let mut mn = u64::MAX;
            let mut mx = 0u64;
            path.clear();

            while pos2 < n2 {
                if pos2 > limit2 || bad[pos2 >> 1] != 0 {
                    break;
                }
                let hw = u32::from_ne_bytes([
                    hx[pos2],
                    hx[pos2 + 1],
                    hx[pos2 + 2],
                    hx[pos2 + 3],
                ]);
                if hw != FFFB && hw != FFFA {
                    break;
                }
                let b2 = ((hex_val[hx[pos2 + 4] as usize] << 4)
                    | hex_val[hx[pos2 + 5] as usize]) as usize;
                let fl2 = flen2[b2];
                if fl2 == 0 {
                    break;
                }
                let nxt2 = pos2 + fl2;
                if nxt2 > n2 {
                    break;
                }
                let br = bmap[b2];
                path.push(pos2 >> 1);
                cnt += 1;
                total_br += br;
                if br < mn {
                    mn = br;
                }
                if br > mx {
                    mx = br;
                }
                pos2 = nxt2;
            }

            if pos2 == n2 && cnt > 0 {
                let mode = if mn == mx { "CBR" } else { "VBR" };
                let avg = (100 * total_br + (cnt >> 1)) / cnt;
                let out = format!("{} {} {} {} {} {}\n", start2 >> 1, cnt, mode, mn, mx, avg);
                io::stdout().write_all(out.as_bytes()).unwrap();
                return;
            }

            bad[start2 >> 1] = 1;
            for &p in &path {
                bad[p] = 1;
            }
        }
        start2 += 2;
    }
}
