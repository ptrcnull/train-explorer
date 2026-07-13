use std::path::PathBuf;

use chrono::Utc;
use suppaftp::native_tls::TlsConnector;
use suppaftp::{NativeTlsConnector, NativeTlsFtpStream};
use xz::read::XzEncoder;

use crate::error::{Error, error};

pub fn download_csv(output_dir: PathBuf) -> Result<PathBuf, Error> {
    // let ftp_stream = NativeTlsFtpStream::connect("ftps.intercity.pl:21")
    //     .map_err(|err| error!("could not connect to FTP: {err}"))?;
    // let mut ftp_stream = ftp_stream
    //     .into_secure(
    //         NativeTlsConnector::from(TlsConnector::new().unwrap()),
    //         "ftps.intercity.pl",
    //     )
    //     .map_err(|err| error!("could not upgrade to FTPS: {err}"))?;
    //
    // ftp_stream
    //     .login("kpd_rozklad", "Xqhh36nD2qyD5")
    //     .map_err(|err| error!("could not log in: {err}"))?;
    //
    // ftp_stream
    //     .cwd("rozklad")
    //     .map_err(|err| error!("could not cwd into 'rozklad': {err}"))?;
    //
    // eprintln!("cwd rozklad");
    //
    // let mut stream = ftp_stream
    //     .retr_as_buffer("KPD_Rozklad.zip")
    //     .map_err(|err| error!("could not download file: {err}"))?;

    let mut stream = std::fs::File::open("./KPD_Rozklad.zip")
        .map_err(|err| error!("could not open zip file: {err}"))?;

    let date = Utc::now().date_naive().to_string();

    let mut archive_dir = output_dir;
    archive_dir.push("archive");
    archive_dir.push(date);
    std::fs::create_dir_all(&archive_dir)
        .map_err(|err| error!("could not create dir {archive_dir:?}: {err}"))?;

    loop {
        let zipfile = zip::read::read_zipfile_from_stream(&mut stream)
            .map_err(|err| error!("could not read zip file: {err}"))?;

        if zipfile.is_none() {
            break;
        }

        let mut zipfile = zipfile.unwrap();
        let filename = zipfile.name();

        let mut output_path = archive_dir.clone();
        output_path.push(filename.to_string() + ".xz");

        eprintln!("unpacking {} to {:?}", filename, output_path);

        if std::fs::exists(&output_path)
            .map_err(|err| error!("could not check for existence: {err}"))?
        {
            continue;
        }

        let mut file = std::fs::File::create(output_path)
            .map_err(|err| error!("could not create output file {filename}: {err}"))?;

        let mut compressor = XzEncoder::new(&mut zipfile, 9);

        std::io::copy(&mut compressor, &mut file)
            .map_err(|err| error!("could not write file: {err}"))?;
    }

    // println!("Current directory: {}", ftp_stream.pwd().unwrap());
    Ok(archive_dir)
}
