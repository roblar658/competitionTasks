use std::io::{self, Read, Write};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let k: usize = it.next().unwrap().parse().unwrap();

    let mut p = Vec::with_capacity(k);
    let mut sp = 0u64;
    for _ in 0..k {
        let v: u64 = it.next().unwrap().parse().unwrap();
        sp += v;
        p.push(v);
    }
    let mut q = Vec::with_capacity(k);
    let mut sq = 0u64;
    for _ in 0..k {
        let v: u64 = it.next().unwrap().parse().unwrap();
        sq += v;
        q.push(v);
    }

    let sp_f = sp as f64;
    let sq_f = sq as f64;
    let mut hpq = 0.0f64;
    let mut kl = 0.0f64;
    for (&pi, &qi) in p.iter().zip(q.iter()) {
        let pf = (pi as f64) / sp_f;
        let qf = (qi as f64) / sq_f;
        hpq -= pf * qf.log2();
        kl += pf * (pf / qf).log2();
    }

    let c_mb = (1000.0 * hpq).round() as i64;
    let kl_mb = (1000.0 * kl.max(0.0)).round() as i64;
    let out = format!("{} {}\n", c_mb, kl_mb);
    io::stdout().lock().write_all(out.as_bytes()).unwrap();
}
