//! carouselplus-builder: builds the JSON each CarouselPlus carousel shows.
//!
//! The Perl plugin runs it when staff save settings and from the nightly cron
//! job. It reads the carousel settings from plugin_data, queries Koha's
//! database, checks Amazon covers, and writes the result to the plugin's
//! cache table. The OPAC then only ever reads that cache.

mod carousel;
mod covers;
mod db;
mod isbn;
mod koha_conf;
mod report;

use std::process::ExitCode;

use clap::Parser;

use carousel::{Carousel, Source};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Path to koha-conf.xml (defaults to $KOHA_CONF).
    #[arg(long, env = "KOHA_CONF", required_unless_present = "check_cover")]
    koha_conf: Option<String>,

    /// The plugin's Perl class, used to find its settings in plugin_data.
    #[arg(long, default_value = "Koha::Plugin::Pro::Koha::CarouselPlus")]
    plugin_class: String,

    /// The plugin's cache table.
    #[arg(long, default_value = "koha_plugin_pro_koha_carouselplus_cache")]
    cache_table: String,

    /// Build only this carousel (default: all of them).
    #[arg(long)]
    carousel: Option<String>,

    /// Print the JSON instead of writing it to the cache table.
    #[arg(long)]
    dry_run: bool,

    /// Cover checks running at once.
    #[arg(long, default_value_t = 6)]
    workers: usize,

    /// Most titles to look at per carousel before giving up.
    #[arg(long, default_value_t = 3000)]
    max_scan: usize,

    /// A PEM certificate bundle to trust for Amazon (default: the server's own bundle).
    #[arg(long, env = "CAROUSELPLUS_CA_FILE")]
    ca_file: Option<String>,

    /// Check one ISBN's Amazon cover, say what came back, and exit. Needs no database.
    #[arg(long, value_name = "ISBN")]
    check_cover: Option<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("carouselplus-builder: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let checker = covers::Checker::new(args.ca_file.as_deref());

    if let Some(raw) = &args.check_cover {
        let isbn = isbn::normalize(raw).ok_or_else(|| format!("'{raw}' is not a valid ISBN"))?;
        println!("{}", checker.explain(&isbn));
        return Ok(());
    }

    if !db::valid_table_name(&args.cache_table) {
        return Err(format!("invalid cache table name '{}'", args.cache_table).into());
    }

    let conf = args.koha_conf.as_deref().unwrap_or_default();
    let xml = std::fs::read_to_string(conf).map_err(|e| format!("cannot read {conf}: {e}"))?;
    let database = koha_conf::parse(&xml)?;
    let mut conn = db::connect(&database)?;

    let settings = db::load_carousels(&mut conn, &args.plugin_class)?.unwrap_or_else(|| "[]".into());
    let carousels: Vec<Carousel> = serde_json::from_str(&settings)?;

    let mut failed = 0;
    for c in carousels.iter().filter(|c| args.carousel.as_deref().is_none_or(|id| id == c.id)) {
        if !args.dry_run {
            db::write_cache(&mut conn, &args.cache_table, &c.id, "building", None, None)?;
        }

        let result = build_one(&mut conn, c, &checker, args);
        match result {
            Ok((json, note)) => {
                if args.dry_run {
                    println!("{json}");
                } else {
                    db::write_cache(&mut conn, &args.cache_table, &c.id, "ok", Some(&json), Some(&note))?;
                }
                eprintln!("{}: {note}", c.id);
            }
            Err(e) => {
                failed += 1;
                let msg = e.to_string();
                eprintln!("{}: {msg}", c.id);
                if !args.dry_run {
                    db::write_cache(&mut conn, &args.cache_table, &c.id, "error", None, Some(&msg))?;
                }
            }
        }
    }

    if failed > 0 {
        return Err(format!("{failed} carousel(s) failed").into());
    }
    Ok(())
}

fn build_one(
    conn: &mut mysql::Conn,
    c: &Carousel,
    checker: &covers::Checker,
    args: &Args,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let has_cover = |isbn: &str| checker.has_cover(isbn);
    let unanswered_before = checker.unanswered();

    let (items, stats) = match &c.source {
        Source::NewestWithCovers { filters } => carousel::build(
            c,
            |off, page| db::newest(conn, filters, page, off, true),
            has_cover,
            args.workers,
            args.max_scan,
        )?,
        Source::Newest { filters } => carousel::build(
            c,
            |off, page| db::newest(conn, filters, page, off, c.needs_cover()),
            has_cover,
            args.workers,
            args.max_scan,
        )?,
        Source::List { list_id } => carousel::build(
            c,
            |off, page| db::list(conn, *list_id, page, off),
            has_cover,
            args.workers,
            args.max_scan,
        )?,
        Source::Report { report_id } => {
            let titles = report::run(conn, *report_id, args.max_scan)?;
            if titles.is_empty() {
                return Err(format!("saved report {report_id} returned no titles in the catalogue").into());
            }
            carousel::build(
                c,
                |off, page| Ok::<_, std::convert::Infallible>(titles.iter().skip(off as usize).take(page as usize).cloned().collect()),
                has_cover,
                args.workers,
                args.max_scan,
            )?
        }
    };

    // Nothing kept because Amazon didn't answer is an outage, not an empty
    // collection: report it and leave the last good list in place.
    let unanswered = checker.unanswered() - unanswered_before;
    if stats.kept == 0 && unanswered > 0 {
        return Err(format!(
            "could not reach Amazon to check covers ({unanswered} of {} checks got no answer); \
             the last good list is kept. Test with: carouselplus-builder --check-cover 9780306406157",
            stats.scanned
        )
        .into());
    }

    let note = format!("{} titles kept from {} looked at", stats.kept, stats.scanned);
    Ok((serde_json::to_string(&items)?, note))
}
