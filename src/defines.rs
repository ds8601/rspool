pub struct VidFile {
    pub filename: String,
    pub vids: Vec<i64>,
    pub aids: Vec<i64>, //fucking great.
}

impl VidFile{
    pub fn create() -> Self{
        VidFile {
            filename: String::new(),
            vids: Vec::new(),
            aids: Vec::new()
        }
    }

    pub fn fix_path(&mut self) -> bool{
        self.filename = self.filename.trim().to_string();
        if self.filename.chars().nth(0) == Some('\''){
            println!("test");
            self.filename.pop();
            self.filename.remove(0);
            self.filename = self.filename.trim().to_string();
        }
        false
    }
}

pub enum EncoderSetting { //enum lifted directly from "The Rust Programming Language", just renamed, will do for now
    Int(i32),
    Float(f64),
    Text(String),
}

pub use std::collections::HashMap;
use std::path::Path;
pub struct Encode {
    pub file: VidFile,
    pub vid: i64,
    pub vencoder: String,
    pub vencset: HashMap<String, EncoderSetting>,
    //pub aid: u32,
    pub tempdir: Path,
}
//somehting must return Encode with VidFile as one of the inputs and vid selected as video selected.