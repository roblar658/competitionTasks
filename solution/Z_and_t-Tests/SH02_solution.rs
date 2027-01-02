use std::f64::consts::PI;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

const LOG_SQRT_PI: f64 = 0.5723649429247001;

struct Scanner<'a> {
    s: &'a str,
    b: &'a [u8],
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s,
            b: s.as_bytes(),
            i: 0,
        }
    }

    #[inline]
    fn next_token(&mut self) -> Option<&'a str> {
        let n = self.b.len();
        while self.i < n && self.b[self.i] <= b' ' {
            self.i += 1;
        }
        if self.i >= n {
            return None;
        }
        let start = self.i;
        while self.i < n && self.b[self.i] > b' ' {
            self.i += 1;
        }
        Some(&self.s[start..self.i])
    }

    #[inline]
    fn next_usize(&mut self) -> usize {
        self.next_token().unwrap().parse::<usize>().unwrap()
    }

    #[inline]
    fn next_f64(&mut self) -> f64 {
        self.next_token().unwrap().parse::<f64>().unwrap()
    }
}

#[inline]
fn lgamma(x: f64) -> f64 {
    const COEF: [f64; 9] = [
        0.99999999999980993,
        676.5203681218851,
        -1259.1392167224028,
        771.32342877765313,
        -176.61502916214059,
        12.507343278686905,
        -0.13857109526572012,
        9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    let z = x - 1.0;
    let mut acc = COEF[0];
    for (idx, &c) in COEF.iter().enumerate().skip(1) {
        acc += c / (z + idx as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + acc.ln()
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0_f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < 1e-30 {
        d = 1e-30;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=200 {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 3e-15 {
            break;
        }
    }
    h
}

fn t_pval(t: f64, nu: f64) -> f64 {
    if t == 0.0 {
        return 1.0;
    }
    let a = 0.5 * nu;
    let t2 = t * t;
    let denom = nu + t2;
    let x = nu / denom;
    let y = t2 / denom;
    let lx = if y < 0.5 { (-y).ln_1p() } else { x.ln() };
    let ly = if x < 0.5 { (-x).ln_1p() } else { y.ln() };
    let log_b = lgamma(a) + LOG_SQRT_PI - lgamma(a + 0.5);
    let bt = (a * lx + 0.5 * ly - log_b).exp();
    if x < (a + 1.0) / (a + 2.5) {
        bt * betacf(a, 0.5, x) / a
    } else {
        1.0 - bt * betacf(0.5, a, y) * 2.0
    }
}

/// Computes (untrimmed_mean, untrimmed_ssd, trimmed_mean, d_yuen, h) in O(n) via pdqselect!
fn analyze_group(arr: &mut [f64], g: usize) -> (f64, f64, f64, f64, usize) {
    let n = arr.len();
    let fn_ = n as f64;
    let mut s_all = 0.0;
    for &x in arr.iter() {
        s_all += x;
    }
    let m_all = s_all / fn_;
    let mut ssd_all = 0.0;
    for &x in arr.iter() {
        let d = x - m_all;
        ssd_all += d * d;
    }

    if g == 0 {
        return (m_all, ssd_all, m_all, ssd_all / (fn_ * (fn_ - 1.0)), n);
    }

    let h = n - 2 * g;
    let fh = h as f64;
    // O(n) two-sided partial selection puts exact trimmed multiset into arr[g..n-g]
    // with arr[g] = a_{(g)} and arr[n-g-1] = a_{(n-g-1)}!
    arr.select_nth_unstable_by(g, f64::total_cmp);
    arr[g + 1..].select_nth_unstable_by(h - 2, f64::total_cmp);

    let lo = arr[g];
    let hi = arr[n - g - 1];
    let mid = &arr[g..n - g];

    let mut sm = 0.0;
    for &x in mid {
        sm += x;
    }
    let m_t = sm / fh;
    let fg = g as f64;
    let w_bar = (sm + fg * (lo + hi)) / fn_;

    let mut ssd_mid = 0.0;
    for &x in mid {
        let dw = x - w_bar;
        ssd_mid += dw * dw;
    }
    let dlo = lo - w_bar;
    let dhi = hi - w_bar;
    let ssd_w = ssd_mid + fg * (dlo * dlo + dhi * dhi);
    let d_y = ssd_w / (fh * (fh - 1.0));
    (m_all, ssd_all, m_t, d_y, h)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let q_cnt = match sc.next_token() {
        Some(tok) => tok.parse::<usize>().unwrap(),
        None => return,
    };

    let mut xs = Vec::with_capacity(2048);
    let mut ys = Vec::with_capacity(2048);
    let mut out = String::with_capacity(q_cnt * 64);

    for _ in 0..q_cnt {
        let n1 = sc.next_usize();
        let n2 = sc.next_usize();
        let trim_pct = sc.next_usize();
        let alpha = sc.next_f64();

        xs.clear();
        for _ in 0..n1 {
            xs.push(sc.next_f64());
        }
        ys.clear();
        for _ in 0..n2 {
            ys.push(sc.next_f64());
        }

        let g1 = (trim_pct * n1) / 100;
        let g2 = (trim_pct * n2) / 100;

        let (mx, ssd1, mxt, d1, h1) = analyze_group(&mut xs, g1);
        let (my, ssd2, myt, d2, h2) = analyze_group(&mut ys, g2);

        let diff = mx - my;
        let fn1 = n1 as f64;
        let fn2 = n2 as f64;
        let df_s = (n1 + n2 - 2) as f64;
        let t_s = diff / (((ssd1 + ssd2) / df_s) * (1.0 / fn1 + 1.0 / fn2)).sqrt();
        let p_s = t_pval(t_s, df_s);

        let df1 = (n1 - 1) as f64;
        let df2 = (n2 - 1) as f64;
        let v1 = ssd1 / (df1 * fn1);
        let v2 = ssd2 / (df2 * fn2);
        let vsum = v1 + v2;
        let t_w = diff / vsum.sqrt();
        let df_w = (vsum * vsum) / (v1 * v1 / df1 + v2 * v2 / df2);
        let p_w = t_pval(t_w, df_w);

        let (mut t_y, df_y, p_y) = if g1 == 0 && g2 == 0 {
            (t_w, df_w, p_w)
        } else {
            let dsum = d1 + d2;
            let ty = (mxt - myt) / dsum.sqrt();
            let dfy = (dsum * dsum) / (d1 * d1 / ((h1 - 1) as f64) + d2 * d2 / ((h2 - 1) as f64));
            let py = t_pval(ty, dfy);
            (ty, dfy, py)
        };

        if t_y.abs() < 5e-13 {
            t_y = 0.0;
        }
        let vy = if p_y < alpha { 'R' } else { 'K' };
        let vs = if p_s < alpha { 'R' } else { 'K' };
        let vw = if p_w < alpha { 'R' } else { 'K' };

        writeln!(
            out,
            "{:.6} {:.6} {:.6} {:.6} {:.6} {}{}{}",
            t_y, df_y, p_y, p_s, p_w, vy, vs, vw
        )
        .unwrap();
    }
    print!("{}", out);
}
