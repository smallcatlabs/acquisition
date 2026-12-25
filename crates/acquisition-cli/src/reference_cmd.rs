//! `acq reference currency`: the currency table the binary ships (C68,
//! reference data is enumerable), whole or one word resolved. It reads no
//! store, daemon or network, so it answers logged in or not. The list is
//! the answer, so it is never cut to ten (C53).

use acquisition_plan::currency::{Currency, CurrencyTable};
use acquisition_plan::pricing::{currency_document, currency_row, currency_table};
use anyhow::Result;

use crate::terminal::print_json;

/// `acq reference currency [WORD] [--expand]`. `--json` is the document
/// the plan crate's pricing verbs make, the one the MCP's
/// `reference_currency` returns (C46).
pub fn currency(word: Option<&str>, expand: bool, json: bool) -> Result<()> {
    if json {
        return print_json(&currency_document(word)?);
    }
    match word {
        Some(word) => resolve(word),
        None => enumerate(currency_table()?, expand),
    }
}

fn enumerate(t: &CurrencyTable, expand: bool) -> Result<()> {
    let active = t.active().count();
    let retired = t.rows().len() - active;
    let aliased = t.rows().iter().filter(|r| !r.aliases.is_empty()).count();
    println!(
        "currency table v{} ({}): {active} currencies the game writes, {retired} retired, {aliased} with aliases",
        t.version(),
        t.status()
    );
    for row in t.rows() {
        print_row(row, expand);
    }
    if expand {
        println!("sources:");
        for s in t.sources() {
            println!("  {s}");
        }
    }
    println!("a price cites the word at left; `acq reference currency <word>` resolves one");
    Ok(())
}

fn resolve(word: &str) -> Result<()> {
    let (t, row) = currency_row(word)?;
    let via = if word == row.tag {
        "the tag".to_string()
    } else if word == row.emit {
        "the game's word".to_string()
    } else {
        format!("an alias of {}", row.tag)
    };
    println!("{word} is {via}: currency table v{}", t.version());
    print_row(row, true);
    Ok(())
}

fn print_row(row: &Currency, expand: bool) {
    let mut notes = Vec::new();
    if row.emit != row.tag {
        notes.push(format!("game writes {}", row.emit));
    }
    if !row.aliases.is_empty() {
        notes.push(format!("also {}", row.aliases.join(", ")));
    }
    if let Some(when) = &row.retired {
        notes.push(format!("retired {when}"));
    }
    let line = format!("  {:<22} {:<28} {}", row.tag, row.display, notes.join("; "));
    println!("{}", line.trim_end());
    if expand {
        for e in &row.evidence {
            println!("{:>26} {e}", "");
        }
    }
}
