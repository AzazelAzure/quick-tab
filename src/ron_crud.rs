use std::path::PathBuf;
use crate::Tab;

pub fn get_filepath() -> PathBuf{
    PathBuf::from(std::env::var("HOME").expect("HOME not set"))
        .join(".local/share/quick_tab")
}

pub fn make_new_tab_dir() -> std::io::Result<()> {
    let filepath = get_filepath();
    std::fs::create_dir_all(filepath)
}

pub fn make_new_tab_file(){
    let file_name = get_filepath().join("tab.ron");
    let _file = std::fs::File::create(file_name);
}

pub fn read_file() -> Tab {
    let file_name = get_filepath().join("tab.ron");
    let file = std::fs::read_to_string(file_name).expect("FILE NOT FOUND");
    ron::from_str(&file).unwrap()
    }

pub fn write_file(contents: String) -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    std::fs::write(file_name, contents)
}

pub fn remove_file() -> std::io::Result<()>{
    let file_name = get_filepath().join("tab.ron");
    std::fs::remove_file(file_name)
}
