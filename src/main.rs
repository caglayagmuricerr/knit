mod core;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "cast-on" {
        if let Err(e) = core::cast_on::cast_on_repo(".knit") {
            eprintln!("Cast On ERR: {}", e);
        }
        return;
    }
	// b"..." didnt support unicode but might go back idk
    let data = "She can't hold a candle to the beauty of your smile.".as_bytes();
    let obj_type = "skein";
    match core::hash::hash_object(data, obj_type) {
        Ok(hash) => println!("skein hash: {}", hash),
        Err(e) => eprintln!("ERR: {}", e),
    }
}
