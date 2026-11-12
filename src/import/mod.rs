use std::{collections::HashSet, path::PathBuf};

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

pub fn from_csv_xz(path: PathBuf, db: &mut Database) -> Result<(), Error> {
    let timetables = timed!("parse csv", kpd::parse_csv(path)?);

    db.insert_kpd(&timetables)?;

    Ok(())
}

pub fn from_csv_dir(path: PathBuf, mut db: Database) -> Result<(), Error> {
    let entries = std::fs::read_dir(&path).with_err_msg("could not read entries")?;

    let all_dates = db.get_kpd_dates()?;
    let all_dates = all_dates.into_iter().collect::<HashSet<String>>();

    let mut dates = vec![];

    for entry in entries {
        let entry = entry.with_err_msg("could not read dir entry")?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if all_dates.contains(&name) {
            continue;
        }
        dates.push(name);
    }
    dates.sort();

    for date in dates {
        let xz_path = path.join(&date).join("KPD_Rozklad.csv.xz");
        eprintln!("importing {date}:");
        from_csv_xz(xz_path, &mut db)?;
        db.save_kpd_date(&date)?;
    }

    Ok(())
}
