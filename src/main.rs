/* Rspool: main.rs
(c) 2026, Skye Wierzchowska (ds8601)
Complete rewrite of previous project.
*/

use std::fs;
use std::io::{self, Write};

fn main() {
    {
        let vstring= "Rspool Version 0.0.1-devel \'It wouldn\'t be the most decent thing to do.\'\n(c) Skye Wierzchowska (ds8601/xpeq7) AND (still potential) contributors \nBuild date: (to be implemented for M2)\n";
        println!("{}", vstring);
        //todo: log
        println!("WARN: Log functionality is missing. To be implemented for M1.");
    }
    println!("Enter input filename:");
    let _ = io::stdout().flush();
    let mut ifn = String::new();
    io::stdin()
        .read_line(&mut ifn)
        .expect("Read only terminal?");
    //handle all sorts of drag-and-drop fuckery here
    println!("DEBUG: ifn: {ifn}");
    match fs::exists(&ifn) {
        Ok(true) => println!("Path exists, continuing"),
        Ok(false) => println!("doesn't exist, place goto here"),
        Err(_) => println!("Pointed at raw device?"),
    };
}
