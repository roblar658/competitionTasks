use std::io::{self, Read, Write};

struct Scanner<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn next_i64(&mut self) -> Option<i64> {
        let len = self.buf.len();
        while self.pos < len && self.buf[self.pos] <= b' ' {
            self.pos += 1;
        }
        if self.pos >= len {
            return None;
        }
        let mut neg = false;
        if self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        } else if self.buf[self.pos] == b'+' {
            self.pos += 1;
        }
        let mut val: i64 = 0;
        while self.pos < len && self.buf[self.pos] > b' ' {
            val = val * 10 + (self.buf[self.pos] - b'0') as i64;
            self.pos += 1;
        }
        Some(if neg { -val } else { val })
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let mut sc = Scanner::new(&input);

    let n = match sc.next_i64() {
        Some(v) => v as usize,
        None => return,
    };
    let eps = sc.next_i64().unwrap() as i128;
    let mut y = Vec::with_capacity(n);
    for _ in 0..n {
        y.push(sc.next_i64().unwrap() as i128);
    }

    let mut starts: Vec<usize> = Vec::new();

    if eps == 0 {
        let mut l = 0usize;
        while l < n {
            starts.push(l);
            if l + 1 >= n {
                break;
            }
            let dy = y[l + 1] - y[l];
            let mut py = y[l + 1];
            let mut r = l + 2;
            while r < n && y[r] - py == dy {
                py = y[r];
                r += 1;
            }
            l = r;
        }
    } else {
        let mut ux = vec![0i128; n];
        let mut uy = vec![0i128; n];
        let mut lx = vec![0i128; n];
        let mut ly = vec![0i128; n];
        let mut l = 0usize;

        while l < n {
            starts.push(l);
            if l + 1 >= n {
                break;
            }

            let li = l as i128;
            let yl = y[l];
            let yl1 = y[l + 1];
            let u0y = yl + eps;
            let l0y = yl - eps;
            let u1y = yl1 + eps;
            let l1y = yl1 - eps;

            ux[0] = li;
            uy[0] = u0y;
            ux[1] = li + 1;
            uy[1] = u1y;
            let mut uh = 0usize;
            let mut ut = 1usize;

            lx[0] = li;
            ly[0] = l0y;
            lx[1] = li + 1;
            ly[1] = l1y;
            let mut lh = 0usize;
            let mut lt = 1usize;

            let mut min_y0 = u0y;
            let mut min_dx: i128 = 1;
            let mut min_dy = l1y - u0y;
            let mut min_e = eps;
            let mut min_rhs = min_dy;

            let mut max_y0 = l0y;
            let mut max_dx: i128 = 1;
            let mut max_dy = u1y - l0y;
            let mut max_e = eps;
            let mut max_rhs = max_dy;

            let mut r = l + 2;
            while r < n {
                let ri = r as i128;
                let yr = y[r];
                min_rhs += min_dy;
                max_rhs += max_dy;

                let d1 = min_dx * (yr - min_y0) - min_rhs;
                if d1 < -min_e {
                    break;
                }
                let d2 = max_dx * (yr - max_y0) - max_rhs;
                if d2 > max_e {
                    break;
                }

                let un_y = yr + eps;
                let ln_y = yr - eps;

                if d1 > min_e {
                    while uh < ut
                        && (ux[uh + 1] - ux[uh]) * (ln_y - uy[uh])
                            - (uy[uh + 1] - uy[uh]) * (ri - ux[uh])
                            >= 0
                    {
                        uh += 1;
                    }
                    let min_x0 = ux[uh];
                    min_y0 = uy[uh];
                    min_dx = ri - min_x0;
                    min_dy = ln_y - min_y0;
                    min_e = min_dx * eps;
                    min_rhs = min_dy * min_dx;
                }

                if d2 < -max_e {
                    while lh < lt
                        && (lx[lh + 1] - lx[lh]) * (un_y - ly[lh])
                            - (ly[lh + 1] - ly[lh]) * (ri - lx[lh])
                            <= 0
                    {
                        lh += 1;
                    }
                    let max_x0 = lx[lh];
                    max_y0 = ly[lh];
                    max_dx = ri - max_x0;
                    max_dy = un_y - max_y0;
                    max_e = max_dx * eps;
                    max_rhs = max_dy * max_dx;
                }

                while ut > uh
                    && (ux[ut] - ux[ut - 1]) * (un_y - uy[ut - 1])
                        - (uy[ut] - uy[ut - 1]) * (ri - ux[ut - 1])
                        <= 0
                {
                    ut -= 1;
                }
                ut += 1;
                ux[ut] = ri;
                uy[ut] = un_y;

                while lt > lh
                    && (lx[lt] - lx[lt - 1]) * (ln_y - ly[lt - 1])
                        - (ly[lt] - ly[lt - 1]) * (ri - lx[lt - 1])
                        >= 0
                {
                    lt -= 1;
                }
                lt += 1;
                lx[lt] = ri;
                ly[lt] = ln_y;

                r += 1;
            }
            l = r;
        }
    }

    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    writeln!(out, "{}", starts.len()).unwrap();
    for (i, &st) in starts.iter().enumerate() {
        if i > 0 {
            out.write_all(b" ").unwrap();
        }
        write!(out, "{}", st).unwrap();
    }
    out.write_all(b"\n").unwrap();
}
