//! Saved SQL reports (Koha's Reports module) as a carousel source.
//!
//! The report must return a `biblionumber` column, like
//!   SELECT items.biblionumber FROM items ... ORDER BY items.dateaccessioned DESC LIMIT 30
//! Its rows keep their order; a title that appears more than once (one row per
//! item) counts once. Title, author and ISBN come from the catalogue. An `isbn`
//! column, if the report has one, picks the ISBN used for the cover.
//!
//! The report runs in a read-only transaction, and, like Koha, the builder refuses
//! SQL that isn't a single SELECT or that asks for values when run (<<...>>).

use mysql::prelude::*;
use mysql::{Conn, Value};

use crate::carousel::Candidate;

/// biblionumber, title, author, isbn
type CatalogueRow = (u64, Option<String>, Option<String>, Option<String>);

/// Checks a saved report's SQL before it runs. Returns it without a trailing ";".
pub fn check_sql(sql: &str) -> Result<String, String> {
    let s = sql.trim().trim_end_matches(';').trim();
    if s.contains("<<") {
        return Err("it asks for values when run (<<...>>), which a carousel can't fill in".into());
    }
    let first = s
        .trim_start_matches(|c: char| c == '(' || c.is_whitespace())
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    if first != "SELECT" && first != "WITH" {
        return Err("it is not a SELECT query".into());
    }
    if s.contains(';') {
        return Err("it holds more than one statement".into());
    }
    // The words Koha's own report runner refuses.
    let upper = s.to_ascii_uppercase();
    for word in ["UPDATE", "DELETE", "DROP", "INSERT", "SHOW", "CREATE", "ALTER", "TRUNCATE", "GRANT", "REPLACE INTO"] {
        if contains_word(&upper, word) {
            return Err(format!("it contains {word}, which reports may not use"));
        }
    }
    Ok(s.to_string())
}

fn contains_word(hay: &str, word: &str) -> bool {
    let bytes = hay.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    hay.match_indices(word).any(|(i, _)| {
        let before = i == 0 || !is_word(bytes[i - 1]);
        let end = i + word.len();
        let after = end >= bytes.len() || !is_word(bytes[end]);
        before && after
    })
}

/// Which column holds what, from the report's column names.
#[derive(Debug, PartialEq)]
pub struct Columns {
    pub biblionumber: usize,
    pub isbn: Option<usize>,
}

pub fn find_columns(names: &[String]) -> Result<Columns, String> {
    // "items.biblionumber" comes back as "biblionumber"; an alias such as
    // "Biblionumber" or "biblio.biblionumber" is accepted too.
    let find = |want: &str| {
        names.iter().position(|n| {
            let n = n.trim().to_ascii_lowercase();
            n == want || n.ends_with(&format!(".{want}"))
        })
    };
    match find("biblionumber") {
        Some(b) => Ok(Columns { biblionumber: b, isbn: find("isbn") }),
        None => Err(format!(
            "it has no biblionumber column (its columns are: {}). Return items.biblionumber or biblio.biblionumber",
            if names.is_empty() { "none".to_string() } else { names.join(", ") }
        )),
    }
}

fn text(v: &Value) -> Option<String> {
    match v {
        Value::NULL => None,
        Value::Bytes(b) => Some(String::from_utf8_lossy(b).trim().to_string()),
        Value::Int(i) => Some(i.to_string()),
        Value::UInt(u) => Some(u.to_string()),
        Value::Float(f) => Some(f.to_string()),
        Value::Double(f) => Some(f.to_string()),
        _ => None,
    }
    .filter(|s| !s.is_empty())
}

/// Runs saved report `id` and returns its titles in order, at most `max_rows` rows read.
pub fn run(conn: &mut Conn, id: u64, max_rows: usize) -> Result<Vec<Candidate>, String> {
    let saved: Option<(String,)> = conn
        .exec_first("SELECT savedsql FROM saved_sql WHERE id = ?", (id,))
        .map_err(|e| format!("saved report {id}: {e}"))?;
    let Some((sql,)) = saved else {
        return Err(format!("saved report {id} does not exist"));
    };
    let sql = check_sql(&sql).map_err(|e| format!("saved report {id} can't be used: {e}"))?;

    conn.query_drop("START TRANSACTION READ ONLY").map_err(|e| e.to_string())?;
    let rows = read_rows(conn, &sql, max_rows);
    let _ = conn.query_drop("ROLLBACK");
    let (cols, rows) = rows.map_err(|e| format!("saved report {id}: {e}"))?;

    // Report order, one entry per title.
    let mut order: Vec<(u64, Option<String>)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for row in rows {
        let Some(bn) = row.get(cols.biblionumber).and_then(text).and_then(|s| s.parse::<u64>().ok()) else {
            continue;
        };
        if seen.insert(bn) {
            let isbn = cols.isbn.and_then(|i| row.get(i)).and_then(text);
            order.push((bn, isbn));
        }
    }
    if order.is_empty() {
        return Ok(Vec::new());
    }

    // Titles, authors and ISBNs from the catalogue, a few hundred at a time.
    let mut found = std::collections::HashMap::new();
    for chunk in order.chunks(500) {
        let marks = vec!["?"; chunk.len()].join(",");
        let q = format!(
            "SELECT b.biblionumber, b.title, b.author, bi.isbn
               FROM biblio b JOIN biblioitems bi ON bi.biblionumber = b.biblionumber
              WHERE b.biblionumber IN ({marks})"
        );
        let ids: Vec<Value> = chunk.iter().map(|(bn, _)| Value::from(*bn)).collect();
        let rows: Vec<CatalogueRow> =
            conn.exec(q, ids).map_err(|e| e.to_string())?;
        for (bn, title, author, isbn) in rows {
            found.insert(bn, (title, author, isbn));
        }
    }

    Ok(order
        .into_iter()
        .filter_map(|(bn, report_isbn)| {
            let (title, author, isbn) = found.remove(&bn)?;
            Some(Candidate {
                biblionumber: bn,
                title: title.unwrap_or_default(),
                author: author.unwrap_or_default(),
                isbn: report_isbn.or(isbn).unwrap_or_default(),
            })
        })
        .collect())
}

fn read_rows(conn: &mut Conn, sql: &str, max_rows: usize) -> Result<(Columns, Vec<Vec<Value>>), String> {
    let mut result = conn.query_iter(sql).map_err(|e| e.to_string())?;
    let names: Vec<String> = result.columns().as_ref().iter().map(|c| c.name_str().to_string()).collect();
    let cols = find_columns(&names)?;
    let mut rows = Vec::new();
    for row in result.by_ref() {
        let row = row.map_err(|e| e.to_string())?;
        if rows.len() < max_rows {
            rows.push(row.unwrap());
        }
    }
    Ok((cols, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUDY: &str = "SELECT items.biblionumber \nFROM items \nLEFT JOIN biblioitems on (items.biblioitemnumber=biblioitems.biblioitemnumber) \nLEFT JOIN biblio on (biblioitems.biblionumber=biblio.biblionumber)   \nWHERE items.itemcallnumber like 'F %' \nand biblioitems.isbn is not null\n\nORDER BY items.dateaccessioned desc\nlimit 30 /* saved_sql.id: 1 */";

    #[test]
    fn accepts_a_normal_report() {
        assert!(check_sql(RUDY).is_ok());
        assert_eq!(check_sql("select 1;").unwrap(), "select 1");
        assert!(check_sql("WITH x AS (SELECT 1) SELECT * FROM x").is_ok());
        // Words inside other words are fine.
        assert!(check_sql("SELECT dateupdated, created_by FROM t").is_ok());
    }

    #[test]
    fn refuses_what_koha_refuses() {
        assert!(check_sql("DELETE FROM items").is_err());
        assert!(check_sql("SELECT 1; DROP TABLE biblio").is_err());
        assert!(check_sql("SELECT * FROM items WHERE homebranch = <<Library|branches>>").unwrap_err().contains("<<"));
        assert!(check_sql("SELECT 1 FROM t WHERE x IN (SELECT 1) UNION SELECT 1 FROM t2 /* update */").is_err());
    }

    #[test]
    fn finds_the_biblionumber_column() {
        let n = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(find_columns(&n(&["biblionumber"])).unwrap(), Columns { biblionumber: 0, isbn: None });
        assert_eq!(find_columns(&n(&["title", "Biblionumber", "ISBN"])).unwrap(), Columns { biblionumber: 1, isbn: Some(2) });
        let err = find_columns(&n(&["isbn", "title"])).unwrap_err();
        assert!(err.contains("no biblionumber column") && err.contains("isbn, title"), "{err}");
    }
}
