use std::ops::DerefMut as _;

use xz::read::XzEncoder;

use crate::{
    download::output::OutputFile,
    error::{Error, WithError as _, error},
};

pub fn repack(mut file: OutputFile) -> Result<(), Error> {
    let archive_dir = file.dir().to_owned();

    loop {
        let zipfile = zip::read::read_zipfile_from_stream(file.deref_mut())
            .map_err(|err| error!("could not read zip file: {err}"))?;

        let Some(mut zipfile) = zipfile else { break };

        let filename = zipfile.name();

        let output_filename = format!("{filename}.xz");
        let mut output_file = OutputFile::open(&archive_dir, &output_filename)
            .with_err_msg("could not create output file")?;

        let mut compressor = XzEncoder::new(&mut zipfile, 9);

        eprintln!("compressing into {output_filename}");

        output_file
            .copy_from(&mut compressor)
            .with_err_msg("could not write file")?;
        output_file
            .finalize()
            .with_err_msg("could not finalize file")?;
    }

    Ok(())
}
