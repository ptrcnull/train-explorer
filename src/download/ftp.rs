use std::{path::Path, str::FromStr as _};

use chrono::{DateTime, Utc};
use suppaftp::{NativeTlsConnector, NativeTlsFtpStream, native_tls::TlsConnector, types::FileType};

use crate::{
    download::output::OutputFile,
    error::{Error, WithError as _, bail, error},
};

pub fn download(
    output_dir: &Path,
    password: &str,
    quiet: bool,
) -> Result<Option<OutputFile>, Error> {
    let ftp_stream = NativeTlsFtpStream::connect("ftps.intercity.pl:21")
        .map_err(|err| error!("could not connect to FTP: {err}"))?;

    let mut ftps_stream = ftp_stream
        .into_secure(
            NativeTlsConnector::from(TlsConnector::new().unwrap()),
            "ftps.intercity.pl",
        )
        .with_err_msg("could not upgrade to FTPS")?;

    ftps_stream
        .login("kpd_rozklad", password)
        .map_err(|err| error!("could not log in: {err}"))?;

    ftps_stream
        .cwd("rozklad")
        .map_err(|err| error!("could not cwd into 'rozklad': {err}"))?;

    ftps_stream.set_mode(suppaftp::Mode::Passive);
    ftps_stream.set_passive_nat_workaround(true);
    ftps_stream
        .transfer_type(FileType::Binary)
        .with_err_msg("could not set transfer type")?;

    let file_list = ftps_stream
        .list(None)
        .with_err_msg("could not list files")?
        .into_iter()
        .map(|file| {
            suppaftp::list::File::from_str(&file).with_err_msg("could not parse file entry")
        })
        .collect::<Result<Vec<_>, Error>>()?;

    let Some(rozklad) = file_list
        .iter()
        .find(|entry| entry.name() == "KPD_Rozklad.zip")
    else {
        bail!("file 'KPD_Rozklad.zip' not found on the server");
    };

    let epoch = rozklad
        .modified()
        .duration_since(std::time::UNIX_EPOCH)
        .with_err_msg("could not calculate modified time")?;
    let datetime = DateTime::<Utc>::from_timestamp(epoch.as_secs() as i64, 0)
        .with_err_msg("could not convert mtime to timestamp")?;
    let date = datetime.date_naive().to_string();

    let archive_dir = output_dir.join("archive").join(date);

    if archive_dir.join("KPD_Rozklad.csv.xz").exists() {
        return Ok(None);
    }

    std::fs::create_dir_all(&archive_dir)
        .map_err(|err| error!("could not create dir {archive_dir:?}: {err}"))?;

    let mut stream = ftps_stream
        .retr_as_stream("KPD_Rozklad.zip")
        .map_err(|err| error!("could not download file: {err}"))?;

    let mut file = OutputFile::open(&archive_dir, "KPD_Rozklad.zip")?;
    let copied = file.copy_from(&mut stream)?;

    if !quiet {
        eprintln!("received {copied} bytes");
    }

    Ok(Some(file))
}
