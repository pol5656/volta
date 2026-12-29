// The languages of the game: Catalan, unless the player chooses Spanish or English. The English text in the source is the key; data/words.tsv holds the other two, one line each: English, Catalan, Spanish.
use std::collections::{BTreeSet, HashMap};
use std::fmt::Display;
use std::sync::{atomic::{AtomicU8, Ordering::Relaxed}, Mutex, OnceLock};

pub const IDS: [&str; 3] = ["ca", "es", "en"];
pub const NAMES: [&str; 3] = ["Català", "Español", "English"];
static NOW: AtomicU8 = AtomicU8::new(0);
static MISSED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
const WORDS: &str = include_str!("../data/words.tsv");
fn table() -> &'static HashMap<&'static str, [&'static str; 2]> { static T: OnceLock<HashMap<&'static str, [&'static str; 2]>> = OnceLock::new(); T.get_or_init(|| WORDS.lines().filter_map(|l| { let mut p = l.split('\t'); Some((p.next()?, [p.next()?, p.next()?])) }).collect()) }

pub fn now() -> usize { NOW.load(Relaxed) as usize }
pub fn set(i: usize) { NOW.store((i % 3) as u8, Relaxed); }
/// Chooses by the short name of a language; false if there is none like it.
pub fn choose(id: &str) -> bool { IDS.iter().position(|n| *n == id).map(set).is_some() }
/// A text in the language of the player, or as it is if nobody has translated it.
pub fn tr(k: &str) -> &str { let i = now(); if i == 2 || k.is_empty() { return k; } match table().get(k) { Some(l) => l[i], None => { if let Ok(mut m) = MISSED.lock() { if m.len() < 400 { m.insert(k.into()); } } k } } }
/// The same for texts that may well have no translation, such as names.
pub fn known(k: &str) -> &str { let i = now(); if i == 2 { return k; } table().get(k).map_or(k, |l| l[i]) }
/// What was asked for in vain, for the checks.
pub fn missed() -> Vec<String> { MISSED.lock().map(|m| m.iter().cloned().collect()).unwrap_or_default() }
/// One of three texts, written side by side: Catalan, Spanish, English.
pub fn of(l: &(&'static str, &'static str, &'static str)) -> &'static str { [l.0, l.1, l.2][now()] }
/// Puts values into `{}`, `{1}`, `{:.1}` or `{:02}`. A number before the colon says which value.
pub fn fill(t: &str, v: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(t.len() + 16); let mut n = 0; let mut rest = t;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]); let Some(b) = rest[a..].find('}') else { break }; let q = &rest[a + 1..a + b]; rest = &rest[a + b + 1..]; let (which, how) = q.split_once(':').unwrap_or((q, "")); let i = which.parse().unwrap_or_else(|_| { n += 1; n - 1 }); let Some(v) = v.get(i) else { continue };
        if let Some(p) = how.strip_prefix('.') { out.push_str(&format!("{:.*}", p.parse().unwrap_or(0), v)); } else if let Some(w) = how.strip_prefix('0') { let s = v.to_string(); for _ in s.len()..w.parse().unwrap_or(0) { out.push('0'); } out.push_str(&s); } else { out.push_str(&v.to_string()); }
    }
    out.push_str(rest); if now() < 2 { for (a, b) in [(" a el ", " al "), (" de el ", " del "), (" a els ", " als "), (" de els ", " dels ")] { if out.contains(a) { out = out.replace(a, b); } } } out
}
/// `t!("text {}", value)`: a text of the game with its values.
#[macro_export] macro_rules! t { ($k:expr) => { $crate::lang::tr($k).to_string() }; ($k:expr, $($a:expr),+ $(,)?) => { $crate::lang::fill($crate::lang::tr($k), &[$(&$a as &dyn std::fmt::Display),+]) } }

#[cfg(test)]
mod tests {
    use super::*;
    /// A translation that loses a value, or a line with a column too few, is seen only by whoever plays in that language.
    #[test] fn every_line_is_whole() {
        let holes = |s: &str| { let mut l: Vec<String> = s.split('{').skip(1).map(|q| q.split('}').next().unwrap_or("").trim_start_matches(|c: char| c.is_ascii_digit()).to_string()).collect(); l.sort(); l }; let mut seen = BTreeSet::new();
        for (n, l) in WORDS.lines().enumerate() { let p: Vec<&str> = l.split('\t').collect(); assert_eq!(p.len(), 3, "line {}: {l}", n + 1); assert!(p.iter().all(|q| !q.trim().is_empty()), "line {}: {l}", n + 1); assert!(seen.insert(p[0].to_string()), "twice: {}", p[0]); for q in &p[1..] { assert_eq!(holes(p[0]), holes(q), "line {}: {l}", n + 1); } }
        assert_eq!(fill("{1} de {0}, {:.1}, {:02}", &[&2.26, &7]), "7 de 2.26, 2.3, 07");
    }
}
