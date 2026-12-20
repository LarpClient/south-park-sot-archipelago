// Dla kazdej liczby szuka slowa o zadanym poczatku, ktore daje ten sam skrot (lookup3 big-endian, ziarno 42).
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

#[inline(always)]
fn hash(d: &[u8]) -> u32 {
    let n = d.len();
    let mut a = 0xdeadbeefu32.wrapping_add(n as u32).wrapping_add(42);
    let (mut b, mut c, mut i) = (a, a, 0);
    let word = |o: usize| { let mut w = [0u8; 4]; let e = n.min(o + 4); if e > o { w[..e - o].copy_from_slice(&d[o..e]); } u32::from_be_bytes(w) };
    while n - i > 12 {
        a = a.wrapping_add(word(i)); b = b.wrapping_add(word(i + 4)); c = c.wrapping_add(word(i + 8));
        a = a.wrapping_sub(c) ^ c.rotate_left(4); c = c.wrapping_add(b);
        b = b.wrapping_sub(a) ^ a.rotate_left(6); a = a.wrapping_add(c);
        c = c.wrapping_sub(b) ^ b.rotate_left(8); b = b.wrapping_add(a);
        a = a.wrapping_sub(c) ^ c.rotate_left(16); c = c.wrapping_add(b);
        b = b.wrapping_sub(a) ^ a.rotate_left(19); a = a.wrapping_add(c);
        c = c.wrapping_sub(b) ^ b.rotate_left(4); b = b.wrapping_add(a);
        i += 12;
    }
    a = a.wrapping_add(word(i)); b = b.wrapping_add(word(i + 4)); c = c.wrapping_add(word(i + 8));
    c ^= b; c = c.wrapping_sub(b.rotate_left(14));
    a ^= c; a = a.wrapping_sub(c.rotate_left(11));
    b ^= a; b = b.wrapping_sub(a.rotate_left(25));
    c ^= b; c = c.wrapping_sub(b.rotate_left(16));
    a ^= c; a = a.wrapping_sub(c.rotate_left(4));
    b ^= a; b = b.wrapping_sub(a.rotate_left(14));
    c ^= b; c.wrapping_sub(b.rotate_left(24))
}

fn main() {
    // samokontrola na liczbie odczytanej z gry
    assert_eq!(hash(b"costume_mage_gloves_t01"), 0xe8c82b27);
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let rows: Vec<(u32, &str)> = text.lines().map(|l| { let (h, p) = l.split_once(' ').unwrap(); (h.parse().unwrap(), p) }).collect();
    let mut prefixes: Vec<&str> = rows.iter().map(|r| r.1).collect();
    prefixes.sort(); prefixes.dedup();
    let threads = std::thread::available_parallelism().map_or(8, |n| n.get()).saturating_sub(2).max(2);
    // jedna wspolna szukanka: poczatek dopelniony do 12 bajtow liczy sie raz, dalej tylko koncowe mieszanie
    for prefix in prefixes {
        let mut targets: Vec<u32> = rows.iter().filter(|r| r.1 == prefix).map(|r| r.0).collect();
        targets.sort();
        let mut bits = vec![0u64; 1 << 18];
        for &t in &targets { bits[(t >> 8) as usize >> 6] |= 1 << ((t >> 8) & 63); }
        let found: Vec<Mutex<Option<String>>> = targets.iter().map(|_| Mutex::new(None)).collect();
        let (count, done) = (AtomicUsize::new(0), AtomicBool::new(false));
        std::thread::scope(|s| {
            for t in 0..threads {
                let (targets, bits, found, count, done) = (&targets, &bits, &found, &count, &done);
                s.spawn(move || {
                    const A: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz012345";
                    let mut head = prefix.as_bytes().to_vec();
                    head.resize(12, b'z');
                    head[11] = if prefix.len() < 12 { A[t % 32] } else { head[11] };
                    // watki musza szukac gdzie indziej takze wtedy, gdy poczatek ma juz 12 bajtow
                    let salt = if prefix.len() < 12 { 0u64 } else { (t as u64) << 35 };
                    const LEN: usize = 20;
                    let mut a = 0xdeadbeefu32.wrapping_add(LEN as u32).wrapping_add(42);
                    let (mut b, mut c) = (a, a);
                    let w = |i: usize| u32::from_be_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
                    a = a.wrapping_add(w(0)); b = b.wrapping_add(w(4)); c = c.wrapping_add(w(8));
                    a = a.wrapping_sub(c) ^ c.rotate_left(4); c = c.wrapping_add(b);
                    b = b.wrapping_sub(a) ^ a.rotate_left(6); a = a.wrapping_add(c);
                    c = c.wrapping_sub(b) ^ b.rotate_left(8); b = b.wrapping_add(a);
                    a = a.wrapping_sub(c) ^ c.rotate_left(16); c = c.wrapping_add(b);
                    b = b.wrapping_sub(a) ^ a.rotate_left(19); a = a.wrapping_add(c);
                    c = c.wrapping_sub(b) ^ b.rotate_left(4); b = b.wrapping_add(a);
                    let letters = |v: u64| u32::from_be_bytes([A[(v & 31) as usize], A[(v >> 5 & 31) as usize], A[(v >> 10 & 31) as usize], A[(v >> 15 & 31) as usize]]);
                    let mut high = salt >> 20;
                    while !done.load(Relaxed) {
                        let second = letters(high);
                        let (a0, b0) = (a, b.wrapping_add(second));
                        for low in 0..1u64 << 20 {
                            let first = letters(low);
                            let (mut x, mut y, mut z) = (a0.wrapping_add(first), b0, c);
                            z ^= y; z = z.wrapping_sub(y.rotate_left(14));
                            x ^= z; x = x.wrapping_sub(z.rotate_left(11));
                            y ^= x; y = y.wrapping_sub(x.rotate_left(25));
                            z ^= y; z = z.wrapping_sub(y.rotate_left(16));
                            x ^= z; x = x.wrapping_sub(z.rotate_left(4));
                            y ^= x; y = y.wrapping_sub(x.rotate_left(14));
                            z ^= y; z = z.wrapping_sub(y.rotate_left(24));
                            let q = z >> 8;
                            if bits[(q >> 6) as usize] >> (q & 63) & 1 != 0 {
                                if let Ok(i) = targets.binary_search(&z) {
                                    let mut slot = found[i].lock().unwrap();
                                    if slot.is_none() {
                                        let mut name = head.clone();
                                        name.extend(first.to_be_bytes());
                                        name.extend(second.to_be_bytes());
                                        let name = String::from_utf8(name).unwrap();
                                        assert_eq!(hash(name.as_bytes()), z, "rozjazd z pelna funkcja");
                                        println!("{z} {name}");
                                        *slot = Some(name);
                                        let n = count.fetch_add(1, Relaxed) + 1;
                                        eprintln!("{prefix} {n}/{}", targets.len());
                                        if n == targets.len() { done.store(true, Relaxed); }
                                    }
                                }
                            }
                        }
                        high += 1;
                    }
                });
            }
        });
        eprintln!("{prefix}: gotowe");
    }
}
