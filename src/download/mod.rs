use std::path::Path;

use crate::error::{Error, WithError};

mod compress;
mod ftp;
mod output;

pub fn download(output_dir: &Path, password: &str) -> Result<(), Error> {
    let file = ftp::download(output_dir, password).with_err_msg("ftp download failed")?;
    let Some(file) = file else {
        eprintln!("file already exists");
        return Ok(());
    };

    compress::repack(file)
}
