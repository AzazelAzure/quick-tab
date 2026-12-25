use clap::{Arg, ArgAction, Command, Parser, value_parser};
use rson_rs::{from_str, to_string_compact, to_string_pretty};
use serde::{Deserialize, Serialize};
fn start_prog() -> Command {
    let prog =
        Command::new("quick_tab").arg(Arg::new("test").short('t').help("test to show function"));
    prog
}

fn add_item(name:String, price: u16) {
    // TODO: Flesh this out with rson_rs handling
}

fn main() {
    let mut run = start_prog();
    run = run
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
            let price = *sub.get_one::<u16>("price").expect("price is required");
            add_item(name, price);
        }
        Some(("pay", sub)) => {
            pay_tab();
        }
        Some(("addtab", sub)) => {
            let name = sub.get_one::<String>("item").expect("item is required");
            let amount = *sub.get_one::<u16>("amount");
            add_tab(name, amount);
        }
        Some(("total", sub)) => {
            breakdown = get_flag("breakdown");
            print_total(breakdown);
        }
        _ => error!("No arguments passed properly"),
    }
}
