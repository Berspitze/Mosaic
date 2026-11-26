use std::fs;
use std::io;
use std::path::Path;

pub fn get_entry_size(path: &Path) -> io::Result<u64> {
    let metadata = fs::metadata(path)?;

    if metadata.is_file() {
        return Ok(metadata.len());
    }

    if metadata.is_dir() {
        let mut total_size = 0;

        for entry in fs::read_dir(path)? {
            let entry = entry?;
            total_size += get_entry_size(&entry.path())?;
        }

        return Ok(total_size);
    }

    Ok(0)
}
