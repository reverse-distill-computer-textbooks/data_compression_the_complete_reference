//! Educational block transform, not a production suffix sorter or file format.
const LIMIT: usize = 1024;
type Res<T> = Result<T, &'static str>;

fn check(data: &[u8]) -> Res<()> {
    if data.len() > LIMIT { Err("block exceeds 1024 bytes") } else { Ok(()) }
}

pub fn forward(data: &[u8]) -> Res<(Vec<u8>, usize)> {
    check(data)?;
    if data.is_empty() { return Ok((vec![], 0)); }
    let n = data.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_cached_key(|&i| [&data[i..], &data[..i]].concat());
    let last = order.iter().map(|&i| data[(i + n - 1) % n]).collect();
    Ok((last, order.iter().position(|&i| i == 0).unwrap()))
}

pub fn inverse(last: &[u8], primary: usize) -> Res<Vec<u8>> {
    check(last)?;
    if primary >= last.len().max(1) { return Err("primary row outside block"); }
    let mut counts = [0usize; 256];
    let mut ranks = Vec::with_capacity(last.len());
    for &b in last {
        ranks.push(counts[b as usize]);
        counts[b as usize] += 1;
    }
    let mut starts = [0usize; 256];
    for i in 1..256 { starts[i] = starts[i-1] + counts[i-1]; }
    let mut out = vec![0; last.len()];
    let mut row = primary;
    for i in (0..last.len()).rev() {
        let b = last[row];
        out[i] = b;
        row = starts[b as usize] + ranks[row];
    }
    Ok(out)
}

pub fn mtf(data: &[u8], decode: bool) -> Res<Vec<u8>> {
    check(data)?;
    let mut order: Vec<u8> = (0..=255).collect();
    let mut out = Vec::with_capacity(data.len());
    for &v in data {
        let i = if decode { v as usize } else {
            order.iter().position(|&b| b == v).unwrap()
        };
        let b = order.remove(i);
        order.insert(0, b);
        out.push(if decode { b } else { i as u8 });
    }
    Ok(out)
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let (last, row) = forward(b"banana").unwrap();
    println!("Last column: {}; primary row: {row}", hex(&last));
    let ranks = mtf(&last, false).unwrap();
    println!("MTF ranks: {}", hex(&ranks));
    let recovered = inverse(&mtf(&ranks, true).unwrap(), row).unwrap();
    println!("Recovered: {}", String::from_utf8(recovered).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent inverse: repeatedly rebuild and sort rows.
    fn table_oracle(last: &[u8], row: usize) -> Vec<u8> {
        if last.is_empty() { return vec![]; }
        let mut table = vec![Vec::new(); last.len()];
        for _ in last {
            for (&b, s) in last.iter().zip(&mut table) { s.insert(0, b); }
            table.sort();
        }
        table[row].clone()
    }
    #[test]
    fn exhaustive_and_full_byte_alphabet() {
        for n in 0..=7u32 {
            for mut word in 0..3usize.pow(n) {
                let input: Vec<u8> = (0..n).map(|_| {
                    let b = [0, 65, 255][word % 3]; word /= 3; b
                }).collect();
                let (last, row) = forward(&input).unwrap();
                let ranks = mtf(&last, false).unwrap();
                assert_eq!(mtf(&ranks, true).unwrap(), last);
                assert_eq!(inverse(&last, row).unwrap(), input);
                assert_eq!(table_oracle(&last, row), input);
            }
        }
        let input: Vec<u8> = (0..=255).collect();
        let (last, row) = forward(&input).unwrap();
        assert_eq!(inverse(&mtf(&mtf(&last, false).unwrap(), true).unwrap(), row).unwrap(), input);
    }
    #[test]
    fn conventions_and_bounds() {
        assert_eq!(forward(b"banana").unwrap(), (b"nnbaaa".to_vec(), 3));
        assert_eq!(forward(b"abab").unwrap(), (b"bbaa".to_vec(), 0));
        assert!(inverse(b"", 1).is_err());
        assert!(inverse(b"x", 1).is_err());
        assert!(forward(&[0; LIMIT+1]).is_err());
        assert!(mtf(&[0; LIMIT+1], true).is_err());
    }
}
