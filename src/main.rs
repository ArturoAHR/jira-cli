use std::{env, rc::Rc};

mod models;

mod database;
use database::*;

mod ui;

mod io_utils;
use io_utils::*;

mod navigator;
use navigator::*;

fn main() {
    let database_file_path =
        env::var("JIRA_CLI_DATABASE_FILE_PATH").unwrap_or("./data.json".to_owned());

    let database = JiraDatabase::new(database_file_path);
    let mut navigator = Navigator::new(Rc::new(database));

    loop {
        clearscreen::clear().unwrap();

        let current_page = navigator.get_current_page();

        if current_page.is_none() {
            break;
        }
        let current_page = current_page.unwrap();

        if let Err(err) = current_page.draw_page() {
            println!("Error rendering page: {}\nPress enter to go back...", err);
            wait_for_key_press();
            if let Err(err) = navigator.handle_action(models::Action::NavigateToPreviousPage) {
                println!("Error going back: {}\nClosing the program.", err);
            }
            continue;
        }

        let input = get_user_input();

        if let Ok(Some(action)) = current_page.handle_input(&input) {
            if let Err(err) = navigator.handle_action(action) {
                println!("Error handling input: {}\nPress enter to continue...", err);
                wait_for_key_press();
            }
        }
    }
}
