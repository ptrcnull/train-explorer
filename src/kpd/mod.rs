use std::path::PathBuf;

use crate::error::{Error, error};

mod keys;
mod types;

pub use types::{Event, Route, Timetables, TrainStop, Stop};

use keys::validate_headers;

pub fn parse_csv(file_path: PathBuf) -> Result<Timetables, Error> {
    let timetable = std::fs::File::open(&file_path)
        .map_err(|err| error!("could not open file {file_path:?}: {err}"))?;

    let xz_reader = xz::read::XzDecoder::new(timetable);

    let utf_reader = encoding_rs_io::DecodeReaderBytesBuilder::new()
        .encoding(Some(encoding_rs::WINDOWS_1250))
        .build(xz_reader);

    let mut csv_reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(true)
        .from_reader(utf_reader);

    let headers = csv_reader
        .headers()
        .map_err(|err| error!("could not get headers: {err}"))?;
    validate_headers(headers);

    let mut tts = Timetables::new();

    for result in csv_reader.records() {
        let record = result.map_err(|err| error!("could not read csv record: {err}"))?;
        tts.add_record(&record)?;
    }

    tts.optimize();

    Ok(tts)
}
