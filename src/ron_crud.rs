use ron::{from_str, to_string};
use std::fs::{create_dir_all, File};
use std::path::PathBuf;
use crate::Tab;

pub fn get_filepath() -> PathBuf{
    let path = PathBuf::from(std::env::var("HOME").expect("HOME not set"))
        .join(".local/share/quick_tab");
    path
}

pub fn make_new_tab_dir() -> std::io::Result<()> {
    let filepath = get_filepath();
    let created = std::fs::create_dir_all(filepath);
    created
}

pub fn make_new_tab_file(){
    let file_name = get_filepath().join("tab.ron");
    let mut file = std::fs::File::create(file_name);
}

pub fn read_file() -> Tab {
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::read_to_string(file_name).expect("FILE NOT FOUND");
    let mut contents = ron::from_str(&file).unwrap();
    contents
}

pub fn write_file(contents: String) -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::write(file_name, contents);
    file
}

pub fn remove_file() -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::remove_file(file_name);
    file
}
