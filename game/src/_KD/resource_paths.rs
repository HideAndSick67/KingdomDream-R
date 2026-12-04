//! Таблица совместимости старых путей после раскладки Vicho в Resources.
//! Источник ресурсов: KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Подключается внутри стандартного корня; отдельного пакета больше нет.

use std::{fs, io::ErrorKind, path::Path};

use astrocore_resources::Resources;

const ROOT: &str = "Resources";
const PATHS: &str = "Metadata/_KD/ResourceImports/paths.tsv";

pub(crate) fn mount_aliases(resources: &mut Resources) -> Result<(), String> {
    let file = Path::new(ROOT).join(PATHS);
    let records = match fs::read_to_string(&file) {
        Ok(records) => records,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", file.display())),
    };
    for (index, line) in records.lines().enumerate() {
        let Some((logical, physical)) = line.split_once('\t') else {
            return Err(format!("{}:{}: ожидалась пара путей", file.display(), index + 1));
        };
        resources.alias_file(ROOT, logical, physical).map_err(|error| {
            format!("{}:{}: {error}", file.display(), index + 1)
        })?;
    }
    Ok(())
}
