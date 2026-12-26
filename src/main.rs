use clap::{Arg, ArgAction, Command, value_parser};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
mod ron_crud;
fn start_prog() -> Command {
    Command::new("quick_tab").arg(Arg::new("test").short('t').help("test to show function"))
}
#[derive(Serialize, Deserialize)]
pub struct Tab{
    inventory: HashMap<String, u16>,
    activetab: HashMap<String, u16>,
}

fn init_tab(){
    if let Err(e) = ron_crud::make_new_tab_dir(){
        eprintln!("Could not make new tab directory: {e}");
        std::process::exit(1);
    }
    if let Err(e) = ron_crud::make_new_tab_file(){
        eprintln!("Could not make new tab file: {e}");
        std::process::exit(1);
    }
    let create_tab = Tab{
        inventory: HashMap::new(),
        activetab: HashMap::new(),
    };
    mod_tab(create_tab);
}

fn delete_tab(){
    ron_crud::remove_file().expect("Could not delete file");
}

fn get_tab() -> Tab {
    let get_tab = ron_crud::read_file();
    match get_tab{
        Ok(tab) => tab,
        Err(e) => {
            eprintln!("Error! Could not open file: {e}");
            std::process::exit(1);
        }
    }
}

fn mod_tab(data: Tab){
    let add = ron::to_string(&data).expect("Failed to convert");
    if let Err(e) = ron_crud::write_file(add){
        eprintln!("Error saving data: {e}");
        std::process::exit(1);
    }
    println!("Saved successfully.\n");
}

fn add_item(name: &String, price: u16) {
    let mut current = get_tab();
    let exists = current.inventory.contains_key(name);
    if !exists{
        current.inventory.insert(name.to_string(), price);
    }
    mod_tab(current);
}

fn pay_tab() {
    let mut current = get_tab();
    current.activetab.clear();
    mod_tab(current);
}

fn add_tab(name: &String, amount: u16) {
    let mut current = get_tab();
    let item_exists = current.inventory.contains_key(name);
    if !item_exists{
        eprintln!("Item does not exist!");
        return
    }
    *current.activetab.entry(name.to_string()).or_insert(0) += amount;
    mod_tab(current);
    print_total(false);
}

fn print_total(breakdown: bool) {
    let current = get_tab();
    let mut total: u16 = 0;
    for (name, amount) in &current.activetab{
        let mut item_total: u16 = 0;
        if let Some(price) = current.inventory.get(name){
            item_total += amount * price;
            total += item_total;
        }
        if breakdown{
            println!("{name} amount:{amount} total:{item_total}\n");
        }
    }
    println!("total: {total}\n");
}

fn main() {
    if let Ok(false) = ron_crud::get_filepath().join("tab.ron").try_exists(){
        init_tab();
    }
    let mut run = start_prog();
    run = run
        .subcommand(
            Command::new("delete")
                .about("Deletes tab")
            )
        .subcommand(
            Command::new("additem")
                .about("Adds new items to tab inventory")
                .arg(
                    Arg::new("item")
                        .short('i')
                        .value_parser(value_parser!(String))
                        .required(true),
                )
                .arg(
                    Arg::new("price")
                        .short('p')
                        .value_parser(value_parser!(u16).range(1..))
                        .required(true),
                ),
        )
        .subcommand(Command::new("pay").about("pays tab to 0"))
        .subcommand(
            Command::new("addtab")
                .about("adds an amount to the tab")
                .arg(
                    Arg::new("item")
                        .help("Name of item to add")
                        .short('i')
                        .value_parser(value_parser!(String))
                        .required(true),
                )
                .arg(
                    Arg::new("amount")
                        .short('a')
                        .value_parser(value_parser!(u16).range(1..))
                        .default_value("1"),
                ),
        )
        .subcommand(
            Command::new("total").about("get current tab total").arg(
                Arg::new("breakdown")
                    .help("with breakdown by item")
                    .short('b')
                    .action(ArgAction::SetTrue),
            ),
        );
    let matches = run.get_matches();
    match matches.subcommand() {
        Some(("additem", sub)) => {
            let name = sub.get_one::<String>("item").expect("name is required");
            let price = sub.get_one::<u16>("price").expect("price is required");
            add_item(name, *price);
        }
        Some(("pay", _sub)) => {
            pay_tab();
        }
        Some(("addtab", sub)) => {
            let name = sub.get_one::<String>("item").expect("item is required");
            let amount = sub.get_one::<u16>("amount").expect("amount is required");
            add_tab(name, *amount);
        }
        Some(("total", sub)) => {
            let breakdown = sub.get_flag("breakdown");
            print_total(breakdown);
        }
        Some(("delete", _sub)) =>{
            delete_tab();
        }
        _ => eprintln!("No arguments passed properly"),
    }
}
