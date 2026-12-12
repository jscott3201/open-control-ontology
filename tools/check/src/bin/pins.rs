//! Verify the three offline graphs. REC shares Brick's bytes; s223 is metadata only.

#![forbid(unsafe_code)]

use flate2::read::MultiGzDecoder;
use oxttl::TurtleParser;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::error::Error;
use std::fs;
use std::io::Read;

// Fixed keys make a missing, duplicate or additional graph a schema error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pins {
    revision: u32,
    brick: Graph,
    qudt_unit: Graph,
    qudt_quantitykind: Graph,
    rec: Inlined,
    s223: Reference,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    version: String,
    url: String,
    spdx: String,
    storage: String,
    path: String,
    archive_sha256: String,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inlined {
    version: String,
    url: String,
    source_commit: String,
    spdx: String,
    storage: String,
    inlined_in: String,
    imports: String,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    version: String,
    url: String,
    spdx: String,
    storage: String,
    reference_only: bool,
    sha256: String,
}

fn lower_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn verify_digest(bytes: &[u8], expected: &str, what: &str) -> Result<(), Box<dyn Error>> {
    let actual = format!("{:x}", Sha256::digest(bytes));
    if actual != expected {
        return Err(format!("{what} SHA-256 mismatch: expected {expected}, got {actual}").into());
    }
    Ok(())
}

impl Graph {
    fn verify(
        &self,
        name: &str,
        version: &str,
        url: &str,
        spdx: &str,
    ) -> Result<(), Box<dyn Error>> {
        let path = format!("third_party/{name}.ttl.gz");
        if self.storage != "vendored"
            || self.path != path
            || self.version != version
            || self.url != url
            || self.spdx != spdx
        {
            return Err(format!("invalid source, licence or storage for {name}").into());
        }
        let meta = fs::symlink_metadata(&path).map_err(|e| format!("{path}: {e}"))?;
        const LIMIT: u64 = 10 * 1024 * 1024;
        if !meta.is_file() || meta.len() > LIMIT {
            return Err(format!("{path}: expected a regular archive of at most 10 MiB").into());
        }
        let archive = fs::read(&path)?;
        verify_digest(&archive, &self.archive_sha256, &path)?;
        let mut ttl = Vec::new();
        MultiGzDecoder::new(archive.as_slice())
            .take(LIMIT + 1)
            .read_to_end(&mut ttl)?;
        if ttl.len() as u64 > LIMIT || ttl.is_empty() {
            return Err(format!("{path}: empty or oversized Turtle").into());
        }
        verify_digest(&ttl, &self.sha256, name)?;
        TurtleParser::new()
            .for_reader(ttl.as_slice())
            .try_for_each(|triple| triple.map(drop))
            .map_err(|e| format!("{path}: {e}"))?;
        println!(
            "Verified {name} {version}: {} bytes, SHA-256 {}",
            ttl.len(),
            self.sha256
        );
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let pins: Pins = serde_json::from_slice(&fs::read("pins/upstream.json")?)?;
    if pins.revision != 1 {
        return Err("unsupported upstream pin revision".into());
    }
    pins.brick.verify(
        "Brick",
        "1.5.0",
        "https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl",
        "BSD-3-Clause",
    )?;
    pins.qudt_unit.verify(
        "unit",
        "3.3.0",
        "https://qudt.org/3.3.0/vocab/unit",
        "CC-BY-4.0",
    )?;
    pins.qudt_quantitykind.verify(
        "quantitykind",
        "3.3.0",
        "https://qudt.org/3.3.0/vocab/quantitykind",
        "CC-BY-4.0",
    )?;

    let rec = pins.rec;
    if rec.version != "4.0.0"
        || rec.inlined_in != "brick"
        || rec.storage != "vendored"
        || rec.url != pins.brick.url
        || rec.sha256 != pins.brick.sha256
        || rec.spdx != "BSD-3-Clause"
        || rec.imports != "https://w3id.org/rec/recimports"
        || !lower_hex(&rec.source_commit, 40)
    {
        return Err("REC must identify the inlined copy in Brick".into());
    }
    let reference = pins.s223;
    let mirror_commit = reference
        .url
        .strip_prefix("https://raw.githubusercontent.com/open223/open223.info/")
        .and_then(|s| s.strip_suffix("/223p.ttl"));
    if !reference.reference_only
        || reference.storage != "fetched"
        || reference.spdx != "Apache-2.0"
        || !mirror_commit.is_some_and(|s| lower_hex(s, 40))
        || !reference
            .version
            .strip_prefix("git:master@")
            .is_some_and(|s| lower_hex(s, 40))
        || !lower_hex(&reference.sha256, 64)
    {
        return Err("s223 requires a commit-pinned reference only".into());
    }
    Ok(())
}
