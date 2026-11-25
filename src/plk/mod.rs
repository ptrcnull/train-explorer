use std::collections::HashMap;

use serde::{Deserialize, Deserializer};

use crate::{
    error::{Error, WithError as _, bail},
    macros::timed,
};

#[derive(Debug, Deserialize)]
pub struct MapObject {
    #[serde(rename(deserialize = "objectId"))]
    pub object_id: u32,
    #[serde(deserialize_with = "get_clean_name")]
    pub name: String,
    #[serde(rename(deserialize = "objectOverName"))]
    object_over_name: String,
    #[serde(rename(deserialize = "prevObjectId"))]
    prev_object_id: u32,
    #[serde(rename(deserialize = "nextObjectId"))]
    next_object_id: u32,
}

const REPLACEMENTS: [(&str, &str); 12] = [
    ("Roz.", "R"),
    ("R.", "R"),
    ("R ", "R"),
    ("Gt.", "GT"),
    ("pzs", "PZS"),
    ("  ", " "),
    (".R", ". R"),
    // ugh:
    ("Tarnowskieg.", "Tarnowskie Góry "),
    ("Zdziesz. Z-Dy Koksow.", "Zdzieszowice Zakładyy Koksownicze"),
    ("Rakowice Żwir.", "Rakowice Żwirownia"),
    ("ZDUŃSKA WOLA KA.", "Zduńska Wola Karsznice"),
    ("Zajączkowo Tcz. War.", "Zajączkowo Tczewskie Warsztaty"),
];

fn get_clean_name<'de, D>(deser: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let mut name: String = Deserialize::deserialize(deser)?;
    name = name.trim().to_owned();

    for (from, to) in REPLACEMENTS {
        if name.contains(from) {
            name = name.replace(from, to);
        }
    }

    if !name.contains(|c: char| c.is_lowercase())
        && !name.contains("INBAP")
        && !name.contains("POLHO")
        && !name.contains("{{")
    {
        let mut should_caps = true;
        name = name
            .chars()
            .flat_map(|c| {
                if should_caps {
                    should_caps = false;
                    vec![c]
                } else {
                    if c == ' ' {
                        should_caps = true;
                    }
                    c.to_lowercase().collect()
                }
            })
            .collect::<String>();
    }

    if !name.contains('.') {
        return Ok(name);
    }

    let mut chars = name.chars().peekable();
    let mut new_name = String::with_capacity(name.len());

    while let Some(char) = chars.next() {
        new_name.push(char);
        if char == '.'
            && let Some(next) = chars.peek()
            && next != &' '
        {
            new_name.push(' ');
        }
    }

    Ok(new_name)
}

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(rename(deserialize = "MapObjects"))]
    pub map_objects: Vec<MapObject>,
}

pub fn get_map_points() -> Result<HashMap<u32, MapObject>, Error> {
    let body: String = timed!("fetch plk stops", {
        let res = ureq::get("https://skrj.plk-sa.pl/kalkulacja/js/PLKMapData_2024_2025.js.php")
            .call()
            .with_err_msg("http error")?;

        if !res.status().is_success() {
            bail!("HTTP error: {}", res.status());
        }

        res.into_body()
            .read_to_string()
            .with_err_msg("could not get response")?
    });

    let response: Response = timed!("parse plk stops", {
        serde_json::from_str(body[14..].trim_end_matches(";"))
            .with_err_msg("could not parse response")?
    });

    let mut objects = response
        .map_objects
        .into_iter()
        .map(|obj| (obj.object_id, obj))
        .collect::<HashMap<_, _>>();

    let mut new_names = HashMap::new();

    for (id, obj) in &objects {
        if !obj.name.contains('.') || obj.name.contains("Św.") {
            continue;
        }

        let mut names: Vec<&str> = vec![];

        if !obj.object_over_name.is_empty() {
            names.push(&obj.object_over_name);
        }
        if let Some(prev) = objects.get(&obj.prev_object_id) {
            names.push(&prev.name);
        }
        if let Some(next) = objects.get(&obj.next_object_id) {
            names.push(&next.name);
        }
        if names.is_empty() {
            continue;
        }

        for name in names {
            let found = name
                .split(' ')
                .zip(obj.name.split(' '))
                .take_while(|(full_word, abbr)| {
                    if abbr.contains(|c: char| c.is_ascii_digit()) {
                        return false;
                    }

                    let abbr = abbr.trim_end_matches('.');
                    full_word.starts_with(abbr)
                        || full_word.to_lowercase().starts_with(&abbr.to_lowercase())
                        || full_word.chars().next() == abbr.chars().next()
                })
                .collect::<(Vec<&str>, Vec<&str>)>();

            if !found.0.is_empty() {
                let from = found.1.join(" ");
                let to = found.0.join(" ");
                let new_name = obj.name.replace(&from, &to);

                if new_name == obj.name {
                    continue;
                }

                new_names.insert(*id, new_name);
                break;
            }
        }
    }

    for (id, name) in new_names {
        let Some(obj) = objects.get_mut(&id) else {
            continue;
        };

        // eprintln!("{} -> {name}", obj.name);

        obj.name = name;
    }

    Ok(objects)
}
