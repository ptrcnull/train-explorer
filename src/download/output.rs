use std::{
    fs::File,
    io::{Read, Seek as _, SeekFrom},
    ops::{Deref, DerefMut},
    path::{Path, PathBuf},
};

use crate::error::{Error, WithError as _, error};

pub struct OutputFile {
    filename: String,
    path: PathBuf,
    file: File,
    finished: bool,
}

impl OutputFile {
    pub fn open(directory: &Path, filename: &str) -> Result<Self, Error> {
        let tmp_filename = format!(".tmp.{filename}");
        let path = directory.join(tmp_filename);

        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .create(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .with_err(|| error!("could not create temporary file at {}", path.display()))?;

        file.seek(SeekFrom::Start(0))
            .with_err_msg("could not seek back in the file")?;

        Ok(Self {
            filename: filename.to_owned(),
            path: path.to_path_buf(),
            file,
            finished: false,
        })
    }

    pub fn dir(&self) -> &Path {
        self.path.parent().unwrap()
    }

    pub fn copy_from<R: Read>(&mut self, mut reader: R) -> Result<u64, Error> {
        let copied =
            std::io::copy(&mut reader, &mut self.file).with_err_msg("could not save file")?;

        self.file
            .set_len(copied)
            .with_err_msg("could not trim file")?;
        self.file
            .seek(SeekFrom::Start(0))
            .with_err_msg("could not seek back in the file")?;

        Ok(copied)
    }

    pub fn finalize(&mut self) -> Result<(), Error> {
        let new_path = self.path.with_file_name(&self.filename);
        std::fs::rename(&self.path, new_path).with_err_msg("could not rename file")?;
        self.finished = true;
        Ok(())
    }
}

impl Drop for OutputFile {
    fn drop(&mut self) {
        if !self.finished {
            std::fs::remove_file(&self.path).unwrap()
        }
    }
}

impl Deref for OutputFile {
    type Target = File;

    fn deref(&self) -> &Self::Target {
        &self.file
    }
}

impl DerefMut for OutputFile {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.file
    }
}
