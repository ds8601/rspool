use crate::VidFile;
use rsmediainfo::{self, MediaInfo};

pub fn parse_input_mi(input: &mut VidFile){
    let handle = MediaInfo::parse_media_info(&input.filename).unwrap();
    {
        let (version_str, _version) = MediaInfo::library_version(None).unwrap();
        println!("MediaInfo library version: {}", version_str);
    }
    {
    let a = handle.video_tracks();
    for i in &a {
        input.vids.push(i.track_id_int().unwrap());
    }
    }
    {
        let a = handle.audio_tracks();
        for i in &a{
            input.aids.push(i.track_id_int().unwrap());
        }
    }  
}

pub fn show_video_mi(input: VidFile){ //FIXME: This should return a string "1: 3840x2160@25 HEVC Progressive Constant bt.709 Full 10-bit" with test file from camera
    let handle = MediaInfo::parse_media_info(&input.filename).unwrap();
    let han = handle.video_tracks();
    for i in &han{
        let a = i.get_string("Format");
        match a{
            Some(vid) => println!("{vid}"),
            None => println!("What?"),
        }
    }
}