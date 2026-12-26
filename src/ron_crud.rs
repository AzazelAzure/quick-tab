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

pub fn make_new_tab_file()-> Result<(), Box<dyn Error>>{
    let file_name = get_filepath().join("tab.ron");
    let backup = file_name.join(".bak");
    let _file = std::fs::File::create(file_name)?;
    let _bk_file = std::fs::File::create(backup)?;
    Ok(())
}

pub fn read_file() -> Result<Tab, Box<dyn Error>> {
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::read_to_string(file_name)?;
    Ok(ron::from_str(&file)?)
    }

pub fn write_file(contents: String) -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    let backup = file_name.join(".bak");
    let temp = file_name.join(".tmp");
    if let Err(e) = std::fs::copy(&file_name, &backup){
        Err(e)
    } else if let Err(e) = std::fs::write(&temp, contents){
        Err(e)
    } else {
        std::fs::rename(&temp, &file_name)
    }
}

pub fn remove_file() -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    std::fs::remove_file(file_name)
}
