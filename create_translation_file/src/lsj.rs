//! Reading the Perseus TEI P4 LSJ files.

use std::error::Error;
use std::path::{Path, PathBuf};

use quick_xml::XmlVersion;
use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::entry::Entry;

const ENTRY_TAG: &str = "entryFree";

/// The `*.xml` files directly in `dir`, sorted by name.
pub fn xml_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let cannot = |e: std::io::Error| format!("{}: cannot read: {e}", dir.display());
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(cannot)? {
        let path = entry.map_err(cannot)?.path();
        if path.is_file() && path.extension().is_some_and(|e| e == "xml") {
            files.push(path);
        }
    }
    if files.is_empty() {
        return Err(format!("{}: no .xml files", dir.display()));
    }
    files.sort();
    Ok(files)
}

/// Calls `f` on every entry of the file whose key satisfies `want`, in
/// document order. Returns the number of entries in the file.
///
/// The file is read into memory (the largest LSJ file is 43 MB) and scanned
/// with the event reader. Each wanted `<entryFree>...</entryFree>` span is cut
/// out and deserialized on its own, so only one parsed entry exists at a time,
/// and entries that aren't wanted are never deserialized.
pub fn for_each_entry(
    path: &Path,
    mut want: impl FnMut(&str) -> bool,
    mut f: impl FnMut(Entry) -> Result<(), Box<dyn Error>>,
) -> Result<u64, Box<dyn Error>> {
    let xml = std::fs::read_to_string(path)
        .map_err(|e| format!("{}: cannot read: {e}", path.display()))?;
    let mut reader = Reader::from_str(&xml);
    let mut seen = 0u64;

    loop {
        let start = reader.buffer_position() as usize;
        let event = reader
            .read_event()
            .map_err(|e| format!("{}: at byte {start}: {e}", path.display()))?;
        match event {
            Event::Start(e) if e.local_name().as_ref() == ENTRY_TAG => {
                seen += 1;
                let key = match e.try_get_attribute("key")? {
                    Some(attr) => attr.normalized_value(XmlVersion::Explicit1_0)?.into_owned(),
                    None => String::new(),
                };
                let end_tag = e.to_end().into_owned();
                reader.read_to_end(end_tag.name())?;
                if !want(&key) {
                    continue;
                }
                let end = reader.buffer_position() as usize;
                let entry: Entry = quick_xml::de::from_str(&xml[start..end]).map_err(|err| {
                    format!("{}: entry {key:?} at byte {start}: {err}", path.display())
                })?;
                f(entry)?;
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(seen)
}
