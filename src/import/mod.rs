use std::path::PathBuf;

use crate::{
    compat::JResponse,
    db::Database,
    error::{Error, WithError as _, bail},
    kpd::{self, Timetables},
    macros::timed,
};

pub fn from_json(path: PathBuf, mut db: Database) -> Result<(), Error> {
    let mut file = std::fs::File::open(&path).with_err_msg("could not open file")?;
    let res: JResponse =
        serde_json::from_reader(&mut file).with_err_msg("could not deserialize data")?;
    let date = path
        .with_extension("")
        .file_name()
        .with_err_msg("no filename")?
        .to_string_lossy()
        .into_owned();

    if date.len() != 10 || date.chars().nth(4) != Some('-') || date.chars().nth(7) != Some('-') {
        bail!("invalid date: {date}");
    }

    let kpd = Timetables::from_legacy(&date, res).with_err_msg("could not mangle trains")?;
    db.insert_kpd(&kpd).with_err_msg("could not insert data")?;

    Ok(())
}

pub fn from_csv_xz(path: PathBuf, mut db: Database) -> Result<(), Error> {
    let timetables = timed!("parse csv", kpd::parse_csv(path)?);

    db.insert_kpd(&timetables)?;

    Ok(())
}
