//! Verify the three offline graphs. REC shares Brick's bytes; s223 is metadata only.

#![forbid(unsafe_code)]

use oxttl::TurtleParser;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use thiserror::Error;

#[path = "pins/extension.rs"]
mod extension;
#[path = "pins/qualification.rs"]
mod qualification;

#[cfg(test)]
#[path = "pins/tests.rs"]
mod tests;

#[derive(Debug, Error)]
enum PinError {
    #[error("{0}: {1}")]
    Io(PathBuf, #[source] io::Error),
    #[error("{0}: expected a regular file, not a symlink or special file")]
    NotRegular(PathBuf),
    #[error("{0}: empty file")]
    Empty(PathBuf),
    #[error("{0}: exceeds {1} bytes")]
    Oversized(PathBuf, u64),
    #[error("{0}: expected {1} bytes, got {2}")]
    Size(PathBuf, u64, u64),
    #[error("{0} SHA-256 mismatch: expected {1}, got {2}")]
    Digest(PathBuf, String, String),
    #[error("{0}: invalid Turtle: {1}")]
    Turtle(PathBuf, #[source] oxttl::TurtleParseError),
    #[error("{0}: invalid pin record: {1}")]
    Manifest(PathBuf, #[source] serde_json::Error),
    #[error("unsupported upstream pin revision {0}")]
    Revision(u32),
    #[error("invalid source, licence or storage for {0}")]
    Metadata(String),
    #[error("REC must identify the inlined copy in Brick")]
    Rec,
    #[error("s223 requires a commit-pinned reference only")]
    Reference,
}

fn read_file(path: &Path, limit: u64, expected: Option<u64>) -> Result<Vec<u8>, PinError> {
    let io_error = |e| PinError::Io(path.into(), e);
    let meta = fs::symlink_metadata(path).map_err(io_error)?;
    if !meta.is_file() {
        return Err(PinError::NotRegular(path.into()));
    }
    let size = meta.len();
    if size == 0 {
        return Err(PinError::Empty(path.into()));
    }
    if size > limit {
        return Err(PinError::Oversized(path.into(), limit));
    }
    if let Some(n) = expected
        && size != n
    {
        return Err(PinError::Size(path.into(), n, size));
    }
    let file = fs::File::open(path).map_err(io_error)?;
    let mut bytes = Vec::new();
    (&file)
        .take(size)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    let actual = file.metadata().map_err(io_error)?.len();
    if actual != size {
        return Err(PinError::Size(path.into(), size, actual));
    }
    if bytes.len() as u64 != size {
        return Err(PinError::Size(path.into(), size, bytes.len() as u64));
    }
    Ok(bytes)
}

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
    bytes: u64,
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

impl Graph {
    fn verify(
        &self,
        root: &Path,
        name: &str,
        version: &str,
        url: &str,
        spdx: &str,
        mut visit: impl FnMut(oxrdf::Triple),
    ) -> Result<Vec<u8>, PinError> {
        let path = format!("third_party/{name}.ttl");
        if self.storage != "vendored"
            || self.path != path
            || self.version != version
            || self.url != url
            || self.spdx != spdx
        {
            return Err(PinError::Metadata(name.into()));
        }
        let path = root.join(path);
        let ttl = read_file(&path, 10 * 1024 * 1024, Some(self.bytes))?;
        let actual = format!("{:x}", Sha256::digest(&ttl));
        if actual != self.sha256 {
            return Err(PinError::Digest(path, self.sha256.clone(), actual));
        }
        TurtleParser::new()
            .for_reader(ttl.as_slice())
            .try_for_each(|triple| triple.map(&mut visit))
            .map_err(|e| PinError::Turtle(path, e))?;
        println!(
            "Verified {name} {version}: {} bytes, SHA-256 {}",
            ttl.len(),
            self.sha256
        );
        Ok(ttl)
    }
}

struct Verified {
    brick: extension::Brick,
    sources: [Vec<u8>; 3],
}

fn verify(root: &Path) -> Result<Verified, PinError> {
    const BRICK_URL: &str =
        "https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick.ttl";
    let path = root.join("pins/upstream.json");
    let pins: Pins = serde_json::from_slice(&read_file(&path, 64 * 1024, None)?)
        .map_err(|e| PinError::Manifest(path, e))?;
    if pins.revision != 1 {
        return Err(PinError::Revision(pins.revision));
    }
    let rec = pins.rec;
    if rec.version != "4.0"
        || rec.inlined_in != "brick"
        || rec.storage != "vendored"
        || rec.url != BRICK_URL
        || rec.sha256 != pins.brick.sha256
        || rec.spdx != "BSD-3-Clause"
        || rec.imports != "https://w3id.org/rec/recimports"
        || rec.source_commit != "c3984ed78232165226a8764567adc4223eddcb2f"
    {
        return Err(PinError::Rec);
    }
    let reference = pins.s223;
    let mirror_commit = reference
        .url
        .strip_prefix("https://raw.githubusercontent.com/open223/open223.info/")
        .and_then(|s| s.strip_suffix("/223p.ttl"));
    if !reference.reference_only
        || reference.storage != "reference"
        || reference.spdx != "Apache-2.0"
        || !mirror_commit.is_some_and(|s| lower_hex(s, 40))
        || !reference
            .version
            .strip_prefix("git:master@")
            .is_some_and(|s| lower_hex(s, 40))
        || !lower_hex(&reference.sha256, 64)
    {
        return Err(PinError::Reference);
    }

    let mut brick = extension::Brick::default();
    let ontology = pins
        .brick
        .verify(root, "Brick", "1.5.0", BRICK_URL, "BSD-3-Clause", |t| {
            brick.index(t)
        })?;
    let unit = pins.qudt_unit.verify(
        root,
        "unit",
        "3.3.0",
        "https://qudt.org/3.3.0/vocab/unit.ttl",
        "CC-BY-4.0",
        drop,
    )?;
    let quantity = pins.qudt_quantitykind.verify(
        root,
        "quantitykind",
        "3.3.0",
        "https://qudt.org/3.3.0/vocab/quantitykind.ttl",
        "CC-BY-4.0",
        |t| brick.index_quantity(t),
    )?;

    Ok(Verified {
        brick,
        sources: [ontology, unit, quantity],
    })
}

fn run() -> Result<(), qualification::Error> {
    let root = Path::new(".");
    let mut args = std::env::args_os().skip(1);
    let (mode, scratch) = match (args.next(), args.next(), args.next()) {
        (None, None, None) => (None, None),
        (Some(arg), None, None) if arg == "--check-extension" => {
            (Some(extension::Mode::Check), None)
        }
        (Some(arg), None, None) if arg == "--write-extension" => {
            (Some(extension::Mode::Write), None)
        }
        (Some(arg), Some(dir), None) if arg == "--qualify" => {
            (Some(extension::Mode::Check), Some(PathBuf::from(dir)))
        }
        _ => return Err(qualification::Error::Usage),
    };
    let verified = verify(root)?;
    if let Some(mode) = mode {
        let modules = extension::run(root, &verified.brick, mode)?;
        if let Some(dir) = scratch {
            // `core` is the only module. A second one fails here, where the
            // directory must be new, until each module is qualified beside `core`.
            for module in &modules {
                qualification::run(&dir, &verified.sources, module.bytes())?;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            if matches!(error, qualification::Error::Usage) {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
