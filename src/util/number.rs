//! Number text straight into a byte buffer, with the same digits as `format!`.

use std::io::Write;

/// Output buffers are handed to the writer once they reach this size.
pub(crate) const FLUSH: usize = 1 << 16;

const PAIRS: &[u8; 200] = b"00010203040506070809101112131415161718192021222324\
25262728293031323334353637383940414243444546474849\
50515253545556575859606162636465666768697071727374\
75767778798081828384858687888990919293949596979899";

fn digits(buffer: &mut [u8; 20], mut n: u64) -> &[u8] {
    let mut at = buffer.len();
    while n >= 100 {
        let pair = (n % 100) as usize * 2;
        n /= 100;
        at -= 2;
        buffer[at..at + 2].copy_from_slice(&PAIRS[pair..pair + 2]);
    }
    if n >= 10 {
        let pair = n as usize * 2;
        at -= 2;
        buffer[at..at + 2].copy_from_slice(&PAIRS[pair..pair + 2]);
    } else {
        at -= 1;
        buffer[at] = b'0' + n as u8;
    }
    &buffer[at..]
}

pub(crate) fn integer(out: &mut Vec<u8>, n: u64) {
    out.extend_from_slice(digits(&mut [0; 20], n));
}

/// `1234567` as `1,234,567`.
pub(crate) fn thousands(out: &mut Vec<u8>, n: u64) {
    let mut buffer = [0; 20];
    let text = digits(&mut buffer, n);
    let (head, rest) = text.split_at((text.len() - 1) % 3 + 1);
    out.extend_from_slice(head);
    for group in rest.chunks_exact(3) {
        out.push(b',');
        out.extend_from_slice(group);
    }
}

/// `value` with `DECIMALS` digits after the point, as `format!("{value:.DECIMALS$}")` writes it.
pub(crate) fn fixed<const DECIMALS: usize>(out: &mut Vec<u8>, value: f64) {
    /// Scaled values below this keep more than 20 fraction bits.
    const LIMIT: f64 = (1_u64 << 32) as f64;
    /// Far above the rounding error of the one multiplication, far below any real distance.
    const TIE: f64 = 1e-6;
    let scale = 10_u64.pow(DECIMALS as u32);
    let scaled = value * scale as f64;
    let whole = scaled as u64;
    let fraction = scaled - whole as f64;
    let plain = value.is_sign_positive() && scaled < LIMIT && (fraction - 0.5).abs() > TIE;
    if !plain {
        // Ties, negative, huge and non-finite values: rare, so the standard library decides.
        let _ = write!(out, "{value:.DECIMALS$}");
        return;
    }
    let rounded = whole + u64::from(fraction > 0.5);
    integer(out, rounded / scale);
    out.push(b'.');
    let mut buffer = [0; 20];
    // The extra leading 1 keeps the zeros of the fraction.
    out.extend_from_slice(&digits(&mut buffer, rounded % scale + scale)[1..]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use flintstack_gen::Rng;

    fn text(write: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut out = Vec::new();
        write(&mut out);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn integers_match_display() {
        let mut rng = Rng::new(1);
        for shift in 0..64 {
            let n = rng.next_u64() >> shift;
            assert_eq!(text(|o| integer(o, n)), n.to_string());
        }
        assert_eq!(text(|o| integer(o, 0)), "0");
        assert_eq!(text(|o| integer(o, u64::MAX)), u64::MAX.to_string());
    }

    #[test]
    fn thousands_groups() {
        for (n, want) in
            [(0, "0"), (999, "999"), (1000, "1,000"), (12345, "12,345"), (1234567, "1,234,567")]
        {
            assert_eq!(text(|o| thousands(o, n)), want);
        }
    }

    #[test]
    fn fixed_matches_format() {
        let mut rng = Rng::new(2);
        let check = |v: f64| {
            assert_eq!(text(|o| fixed::<4>(o, v)), format!("{v:.4}"), "{v:?}");
            assert_eq!(text(|o| fixed::<2>(o, v)), format!("{v:.2}"), "{v:?}");
        };
        for v in [
            0.0,
            -0.0,
            0.03125,
            0.125,
            0.375,
            99.99995,
            100.0,
            -1.25,
            1e300,
            f64::NAN,
            f64::INFINITY,
        ] {
            check(v);
        }
        for _ in 0..200_000 {
            let total = rng.next_u64() % 1_000_000 + 1;
            check(100.0 * (rng.next_u64() % (total + 1)) as f64 / total as f64);
        }
    }
}
