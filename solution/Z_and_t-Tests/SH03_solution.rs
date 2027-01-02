use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::io::{self, Read};

const INV_SQRT2: f64 = std::f64::consts::FRAC_1_SQRT_2;
const INV_SQRT2PI: f64 = 0.3989422804014327;
const SQRT2PI: f64 = 2.5066282746310002;
const N_GL: usize = 16;

const SQRT_K: [f64; 6] = [
    0.0,
    1.0,
    std::f64::consts::SQRT_2,
    1.7320508075688772,
    2.0,
    2.23606797749979,
];
const SQRT_KK1: [f64; 6] = [
    0.0,
    0.0,
    std::f64::consts::SQRT_2,
    2.449489742783178,
    3.4641016151377544,
    4.47213595499958,
];

const GL16_X: [f64; N_GL] = [
    0.0052995325041750307,
    0.0277124884633837,
    0.067184398806084122,
    0.1222977958224985,
    0.19106187779867811,
    0.27099161117138632,
    0.35919822461037054,
    0.45249374508118129,
    0.54750625491881877,
    0.64080177538962946,
    0.72900838882861363,
    0.80893812220132189,
    0.87770220417750155,
    0.93281560119391593,
    0.9722875115366163,
    0.99470046749582497,
];

const GL16_W: [f64; N_GL] = [
    0.013576229705877029,
    0.031126761969323888,
    0.047579255841246448,
    0.062314485627766973,
    0.07479799440828841,
    0.084578259697501282,
    0.091301707522461806,
    0.094725305227534237,
    0.094725305227534237,
    0.091301707522461806,
    0.084578259697501282,
    0.07479799440828841,
    0.062314485627766973,
    0.047579255841246448,
    0.031126761969323888,
    0.013576229705877029,
];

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
    fn next_f64(&mut self) -> f64 {
        self.next_token().unwrap().parse::<f64>().unwrap()
    }
}

fn erfc_cody(x: f64) -> f64 {
    let neg = x < 0.0;
    let y = x.abs();
    if y <= 0.46875 {
        const A: [f64; 5] = [
            3.16112374387056560e00,
            1.13864154151050156e02,
            3.77485237685302021e02,
            3.20937758913846947e03,
            1.85777706184603153e-1,
        ];
        const B: [f64; 4] = [
            2.36012909523441209e01,
            2.44024637934444173e02,
            1.28261652607737228e03,
            2.84423683343917062e03,
        ];
        let ysq = y * y;
        let mut xnum = A[4] * ysq;
        let mut xden = ysq;
        for i in 0..3 {
            xnum = (xnum + A[i]) * ysq;
            xden = (xden + B[i]) * ysq;
        }
        let res = y * (xnum + A[3]) / (xden + B[3]);
        if neg { 1.0 + res } else { 1.0 - res }
    } else if y <= 4.0 {
        const C: [f64; 9] = [
            5.64188496988670089e-1,
            8.88314979438837594e00,
            6.61191906371416295e01,
            2.98635138197400131e02,
            8.81952221241769090e02,
            1.71204761263407058e03,
            2.05107837782607147e03,
            1.23033935479799725e03,
            2.15311535474403846e-8,
        ];
        const D: [f64; 8] = [
            1.57449261107098347e01,
            1.17693950891312499e02,
            5.37181101862009858e02,
            1.62138957456669019e03,
            3.29079923573345963e03,
            4.36261909014324716e03,
            3.43936767414372164e03,
            1.23033935480374942e03,
        ];
        let mut xnum = C[8] * y;
        let mut xden = y;
        for i in 0..7 {
            xnum = (xnum + C[i]) * y;
            xden = (xden + D[i]) * y;
        }
        let mut res = (xnum + C[7]) / (xden + D[7]);
        let ysq = (y * 16.0).floor() / 16.0;
        let dl = (y - ysq) * (y + ysq);
        res *= (-ysq * ysq).exp() * (-dl).exp();
        if neg { 2.0 - res } else { res }
    } else if y >= 26.543 {
        if neg { 2.0 } else { 0.0 }
    } else {
        const P: [f64; 6] = [
            3.05326634961232344e-1,
            3.60344899949804439e-1,
            1.25781726111229246e-1,
            1.60837851487422766e-2,
            6.58749161529837803e-4,
            1.63153871373020978e-2,
        ];
        const Q: [f64; 5] = [
            2.56852019228982242e00,
            1.87295284992346047e00,
            5.27905102951428412e-1,
            6.05183413124413191e-2,
            2.33520497626869185e-3,
        ];
        let ysq = 1.0 / (y * y);
        let mut xnum = P[5] * ysq;
        let mut xden = ysq;
        for i in 0..4 {
            xnum = (xnum + P[i]) * ysq;
            xden = (xden + Q[i]) * ysq;
        }
        let mut res = ysq * (xnum + P[4]) / (xden + Q[4]);
        res = (0.564189583547756286948 - res) / y;
        let ysq = (y * 16.0).floor() / 16.0;
        let dl = (y - ysq) * (y + ysq);
        res *= (-ysq * ysq).exp() * (-dl).exp();
        if neg { 2.0 - res } else { res }
    }
}

#[inline]
fn erf_cody(x: f64) -> f64 {
    let y = x.abs();
    if y <= 0.46875 {
        const A: [f64; 5] = [
            3.16112374387056560e00,
            1.13864154151050156e02,
            3.77485237685302021e02,
            3.20937758913846947e03,
            1.85777706184603153e-1,
        ];
        const B: [f64; 4] = [
            2.36012909523441209e01,
            2.44024637934444173e02,
            1.28261652607737228e03,
            2.84423683343917062e03,
        ];
        let ysq = y * y;
        let mut xnum = A[4] * ysq;
        let mut xden = ysq;
        for i in 0..3 {
            xnum = (xnum + A[i]) * ysq;
            xden = (xden + B[i]) * ysq;
        }
        let res = y * (xnum + A[3]) / (xden + B[3]);
        if x < 0.0 { -res } else { res }
    } else if x >= 0.0 {
        1.0 - erfc_cody(x)
    } else {
        erfc_cody(-x) - 1.0
    }
}

fn norm_ppf_upper(q: f64) -> f64 {
    if q == 0.5 {
        return 0.0;
    }
    let z = if q < 0.02425 {
        let r = (-2.0 * q.ln()).sqrt();
        -((((((-7.784894002430293e-3 * r - 3.223964580411365e-1) * r - 2.400758277161838) * r
            - 2.549732539343734)
            * r
            + 4.374664141464968)
            * r
            + 2.938163982698783)
            / ((((7.784695709041462e-3 * r + 3.224671290700398e-1) * r + 2.445134137142996) * r
                + 3.754408661907416)
                * r
                + 1.0))
    } else {
        let p = 0.5 - q;
        let r = p * p;
        p * (((((-3.969683028665376e1 * r + 2.209460984245205e2) * r - 2.759285104469687e2) * r
            + 1.383577518672690e2)
            * r
            - 3.066479806614716e1)
            * r
            + 2.506628277459239)
            / (((((-5.447609879822406e1 * r + 1.615858368580409e2) * r - 1.556989798598866e2) * r
                + 6.680131188771972e1)
                * r
                - 1.328068155288572e1)
                * r
                + 1.0)
    };
    let err = 0.5 * erfc_cody(z * INV_SQRT2) - q;
    let u = -err * SQRT2PI * (0.5 * z * z).exp();
    z - u / (1.0 + 0.5 * z * u)
}

fn alpha_pocock(k_looks: usize, c: f64, tt: &[[f64; N_GL]; N_GL], x2: &[f64; N_GL]) -> f64 {
    if k_looks == 1 {
        return erfc_cody(c * INV_SQRT2);
    }
    let c2 = c * c;
    let mut es_prev = [0.0_f64; N_GL];
    let mut f = [0.0_f64; N_GL];
    for i in 0..N_GL {
        let e = (c2 * x2[i]).exp();
        es_prev[i] = e;
        f[i] = INV_SQRT2PI * e;
    }
    let mut a_prev = c;

    for k in 2..k_looks {
        let ak = SQRT_K[k] * c;
        let scale = a_prev * INV_SQRT2PI;
        let mut eu = [0.0_f64; N_GL];
        for j in 0..N_GL {
            eu[j] = f[j] * GL16_W[j] * scale * es_prev[j];
        }
        let coef = SQRT_KK1[k] * c2;
        let mut acc = [0.0_f64; N_GL];
        for i in 0..N_GL {
            let eui = eu[i];
            let ed = (coef * tt[i][i]).exp();
            let mut ai = eui * (ed + 1.0 / ed);
            for j in (i + 1)..N_GL {
                let e = (coef * tt[i][j]).exp();
                let ch = e + 1.0 / e;
                ai += eu[j] * ch;
                acc[j] += eui * ch;
            }
            acc[i] += ai;
        }
        let ak2 = (k as f64) * c2;
        for i in 0..N_GL {
            let e = (ak2 * x2[i]).exp();
            es_prev[i] = e;
            f[i] = acc[i] * e;
        }
        a_prev = ak;
    }

    let a_last = SQRT_K[k_looks] * c;
    let mut p_cont = 0.0_f64;
    for i in 0..N_GL {
        let uu = a_prev * GL16_X[i];
        p_cont += GL16_W[i]
            * f[i]
            * (erf_cody((a_last - uu) * INV_SQRT2) + erf_cody((a_last + uu) * INV_SQRT2));
    }
    1.0 - a_prev * p_cont
}

fn alpha_obf(k_looks: usize, c: f64, tt: &[[f64; N_GL]; N_GL], x2: &[f64; N_GL]) -> f64 {
    let a = SQRT_K[k_looks] * c;
    if k_looks == 1 {
        return erfc_cody(a * INV_SQRT2);
    }
    let a2 = a * a;
    let mut es = [0.0_f64; N_GL];
    let mut f = [0.0_f64; N_GL];
    for i in 0..N_GL {
        let e = (a2 * x2[i]).exp();
        es[i] = e;
        f[i] = INV_SQRT2PI * e;
    }

    if k_looks >= 3 {
        let mut kern = [[0.0_f64; N_GL]; N_GL];
        for i in 0..N_GL {
            let ci = INV_SQRT2PI * es[i];
            let ed = (a2 * tt[i][i]).exp();
            kern[i][i] = ci * es[i] * (ed + 1.0 / ed);
            for j in (i + 1)..N_GL {
                let e = (a2 * tt[i][j]).exp();
                let val = ci * es[j] * (e + 1.0 / e);
                kern[i][j] = val;
                kern[j][i] = val;
            }
        }
        let mut fw = [0.0_f64; N_GL];
        let mut f_next = [0.0_f64; N_GL];
        for _ in 0..(k_looks - 2) {
            for j in 0..N_GL {
                fw[j] = f[j] * a * GL16_W[j];
            }
            for i in 0..N_GL {
                let mut acc = 0.0_f64;
                for j in 0..N_GL {
                    acc += kern[i][j] * fw[j];
                }
                f_next[i] = acc;
            }
            f = f_next;
        }
    }

    let mut p_cont = 0.0_f64;
    for i in 0..N_GL {
        let uu = a * GL16_X[i];
        p_cont += GL16_W[i]
            * f[i]
            * (erf_cody((a - uu) * INV_SQRT2) + erf_cody((a + uu) * INV_SQRT2));
    }
    1.0 - a * p_cont
}

fn solve_boundary<F>(
    eval_fn: F,
    alpha: f64,
    c0: f64,
    a0: f64,
    c1: f64,
    mut lo: f64,
    mut hi: f64,
) -> f64
where
    F: Fn(f64) -> f64,
{
    let log_target = alpha.ln();
    let mut x0 = c0 * c0;
    let mut y0 = a0.ln() - log_target;
    if y0 > 0.0 {
        if c0 > lo {
            lo = c0;
        }
    } else if c0 < hi {
        hi = c0;
    }
    if y0.abs() <= 1e-11 {
        return c0;
    }

    let a1 = eval_fn(c1);
    let mut c_cur = c1;
    let mut x1 = c1 * c1;
    let mut y1 = a1.ln() - log_target;
    if y1 > 0.0 {
        if c1 > lo {
            lo = c1;
        }
    } else if c1 < hi {
        hi = c1;
    }

    for _ in 0..25 {
        if y1.abs() <= 1e-10 || hi - lo <= 1e-10 {
            return c_cur;
        }
        let dy = y1 - y0;
        let mut cn = if dy.abs() > 1e-18 {
            let xn = x1 - y1 * (x1 - x0) / dy;
            if xn > 0.0 { xn.sqrt() } else { 0.5 * (lo + hi) }
        } else {
            0.5 * (lo + hi)
        };
        let margin = 1e-12 * (hi - lo);
        if cn <= lo + margin || cn >= hi - margin {
            cn = 0.5 * (lo + hi);
        }
        let an = eval_fn(cn);
        let yn = an.ln() - log_target;
        if yn > 0.0 {
            lo = cn;
        } else {
            hi = cn;
        }
        x0 = x1;
        y0 = y1;
        c_cur = cn;
        x1 = cn * cn;
        y1 = yn;
    }
    0.5 * (lo + hi)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let q_cnt = match sc.next_token() {
        Some(tok) => tok.parse::<usize>().unwrap(),
        None => return,
    };

    let mut x2 = [0.0_f64; N_GL];
    let mut tt = [[0.0_f64; N_GL]; N_GL];
    for i in 0..N_GL {
        x2[i] = -0.5 * GL16_X[i] * GL16_X[i];
        for j in 0..N_GL {
            tt[i][j] = GL16_X[i] * GL16_X[j];
        }
    }

    let mut memo: HashMap<(usize, u64), (f64, f64, f64, f64)> = HashMap::with_capacity(32);
    let mut out = String::with_capacity(q_cnt * 48);

    for _ in 0..q_cnt {
        let k_looks = sc.next_token().unwrap().parse::<usize>().unwrap();
        let alpha = sc.next_f64();
        let mut zs = [0.0_f64; 6];
        for z in zs.iter_mut().take(k_looks) {
            *z = sc.next_f64();
        }

        let key = (k_looks, alpha.to_bits());
        let (z_naive, a_naive, c_p, c_obf) = *memo.entry(key).or_insert_with(|| {
            let zn = norm_ppf_upper(0.5 * alpha);
            if k_looks == 1 {
                (zn, alpha, zn, zn)
            } else {
                let z_bonf = norm_ppf_upper(0.5 * alpha / (k_looks as f64));
                let an = alpha_pocock(k_looks, zn, &tt, &x2);
                let c1_p = norm_ppf_upper(0.5 * alpha / (1.0 + 0.58 * ((k_looks - 1) as f64)));
                let cp = solve_boundary(
                    |c| alpha_pocock(k_looks, c, &tt, &x2),
                    alpha,
                    zn,
                    an,
                    c1_p,
                    zn,
                    z_bonf,
                );

                let c0_o = zn * (1.0 + 0.008 * ((k_looks - 1) as f64));
                let a0_o = alpha_obf(k_looks, c0_o, &tt, &x2);
                let c1_o = zn * (1.0 + 0.013 * ((k_looks - 1) as f64));
                let co = solve_boundary(
                    |c| alpha_obf(k_looks, c, &tt, &x2),
                    alpha,
                    c0_o,
                    a0_o,
                    c1_o,
                    zn,
                    z_bonf,
                );
                (zn, an, cp, co)
            }
        });

        let mut s_naive = 0usize;
        let mut s_p = 0usize;
        let mut s_obf = 0usize;
        let sqrt_k = SQRT_K[k_looks];
        for (j, &zj) in zs.iter().take(k_looks).enumerate() {
            let az = zj.abs();
            let k1 = j + 1;
            if s_naive == 0 && az >= z_naive {
                s_naive = k1;
            }
            if s_p == 0 && az >= c_p {
                s_p = k1;
            }
            if s_obf == 0 && az >= c_obf * (sqrt_k / SQRT_K[k1]) {
                s_obf = k1;
            }
        }

        writeln!(
            out,
            "{:.6} {:.6} {:.6} {} {} {}",
            a_naive, c_p, c_obf, s_naive, s_p, s_obf
        )
        .unwrap();
    }
    print!("{}", out);
}
