use clap::{Arg, ArgAction, Command, value_parser};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
mod ron_crud;
fn start_prog() -> Command {
    let prog =
        Command::new("quick_tab").arg(Arg::new("test").short('t').help("test to show function"));
    prog
}
#[derive(Serialize, Deserialize)]
pub struct Tab{
    inventory: HashMap<String, u16>,
    activetab: HashMap<String, u16>,
}

fn init_tab(){
    ron_crud::make_new_tab_dir().expect("could not make tab dir");
    ron_crud::make_new_tab_file();
    let create_tab = Tab{
        inventory: HashMap::new(),
        activetab: HashMap::new(),
    };
    let new_tab = ron::to_string(&create_tab).expect("failed to convert");
    ron_crud::write_file(new_tab).expect("failed to write");
}

fn delete_tab(){
    ron_crud::remove_file().expect("Could not delete file");
}

fn add_item(name: &String, price: u16) {
    // TODO: Flesh this out with rson_rs handling
    let mut current = ron_crud::read_file();
    let exists = current.inventory.contains_key(name);
    if !exists{
        current.inventory.insert(name.to_string(), price);
    }
    let added = ron::to_string(&current).expect("Failed to convert");
    ron_crud::write_file(added).expect("could not write file");
}

fn pay_tab() {
    let mut current = ron_crud::read_file();
    current.activetab.clear();
    let added = ron::to_string(&current).expect("Failed to convert");
    ron_crud::write_file(added).expect("could not write file");
}

fn add_tab(name: &String, amount: u16) {
    let mut current = ron_crud::read_file();
    let item_exists = current.inventory.contains_key(name);
    if !item_exists{
        eprintln!("Item does not exist!");
        return
    }
    *current.activetab.entry(name.to_string()).or_insert(0) += amount;
    let added = ron::to_string(&current).expect("Failed to convert");
    ron_crud::write_file(added).expect("could not write file");
}

fn print_total(breakdown: bool) {
    let current = ron_crud::read_file();
    if breakdown{
        for (name, amount) in &current.activetab{
            println!("{name}: {amount}\n");
        }
    }
    let mut total: u16 = 0;
    for (_name, amount) in &current.activetab{
        total += amount;
    }
    println!("total: {total}\n");
}

fn main() {
    let mut run = start_prog();
    run = run
        .subcommand(
            Command::new("init")
                .about("Initializes docs")
            )
        .subcommand(
            Command::new("delete")
                .about("Deletes tab")
            )
        .subcommand(
            Command::new("additem")
                .about("Adds new items to tab inventory")
                .arg(
                    Arg::new("name")
                        .short('n')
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
            let name = sub.get_one::<String>("name").expect("name is required");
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
        Some(("init", _sub)) =>{
            init_tab();
        }
        Some(("delete", _sub)) =>{
            delete_tab();
        }
        _ => eprintln!("No arguments passed properly"),
    }
}
