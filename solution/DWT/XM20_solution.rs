use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let n: usize = it.next().unwrap().parse().unwrap();
    let levels: usize = it.next().unwrap().parse().unwrap();
    let delta: i64 = it.next().unwrap().parse().unwrap();
    let mut orig = Vec::with_capacity(n);
    for _ in 0..n {
        orig.push(it.next().unwrap().parse::<i64>().unwrap());
    }

    let mut s = orig.clone();
    let mut details: Vec<Vec<i64>> = Vec::with_capacity(levels);
    let mut lens: Vec<usize> = Vec::with_capacity(levels);
    let mut nonzero = 0usize;

    for _ in 0..levels {
        let m = s.len();
        lens.push(m);
        let e = (m + 1) >> 1;
        let o = m >> 1;
        let mut ev = Vec::with_capacity(e);
        let mut d = Vec::with_capacity(o);
        for i in 0..e {
            ev.push(s[i << 1]);
        }
        for i in 0..o {
            let sr = if i + 1 < e { ev[i + 1] } else { ev[e - 1] };
            d.push(s[(i << 1) | 1] - ((ev[i] + sr) >> 1));
        }
        for i in 0..e {
            let dl = if i == 0 { d[0] } else { d[i - 1] };
            let dr = if i < o { d[i] } else { d[o - 1] };
            ev[i] += (dl + dr + 2) >> 2;
        }

        if delta == 1 {
            for &c in &d {
                if c != 0 {
                    nonzero += 1;
                }
            }
        } else {
            for c in d.iter_mut() {
                let q = *c / delta;
                if q != 0 {
                    nonzero += 1;
                }
                *c = q * delta;
            }
        }
        details.push(d);
        s = ev;
    }

    if delta == 1 {
        let out = format!("{} 0\n", nonzero);
        io::stdout().lock().write_all(out.as_bytes()).unwrap();
        return;
    }

    for lvl in (0..levels).rev() {
        let m = lens[lvl];
        let e = (m + 1) >> 1;
        let o = m >> 1;
        let d = &mut details[lvl];
        for i in 0..e {
            let dl = if i == 0 { d[0] } else { d[i - 1] };
            let dr = if i < o { d[i] } else { d[o - 1] };
            s[i] -= (dl + dr + 2) >> 2;
        }
        for i in 0..o {
            let sr = if i + 1 < e { s[i + 1] } else { s[e - 1] };
            d[i] += (s[i] + sr) >> 1;
        }
        let mut rec = vec![0i64; m];
        for i in 0..e {
            rec[i << 1] = s[i];
        }
        for i in 0..o {
            rec[(i << 1) | 1] = d[i];
        }
        s = rec;
    }

    let mut sse = 0i128;
    for (&x, &xh) in orig.iter().zip(s.iter()) {
        let diff = (x as i128) - (xh as i128);
        sse += diff * diff;
    }

    let out = format!("{} {}\n", nonzero, sse);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
