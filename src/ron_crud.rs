use std::path::PathBuf;
use crate::Tab;
use std::error::Error;

pub fn get_filepath() -> PathBuf{
    PathBuf::from(std::env::var("HOME").expect("HOME not set"))
        .join(".local/share/quick_tab")
}

pub fn make_new_tab_dir() -> std::io::Result<()> {
    std::fs::create_dir_all(get_filepath())
}

pub fn read_file() -> Result<Tab, Box<dyn Error>> {
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::read_to_string(file_name)?;
    Ok(ron::from_str(&file)?)
    }

pub fn write_file(contents: String) -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    let backup = get_filepath().join("tab.bak");
    let temp = get_filepath().join("tab.tmp");
    if let Ok(true) = file_name.try_exists(){
        std::fs::copy(&file_name, &backup)?;
    }
    std::fs::write(&temp, contents)?;
    std::fs::rename(&temp, &file_name)
}

pub fn remove_file() -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    std::fs::remove_file(file_name)
}
