use std::{
    env,
    fs::{self},
    io::ErrorKind,
};
mod storage;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_name = match args.get(1) {
        Some(p) => p,
        None => {
            eprintln!("Pas d'argument");
            std::process::exit(1)
        }
    };

    match fs::metadata(file_name) {
        Ok(meta) => {
            println!(
                "Nom du fichier : {}, Taille du fichier: {}",
                file_name,
                meta.len()
            );
            // reconstitué : l'appel
            match storage::copy_to_temporary_folder(file_name, "recus") {
                Ok(octets) => println!("{} octets copiés", octets),
                Err(e) => eprintln!("Erreur de copie : {}", e),
            }
        }
        Err(e) => match e.kind() {
            ErrorKind::NotFound => eprintln!("Fichier introuvable !"),
            ErrorKind::PermissionDenied => eprintln!("Accès refusé !"),
            _ => eprintln!("Erreur non gérée : {}", e),
        },
    }
}
