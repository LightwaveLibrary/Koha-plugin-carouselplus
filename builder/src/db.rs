//! Everything the builder reads from and writes to Koha's database.

use mysql::prelude::*;
use mysql::{Conn, OptsBuilder, params};

use crate::carousel::{Candidate, Filters};
use crate::koha_conf::Database;

pub fn connect(db: &Database) -> mysql::Result<Conn> {
    let opts = OptsBuilder::new()
        .ip_or_hostname(Some(db.host.clone()))
        .tcp_port(db.port)
        .db_name(Some(db.name.clone()))
        .user(Some(db.user.clone()))
        .pass(Some(db.pass.clone()));
    let mut conn = Conn::new(opts)?;
    conn.query_drop("SET NAMES utf8mb4")?;
    Ok(conn)
}

/// The carousels JSON the plugin saved with store_data().
pub fn load_carousels(conn: &mut Conn, plugin_class: &str) -> mysql::Result<Option<String>> {
    conn.exec_first(
        "SELECT plugin_value FROM plugin_data WHERE plugin_class = ? AND plugin_key = 'carousels'",
        (plugin_class,),
    )
}

type Row = (u64, Option<String>, Option<String>, Option<String>);

fn to_candidates(rows: Vec<Row>) -> Vec<Candidate> {
    rows.into_iter()
        .map(|(biblionumber, title, author, isbn)| Candidate {
            biblionumber,
            title: title.unwrap_or_default(),
            author: author.unwrap_or_default(),
            isbn: isbn.unwrap_or_default(),
        })
        .collect()
}

/// Titles newest first, by the date their newest item was added (falling back to
/// the record's creation date). Withdrawn and lost items don't count.
pub fn newest(conn: &mut Conn, f: &Filters, limit: u32, offset: u32, need_isbn: bool) -> mysql::Result<Vec<Candidate>> {
    let mut sql = String::from(
        "SELECT b.biblionumber, b.title, b.author, bi.isbn
           FROM items i
           JOIN biblio b ON b.biblionumber = i.biblionumber
           JOIN biblioitems bi ON bi.biblionumber = b.biblionumber
          WHERE i.withdrawn = 0 AND i.itemlost = 0",
    );
    if need_isbn {
        sql.push_str(" AND bi.isbn IS NOT NULL AND bi.isbn <> ''");
    }
    if f.branch.is_some() {
        sql.push_str(" AND i.homebranch = :branch");
    }
    if f.itemtype.is_some() {
        sql.push_str(" AND i.itype = :itemtype");
    }
    if f.ccode.is_some() {
        sql.push_str(" AND i.ccode = :ccode");
    }
    sql.push_str(
        " GROUP BY b.biblionumber, b.title, b.author, bi.isbn
          ORDER BY MAX(COALESCE(i.dateaccessioned, b.datecreated)) DESC, b.biblionumber DESC
          LIMIT :limit OFFSET :offset",
    );

    let rows: Vec<Row> = conn.exec(
        sql,
        params! {
            "branch" => f.branch.clone().unwrap_or_default(),
            "itemtype" => f.itemtype.clone().unwrap_or_default(),
            "ccode" => f.ccode.clone().unwrap_or_default(),
            "limit" => limit,
            "offset" => offset,
        },
    )?;
    Ok(to_candidates(rows))
}

/// Titles on a public list, most recently added first.
pub fn list(conn: &mut Conn, list_id: u64, limit: u32, offset: u32) -> mysql::Result<Vec<Candidate>> {
    let rows: Vec<Row> = conn.exec(
        "SELECT b.biblionumber, b.title, b.author, bi.isbn
           FROM virtualshelfcontents c
           JOIN virtualshelves s ON s.shelfnumber = c.shelfnumber
           JOIN biblio b ON b.biblionumber = c.biblionumber
           JOIN biblioitems bi ON bi.biblionumber = b.biblionumber
          WHERE c.shelfnumber = :list AND s.public = 1
          ORDER BY c.dateadded DESC, b.biblionumber DESC
          LIMIT :limit OFFSET :offset",
        params! { "list" => list_id, "limit" => limit, "offset" => offset },
    )?;
    Ok(to_candidates(rows))
}

pub fn write_cache(
    conn: &mut Conn,
    table: &str,
    carousel_id: &str,
    status: &str,
    items_json: Option<&str>,
    message: Option<&str>,
) -> mysql::Result<()> {
    // The table name comes from the plugin (get_qualified_table_name), never from users.
    let sql = format!(
        "INSERT INTO `{table}` (carousel_id, items, status, message, built_at)
         VALUES (:id, :items, :status, :message, NOW())
         ON DUPLICATE KEY UPDATE
           items    = IF(:status = 'ok', VALUES(items), items),
           status   = VALUES(status),
           message  = VALUES(message),
           built_at = IF(:status = 'ok', VALUES(built_at), built_at)"
    );
    conn.exec_drop(
        sql,
        params! { "id" => carousel_id, "items" => items_json, "status" => status, "message" => message },
    )
}

/// A cache table name as get_qualified_table_name() makes it: letters, digits, underscores.
pub fn valid_table_name(t: &str) -> bool {
    !t.is_empty() && t.len() <= 64 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    #[test]
    fn table_names() {
        assert!(super::valid_table_name("koha_plugin_pro_koha_carouselplus_cache"));
        assert!(!super::valid_table_name("x`; DROP TABLE biblio; --"));
        assert!(!super::valid_table_name(""));
    }
}
