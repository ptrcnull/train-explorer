use std::path::Path;

use crate::error::{Error, WithError};

mod compress;
mod ftp;
mod output;

pub fn download(output_dir: &Path, password: &str, quiet: bool) -> Result<(), Error> {
    let file = ftp::download(output_dir, password, quiet).with_err_msg("ftp download failed")?;
    let Some(file) = file else {
        if !quiet {
            eprintln!("file already exists");
        }
        return Ok(());
    };

    compress::repack(file)
}
