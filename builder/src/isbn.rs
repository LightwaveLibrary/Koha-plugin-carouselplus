//! ISBN clean-up, the same way Koha's `C4::Koha::GetNormalizedISBN` does it:
//! take the first ISBN of `biblioitems.isbn` (Koha joins several with " | "),
//! strip hyphens, and convert to ISBN-10. ISBNs starting with 979 have no
//! ISBN-10 form, so they stay ISBN-13. Invalid ISBNs give `None`.

/// Normalizes a raw `biblioitems.isbn` value for an Amazon cover URL.
pub fn normalize(raw: &str) -> Option<String> {
    let first = raw.split('|').next()?;
    let digits = extract(first)?;

    match digits.len() {
        10 => valid10(&digits).then_some(digits),
        13 => {
            if !valid13(&digits) {
                return None;
            }
            if digits.starts_with("979") {
                Some(digits)
            } else if digits.starts_with("978") {
                Some(to_isbn10(&digits[3..12]))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// The ISBN characters at the start of a field such as "978-0-14-118776-1 (pbk.)":
/// digits and a final X, with hyphens and spaces dropped.
fn extract(s: &str) -> Option<String> {
    let mut out = String::new();
    for c in s.trim().chars() {
        match c {
            '0'..='9' => out.push(c),
            'x' | 'X' if out.len() == 9 => out.push('X'),
            '-' | ' ' if !out.is_empty() => {}
            _ if out.is_empty() => {}
            _ => break,
        }
        if out.len() == 13 || out.ends_with('X') {
            break;
        }
    }
    (out.len() == 10 || out.len() == 13).then_some(out)
}

fn valid10(s: &str) -> bool {
    let sum: u32 = s
        .chars()
        .enumerate()
        .map(|(i, c)| {
            let v = if c == 'X' { 10 } else { c.to_digit(10).unwrap_or(99) };
            v * (10 - i as u32)
        })
        .sum();
    sum.is_multiple_of(11) && !s[..9].contains('X')
}

fn valid13(s: &str) -> bool {
    if s.contains('X') {
        return false;
    }
    let sum: u32 = s
        .chars()
        .enumerate()
        .map(|(i, c)| c.to_digit(10).unwrap() * if i % 2 == 0 { 1 } else { 3 })
        .sum();
    sum.is_multiple_of(10)
}

/// ISBN-10 from the 9 core digits of a 978 ISBN-13.
fn to_isbn10(core: &str) -> String {
    let sum: u32 = core
        .chars()
        .enumerate()
        .map(|(i, c)| c.to_digit(10).unwrap() * (10 - i as u32))
        .sum();
    let check = (11 - sum % 11) % 11;
    let c = if check == 10 { 'X' } else { char::from_digit(check, 10).unwrap() };
    format!("{core}{c}")
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn isbn13_978_becomes_isbn10() {
        assert_eq!(normalize("9780306406157").as_deref(), Some("0306406152"));
        assert_eq!(normalize("978-0-306-40615-7").as_deref(), Some("0306406152"));
    }

    #[test]
    fn check_digit_x() {
        assert_eq!(normalize("080442957X").as_deref(), Some("080442957X"));
        assert_eq!(normalize("9780804429573").as_deref(), Some("080442957X"));
    }

    #[test]
    fn isbn13_979_stays_isbn13() {
        assert_eq!(normalize("979-10-90636-07-1").as_deref(), Some("9791090636071"));
    }

    #[test]
    fn takes_first_of_several_and_ignores_qualifiers() {
        assert_eq!(
            normalize("9780306406157 (pbk.) | 080442957X").as_deref(),
            Some("0306406152")
        );
    }

    #[test]
    fn rejects_invalid() {
        assert_eq!(normalize(""), None);
        assert_eq!(normalize("9780306406158"), None); // bad check digit
        assert_eq!(normalize("12345"), None);
        assert_eq!(normalize("not an isbn"), None);
    }
}
