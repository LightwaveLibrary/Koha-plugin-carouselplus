//! Carousel settings (as the plugin saves them) and the build: walk the
//! candidates page by page, keep those that qualify, stop at the limit.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::covers::{Size, amazon_url};
use crate::isbn;

#[derive(Debug, Deserialize)]
pub struct Carousel {
    pub id: String,
    #[serde(default = "default_limit")]
    pub limit: u32,
    pub source: Source,
    /// hide | placeholder | text
    #[serde(default = "default_missing")]
    pub missing_cover: String,
}

fn default_limit() -> u32 {
    30
}

fn default_missing() -> String {
    "hide".into()
}

/// Item filters. A blank value (the settings page's "Any") means no filter.
#[derive(Debug, Default, Deserialize, Clone)]
pub struct Filters {
    #[serde(default, deserialize_with = "blank_is_none")]
    pub branch: Option<String>,
    #[serde(default, deserialize_with = "blank_is_none")]
    pub itemtype: Option<String>,
    #[serde(default, deserialize_with = "blank_is_none")]
    pub ccode: Option<String>,
}

fn blank_is_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    let v: Option<String> = Option::deserialize(d)?;
    Ok(v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    /// The newest titles that have a real Amazon cover.
    NewestWithCovers {
        #[serde(flatten)]
        filters: Filters,
    },
    /// Newest titles, cover or not.
    Newest {
        #[serde(flatten)]
        filters: Filters,
    },
    /// A public list.
    List { list_id: u64 },
    /// A saved SQL report. Planned for step 3.
    Report { report_id: u64 },
}

impl Carousel {
    /// Whether a title without a real cover is left out.
    pub fn needs_cover(&self) -> bool {
        matches!(self.source, Source::NewestWithCovers { .. }) || self.missing_cover == "hide"
    }
}

/// A title as it comes out of the database.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub biblionumber: u64,
    pub title: String,
    pub author: String,
    pub isbn: String,
}

/// A title as the OPAC receives it.
#[derive(Debug, Serialize, PartialEq)]
pub struct Item {
    pub biblionumber: u64,
    pub title: String,
    pub author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isbn: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_large: Option<String>,
    pub link: String,
}

fn to_item(c: &Candidate, isbn: Option<String>) -> Item {
    Item {
        biblionumber: c.biblionumber,
        title: tidy_title(&c.title),
        author: c.author.trim().trim_end_matches(['.', ',']).to_string(),
        cover: isbn.as_deref().map(|i| amazon_url(i, Size::Medium)),
        cover_large: isbn.as_deref().map(|i| amazon_url(i, Size::Large)),
        isbn,
        link: format!("/cgi-bin/koha/opac-detail.pl?biblionumber={}", c.biblionumber),
    }
}

/// MARC titles often end in " /" or " :" (ISBD punctuation); drop it.
fn tidy_title(t: &str) -> String {
    t.trim().trim_end_matches([' ', '/', ':', ';', ',', '.', '=']).to_string()
}

pub struct BuildStats {
    pub scanned: usize,
    pub kept: usize,
}

/// Builds a carousel's items.
///
/// `fetch(offset, page)` returns the next page of candidates (empty when done),
/// `has_cover(isbn)` checks one cover and may be called from several threads.
/// At most `max_scan` candidates are looked at, so a collection with few covers
/// can't keep the builder busy forever.
pub fn build<F, C, E>(
    carousel: &Carousel,
    mut fetch: F,
    has_cover: C,
    workers: usize,
    max_scan: usize,
) -> Result<(Vec<Item>, BuildStats), E>
where
    F: FnMut(u32, u32) -> Result<Vec<Candidate>, E>,
    C: Fn(&str) -> bool + Sync,
{
    let limit = carousel.limit.clamp(1, 100) as usize;
    let need_cover = carousel.needs_cover();
    let page = if need_cover { (limit * 2).max(40) as u32 } else { limit as u32 };

    let mut items = Vec::with_capacity(limit);
    let mut scanned = 0usize;
    let mut offset = 0u32;

    while items.len() < limit && scanned < max_scan {
        let batch = fetch(offset, page)?;
        if batch.is_empty() {
            break;
        }
        offset += batch.len() as u32;
        scanned += batch.len();

        let isbns: Vec<Option<String>> = batch.iter().map(|c| isbn::normalize(&c.isbn)).collect();
        let covered = if need_cover {
            check_parallel(&isbns, &has_cover, workers)
        } else {
            isbns.iter().map(|i| i.is_some()).collect()
        };

        for ((cand, isbn), ok) in batch.iter().zip(isbns).zip(covered) {
            if items.len() == limit {
                break;
            }
            if need_cover && !ok {
                continue;
            }
            items.push(to_item(cand, if ok { isbn } else { None }));
        }
    }

    let kept = items.len();
    Ok((items, BuildStats { scanned, kept }))
}

/// Checks covers on a few threads at once; results stay in input order.
fn check_parallel<C: Fn(&str) -> bool + Sync>(isbns: &[Option<String>], has_cover: &C, workers: usize) -> Vec<bool> {
    let next = AtomicUsize::new(0);
    let mut out = vec![false; isbns.len()];
    let results: Vec<Vec<(usize, bool)>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers.max(1))
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(slot) = isbns.get(i) else { break };
                        mine.push((i, slot.as_deref().is_some_and(has_cover)));
                    }
                    mine
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_default()).collect()
    });
    for (i, ok) in results.into_iter().flatten() {
        out[i] = ok;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::convert::Infallible;

    fn cand(n: u64, isbn: &str) -> Candidate {
        Candidate { biblionumber: n, title: format!("Title {n} /"), author: "Author.".into(), isbn: isbn.into() }
    }

    fn carousel(json: &str) -> Carousel {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn parses_plugin_settings() {
        let c = carousel(r#"{"id":"newest","limit":30,"layout":"row","source":{"type":"newest_with_covers","branch":"MAIN"}}"#);
        assert_eq!(c.limit, 30);
        assert!(c.needs_cover());
        match c.source {
            Source::NewestWithCovers { filters } => assert_eq!(filters.branch.as_deref(), Some("MAIN")),
            _ => panic!("wrong source"),
        }
    }

    #[test]
    fn blank_filters_mean_any() {
        let c = carousel(r#"{"id":"n","source":{"type":"newest","branch":"","itemtype":"  ","ccode":null}}"#);
        match c.source {
            Source::Newest { filters } => {
                assert_eq!(filters.branch, None);
                assert_eq!(filters.itemtype, None);
                assert_eq!(filters.ccode, None);
            }
            _ => panic!("wrong source"),
        }
        let c = carousel(r#"{"id":"n","source":{"type":"newest","itemtype":" BK "}}"#);
        match c.source {
            Source::Newest { filters } => assert_eq!(filters.itemtype.as_deref(), Some("BK")),
            _ => panic!("wrong source"),
        }
    }

    #[test]
    fn keeps_newest_with_covers_in_order_and_stops_at_limit() {
        // 100 candidates; only even biblionumbers "have" a cover.
        let all: Vec<Candidate> = (1..=100).map(|n| cand(n, "9780306406157")).collect();
        let c = carousel(r#"{"id":"n","limit":5,"source":{"type":"newest_with_covers"}}"#);
        let mut pages = 0;
        let (items, stats) = build::<_, _, Infallible>(
            &c,
            |off, page| {
                pages += 1;
                Ok(all.iter().skip(off as usize).take(page as usize).cloned().collect())
            },
            |_| true,
            4,
            1000,
        )
        .unwrap();
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].biblionumber, 1);
        assert_eq!(items[0].title, "Title 1");
        assert_eq!(items[0].author, "Author");
        assert_eq!(items[0].link, "/cgi-bin/koha/opac-detail.pl?biblionumber=1");
        assert!(items[0].cover.as_deref().unwrap().ends_with("0306406152.01.MZZZZZZZ.jpg"));
        assert_eq!(pages, 1);
        assert_eq!(stats.kept, 5);
    }

    #[test]
    fn skips_titles_without_a_cover() {
        let all: Vec<Candidate> = (1..=50)
            .map(|n| cand(n, if n % 2 == 0 { "9780306406157" } else { "080442957X" }))
            .collect();
        let c = carousel(r#"{"id":"n","limit":3,"source":{"type":"newest_with_covers"}}"#);
        let (items, _) = build::<_, _, Infallible>(
            &c,
            |off, page| Ok(all.iter().skip(off as usize).take(page as usize).cloned().collect()),
            |isbn| isbn == "0306406152",
            3,
            1000,
        )
        .unwrap();
        let ids: Vec<u64> = items.iter().map(|i| i.biblionumber).collect();
        assert_eq!(ids, vec![2, 4, 6]);
    }

    #[test]
    fn stops_after_max_scan() {
        let c = carousel(r#"{"id":"n","limit":30,"source":{"type":"newest_with_covers"}}"#);
        let (items, stats) = build::<_, _, Infallible>(
            &c,
            |_, page| Ok((0..page as u64).map(|n| cand(n, "9780306406157")).collect()),
            |_| false,
            2,
            200,
        )
        .unwrap();
        assert!(items.is_empty());
        assert!(stats.scanned >= 200 && stats.scanned < 300);
    }

    #[test]
    fn placeholder_mode_keeps_titles_without_isbn() {
        let all = vec![cand(1, ""), cand(2, "9780306406157")];
        let c = carousel(r#"{"id":"l","limit":10,"missing_cover":"text","source":{"type":"list","list_id":4}}"#);
        let (items, _) = build::<_, _, Infallible>(
            &c,
            |off, _| Ok(if off == 0 { all.clone() } else { vec![] }),
            |_| unreachable!("no cover checks when covers are optional"),
            2,
            1000,
        )
        .unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].cover, None);
        assert!(items[1].cover.is_some());
    }
}
