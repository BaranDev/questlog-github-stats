//! Numbers for people.

pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn compact(n: u64) -> String {
    let one = |x: f64| {
        let s = format!("{:.1}", (x * 10.0).floor() / 10.0);
        s.strip_suffix(".0").map_or(s.clone(), str::to_string)
    };
    match n {
        0..1000 => n.to_string(),
        1000..1_000_000 => format!("{}k", one(n as f64 / 1e3)),
        _ => format!("{}M", one(n as f64 / 1e6)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(3384), "3,384");
        assert_eq!(grouped(1234567), "1,234,567");
        assert_eq!(compact(999), "999");
        assert_eq!(compact(1000), "1k");
        assert_eq!(compact(12345), "12.3k");
        assert_eq!(compact(1_250_000), "1.2M");
    }
}
