use std::io::{self, Read};

fn main() {
    let mut input = Vec::with_capacity(1 << 15);
    io::stdin().lock().read_to_end(&mut input).unwrap();

    let mut p = 0usize;
    let len = input.len();
    let mut next_u64 = || -> Option<u64> {
        while p < len && input[p] <= b' ' {
            p += 1;
        }
        if p == len {
            return None;
        }
        let mut x = 0u64;
        while p < len && input[p] > b' ' {
            x = x * 10 + (input[p] - b'0') as u64;
            p += 1;
        }
        Some(x)
    };

    let Some(n_u) = next_u64() else { return };
    let n = n_u as usize;

    let mut w = Vec::with_capacity(n);
    for _ in 0..n {
        w.push(next_u64().unwrap());
    }

    if n == 1 {
        println!("{}", w[0]);
        return;
    }

    // O(N log N) Garsia-Wachs with parity-split binary search (matching Python winner V19 cand#1)
    const INF: u64 = 1u64 << 60;
    let mut a = vec![0u64; n + 3];
    a[0] = INF;
    a[1] = w[0];
    a[2] = w[1];

    let mut todo = Vec::with_capacity(n);
    let mut m = 3usize;
    let mut ptr = 2usize;
    let mut i = 2usize;
    let mut total = 0u64;

    for _ in 0..(n - 1) {
        loop {
            if i == m - 1 {
                a[m] = if ptr < n {
                    let v = w[ptr];
                    ptr += 1;
                    v
                } else {
                    INF
                };
                m += 1;
            }

            if a[i - 1] <= a[i + 1] {
                let s = a[i - 1] + a[i];
                total += s;

                let j = if a[i - 2] >= s {
                    i - 2
                } else if a[i - 3] >= s {
                    i - 3
                } else {
                    let mut lo = 0usize;
                    let mut hi = (i - 4) >> 1;
                    while lo < hi {
                        let mid = (lo + hi + 1) >> 1;
                        if a[mid << 1] >= s {
                            lo = mid;
                        } else {
                            hi = mid - 1;
                        }
                    }
                    let je = lo << 1;

                    if a[1] >= s {
                        let mut lo = 0usize;
                        let mut hi = (i - 5) >> 1;
                        while lo < hi {
                            let mid = (lo + hi + 1) >> 1;
                            if a[(mid << 1) | 1] >= s {
                                lo = mid;
                            } else {
                                hi = mid - 1;
                            }
                        }
                        let jo = (lo << 1) | 1;
                        jo.max(je)
                    } else {
                        je
                    }
                };

                if j + 1 < i - 1 {
                    a.copy_within((j + 1)..(i - 1), j + 2);
                }
                a[j + 1] = s;
                if i + 2 == m {
                    a[i] = a[i + 1];
                } else {
                    a.copy_within((i + 1)..m, i);
                }
                m -= 1;

                if j >= 2 && a[j - 1] <= s {
                    todo.push(m - (i - 1));
                    i = j;
                } else if i > 2 {
                    i -= 1;
                } else if let Some(d) = todo.pop() {
                    i = m - d;
                }
                break;
            }

            if let Some(d) = todo.pop() {
                i = m - d;
            } else {
                i += 1;
            }
        }
    }

    println!("{}", total);
}
