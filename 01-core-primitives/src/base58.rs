//! Bitcoin/Solana Base58 encoder and decoder from scratch (omits `0`, `O`, `I`, `l`).

const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

pub fn encode(input: &[u8]) -> String {
    if input.is_empty() {
        return String::new();
    }
    let leading_zeros = input.iter().take_while(|&&b| b == 0).count();
    let mut digits = vec![0u8];

    for &byte in input {
        let mut carry = byte as u32;
        for d in &mut digits {
            carry += (*d as u32) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }

    let mut out = String::with_capacity(leading_zeros + digits.len());
    for _ in 0..leading_zeros {
        out.push('1');
    }
    for &d in digits.iter().rev().skip_while(|&&d| d == 0) {
        out.push(ALPHABET[d as usize] as char);
    }
    out
}

pub fn decode(input: &str) -> Result<Vec<u8>, &'static str> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let leading_ones = input.bytes().take_while(|&b| b == b'1').count();
    let mut bytes = vec![0u8];

    for ch in input.bytes() {
        let val = ALPHABET
            .iter()
            .position(|&c| c == ch)
            .ok_or("invalid Base58 character")? as u32;
        let mut carry = val;
        for b in &mut bytes {
            carry += (*b as u32) * 58;
            *b = (carry & 0xFF) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xFF) as u8);
            carry >>= 8;
        }
    }

    let mut out = vec![0u8; leading_ones];
    out.extend(bytes.into_iter().rev().skip_while(|&b| b == 0));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_arbitrary_bytes_and_leading_zeros() {
        let samples: &[&[u8]] = &[
            b"",
            b"\x00\x00\x00",
            b"Hello Solana",
            &[0, 1, 2, 255, 128, 64, 0, 9],
        ];
        for s in samples {
            let enc = encode(s);
            assert_eq!(decode(&enc).unwrap().as_slice(), *s);
        }
        assert_eq!(encode(b"Hello World!"), "2NEpo7TZRRrLZSi2U");
        assert!(decode("0OIl").is_err());
    }
}
