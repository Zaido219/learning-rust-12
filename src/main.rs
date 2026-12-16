// - [ ] Contact book using HashMap
// 20) Exit dialog for the Screen
// 21) ... Bonus add search contact by name

use std::{collections::HashMap, io::SeekFrom::Current};
use std::io::{self, Write};

// 1) create Contact model (name, phone_num, email)
struct Contact{
    name:String,
    phone_num:u32,
    email:String
}

// 2) create a Repository
// 3) repository has a field next_id 1 assign it each add then increment

struct  Repository{
    // 4) creata hash map (unique_key, Contact)
    contact_db: HashMap<u16, Contact>,
    next_id:u16
}

impl  Repository {
    fn new() -> Self{
        Repository { 
            contact_db: HashMap::new(), 
            next_id: 1
        }
    }
    // 5) create repository method create_contact
    fn create_contact(&mut self, new_contact:Contact){
        let new_contact:Contact = Contact{
            email:new_contact.email,
            name:new_contact.name,
            phone_num:new_contact.phone_num
        };
        let id:u16 = self.generate_id();
        
        self.contact_db.insert(id, new_contact);
    }
    // helper method to generate new id
    fn generate_id(&mut self) -> u16{
        let new_id:u16 = self.next_id + 1;
        // save the new id to state
        self.next_id = new_id;
        return new_id;
    }
    // 6) create repository method update_contact
    // I will cheat here for simplicity, only updates name.
    fn update_contact(&mut self, target_id:u16, new_name:String) -> bool{
        let c = self.search_contact_mut(target_id);
        match c {
            Some(c) =>{
                c.name = new_name;
                true
            }
            None => false
        }
    }
    // helper method to search contact by name
    fn search_contact_mut(&mut self, target_id:u16) -> Option<&mut Contact>{
        let c:Option<&mut Contact> = self.contact_db.get_mut(&target_id);        

        match c  {
            Some(c) => Some(c),
            None => None
        }
    }
    // helper method to search contact by name (readonly)
    fn search_contact(&self, target_id:u16) -> Option<&Contact>{
        let c:Option<&Contact> = self.contact_db.get(&target_id);        

        match c  {
            Some(c) => Some(c),
            None => None
        }
    }
    // 7) create repo method read_contact
    fn read_contact(&self, target_id:u16) -> Option<&Contact>{
        let c = self.search_contact(target_id);

        match c {
            Some(c) => Some(c),
            None => None
        }
        
    }
    // 8) create repo method delete_contact
    fn delete_contact(&mut self, target_id:u16) -> Option<Contact>{
        let c:Option<Contact> = self.contact_db.remove(&target_id);

        match c {
            Some(c) => Some(c),
            None => None
        }
    }
    // 9) create repo method list_contacts()
    fn list_contact(&self) -> Vec<(&u16, &Contact)>{
        let mut contacts:Vec<(&u16, &Contact)> = Vec::new();

        for c in self.contact_db.iter(){
            contacts.push(c);
        }

        contacts
    }
}

// 10) Create ContactBook (viewmodel)
// 11) ContactBook has field repo:Repository

struct ContactBook{
    contacts:Repository
}

impl ContactBook {
    // 12) create contact book method: add_new_contact()
    fn add_new_contact(&mut self, new_contact:Contact){
        self.contacts.create_contact(new_contact);
    }
    // helper methods that sanitizes strings
    fn sanitize_string(&self, input_string:String) -> String{
        input_string.trim().to_string()
    }
    // 13) create contact book method: edit_contact()
    fn edit_contact(&mut self, target_id:u16, new_name:String){
        let s_new_name = self.sanitize_string(new_name);

        self.contacts.update_contact(target_id, s_new_name);
    }
    // 14) create contact book method: view_contact()
    fn view_contact(&self, target_id:u16) -> String{
        let c = self.contacts.read_contact(target_id);

        match c {
            Some(c) => {
                format!("Name: {} | Email: {} | Phone number: {}", c.name, c.email, c.phone_num)
            }
            None => "Contact not found".to_string()
        }
    }
    // 15) create contact book method: delete_contact()
    fn delete_contact(&mut self, target_id:u16) -> String{
        let c = self.contacts.delete_contact(target_id);

        match c {
            Some(c) => {
                format!("Contact deleted. Was {}, num {}", c.name, c.phone_num)
            }
            None => "Something wrong happened".to_string()
        }
    }
    // 16) create contact book method: show_contacts()
    fn show_contacts(&self){
        let contacts = self.contacts.list_contact();

        for (id, contact)in contacts{
            println!("{}) Name: {}   Number: {}    Email: {}", id, contact.name, contact.phone_num, contact.email)
        }
    }
}

// 17) Create Screen(view)
// 18) screen has field ContactBook
struct Screen{
    contact_book:ContactBook
}

impl Screen {
     // reads one line from the user, already trimmed
    fn prompt(&self, message: &str) -> String {
        print!("{}", message);
        io::stdout().flush().expect("failed to flush stdout");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("failed to read line");

        input.trim().to_string()
    }
    // asks for an id; tells the user and returns None if it isn't a valid u16
    fn prompt_id(&self) -> Option<u16> {
        match self.prompt("Contact id: ").parse::<u16>() {
            Ok(id) => Some(id),
            Err(_) => {
                println!("Invalid id.");
                None
            }
        }
    }
    
    // 19) create menu for the user that maps to what ContactBook can do
    fn menu(&mut self) {
        loop {
            println!("\n=== Contact Book ===");
            println!("1. Add contact");
            println!("2. Edit contact name");
            println!("3. View contact");
            println!("4. Delete contact");
            println!("5. List contacts");
            println!("0. Quit");

            let choice = self.prompt("Choose an option: ");

            match choice.as_str() {
                "1" => {
                    let name = self.prompt("Name: ");
                    let phone_num = match self.prompt("Phone number: ").parse::<u32>() {
                        Ok(n) => n,
                        Err(_) => {
                            println!("Invalid phone number.");
                            continue;
                        }
                    };
                    let email = self.prompt("Email: ");

                    self.contact_book.add_new_contact(Contact { name, phone_num, email });
                    println!("Contact added.");
                }
                "2" => {
                    let Some(id) = self.prompt_id() else { continue };
                    let new_name = self.prompt("New name: ");

                    self.contact_book.edit_contact(id, new_name);
                }
                "3" => {
                    let Some(id) = self.prompt_id() else { continue };

                    println!("{}", self.contact_book.view_contact(id));
                }
                "4" => {
                    let Some(id) = self.prompt_id() else { continue };

                    println!("{}", self.contact_book.delete_contact(id));
                }
                "5" => self.contact_book.show_contacts(),
                "0" => {
                    println!("Goodbye!");
                    break;
                }
                _ => println!("Invalid option, try again."),
            }
        }
    }
}
fn main() {
    let mut screen = Screen {
    contact_book: ContactBook {
        contacts: Repository {
            contact_db: HashMap::new(),
            next_id: 1,
        },
    },
};

screen.menu();
}
