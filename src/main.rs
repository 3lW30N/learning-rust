fn main() {
    let mut contacts:Vec<Contact> = Vec::new();
    contacts.push(
         Contact {
            nom: String::from("Noémie"),
            email: String::from("noemie@email.com"),
            age: 21
        }
    );
    contacts.push(
        Contact {
            nom: String::from("Émilie"),
            email: String::from("emilie@email.com"),
            age: 23
        }
    );
    contacts.push(
        Contact {
            nom: String::from("Sophie"),
            email: String::from("sophie@email.com"),
            age: 17
        }
    );
    
    println!("Tous les contacts :");
    afficher_tous(&contacts);
    println!();
    println!("Recherche d'un contact inexistant :");
    afficher_option(rechercher(&contacts, "Arthur"));
    println!();
    println!("Recherche d'un contact existant :");
    afficher_option(rechercher(&contacts, "Sophie"));
}

struct Contact {
    nom: String,
    email: String,
    age: u8
}

impl Contact {
    fn afficher (&self) {
        println!("Nom: {}", self.nom);
        println!("Email: {}", self.email);
        println!("Age: {}", self.age);
    }
}

fn afficher_tous (contacts:&[Contact]) {
    for contact in contacts {
        println!();
        contact.afficher()
    }
}

fn afficher_option (contact:Option<&Contact>) {
    match contact {
        Some(contact) => contact.afficher(),
        None => println!("Ce contact n'existe pas")
    }
}

fn rechercher<'a>(contacts: &'a [Contact], nom: &str) -> Option<&'a Contact> {
    for contact in contacts {
        if contact.nom.contains(nom) {
            return Some(contact)
        }
    }
    None
}