//! Check NUL-separated tracked paths from git ls-files, relative to the repo root.

#![forbid(unsafe_code)]

mod workflow;

use oxttl::TurtleParser;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufRead, Read};

fn turtle(input: impl Read) -> Result<(), oxttl::TurtleParseError> {
    TurtleParser::new()
        .with_base_iri("https://example.invalid/document.ttl")
        .expect("valid base IRI")
        .for_reader(input)
        .try_for_each(|triple| triple.map(drop))
}

fn check(path: &str) -> Result<(), Box<dyn Error>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err("expected a regular file".into());
    }
    if path
        .rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("ttl"))
    {
        let parsed = turtle(File::open(path)?);
        if path == "tools/check/tests/fixtures/bad.ttl" {
            match parsed {
                Err(oxttl::TurtleParseError::Syntax(_)) => return Ok(()),
                Err(e) => return Err(e.into()),
                Ok(()) => return Err("negative fixture unexpectedly parsed".into()),
            }
        }
        parsed?;
    } else {
        workflow::validate(path, &fs::read_to_string(path)?)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut required = vec![workflow::PR, workflow::RELEASE, workflow::PAGES];
    for entry in io::stdin().lock().split(0) {
        let path = String::from_utf8(entry?)?;
        check(&path).map_err(|e| format!("{path}: {e}"))?;
        required.retain(|name| *name != path);
        println!("Checked {path}");
    }
    if !required.is_empty() {
        return Err(format!("missing required workflows: {}", required.join(", ")).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_document() {
        turtle(&include_bytes!("../tests/fixtures/good.ttl")[..]).unwrap();
    }

    #[test]
    fn rejects_bad_triple_after_valid_triple() {
        assert!(matches!(
            turtle(&include_bytes!("../tests/fixtures/bad.ttl")[..]),
            Err(oxttl::TurtleParseError::Syntax(_))
        ));
    }
}
