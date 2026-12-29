use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    // ANCHOR: path_pair
    let base = Path::new("var/log");
    let full: PathBuf = base.join("app.log");
    println!(
        "parent={:?}, ext={:?}, utf8={:?}, display={}",
        full.parent(),
        full.extension(),
        full.to_str(),
        full.display()
    );
    // ANCHOR_END: path_pair

    // ANCHOR: buffered_io
    let tmp_path = std::env::temp_dir().join("rustroot_buf_io_demo.txt");

    {
        let file = File::create(&tmp_path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "INFO service started")?;
        writeln!(writer, "INFO listening on 8080")?;
        writer.flush()?;
    }

    let file = File::open(&tmp_path)?;
    let reader = BufReader::new(file);
    let line_count = reader.lines().count();
    println!("buffered lines read = {line_count}");

    let _ = std::fs::remove_file(&tmp_path);
    // ANCHOR_END: buffered_io
    Ok(())
}
