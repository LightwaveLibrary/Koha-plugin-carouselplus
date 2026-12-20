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

use std::process::ExitCode;

use clap::Parser;

use carousel::{Carousel, Source};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Path to koha-conf.xml (defaults to $KOHA_CONF).
    #[arg(long, env = "KOHA_CONF")]
    koha_conf: String,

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
    if !db::valid_table_name(&args.cache_table) {
        return Err(format!("invalid cache table name '{}'", args.cache_table).into());
    }

    let xml = std::fs::read_to_string(&args.koha_conf)
        .map_err(|e| format!("cannot read {}: {e}", args.koha_conf))?;
    let database = koha_conf::parse(&xml)?;
    let mut conn = db::connect(&database)?;

    let settings = db::load_carousels(&mut conn, &args.plugin_class)?.unwrap_or_else(|| "[]".into());
    let carousels: Vec<Carousel> = serde_json::from_str(&settings)?;
    let checker = covers::Checker::new();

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
            return Err(format!("saved report {report_id}: report sources are not built yet").into());
        }
    };

    let note = format!("{} titles kept from {} looked at", stats.kept, stats.scanned);
    Ok((serde_json::to_string(&items)?, note))
}
