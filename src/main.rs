/* Rspool: main.rs
(c) 2026, Skye Wierzchowska (ds8601)
Complete rewrite of previous project.
*/

use std::fs;
use std::io::{self, Write};

mod mi;
mod defines;
use crate::defines::VidFile;
use crate::mi::{parse_input_mi, show_video_mi};

fn main() {
    {
        let vstring= "Rspool Version 0.0.1-devel \'It wouldn\'t be the most decent thing to do.\'\n(c) Skye Wierzchowska (ds8601/xpeq7) AND (still potential) contributors \nBuild date: (to be implemented for M2)\n";
        println!("{}", vstring);
        //todo: log
        println!("WARN: Log functionality is missing. To be implemented for M1.");
    }
    let mut input = VidFile::create();
    println!("Enter input filename:");
    let _ = io::stdout().flush();
    io::stdin()
        .read_line(&mut input.filename)
        .expect("Read only terminal?");
    let _ = input.fix_path();
    println!("DEBUG: ifn: {}", input.filename);
    match fs::exists(&input.filename) {
        Ok(true) => println!("Path exists, continuing"),
        Ok(false) => println!("doesn't exist, place goto here"),
        Err(_) => println!("Pointed at raw device?"),
    };
    parse_input_mi(&mut input);
    if input.vids.len() == 1 { //this is temporarliy checking for == instead of !=
        println!("\nSelect your input video track");
        show_video_mi(input);
    } 
   
}
