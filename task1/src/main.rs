use std::env;
use std::fs;

/// Count the number of occurrences of the 0 index after running through the additions
fn count_zeros(adds: Vec<i32>,max: i32) -> u32{
    let mut count = 0;
    let mut zeros: = 0;
    for add in adds{
        count += add;   
        if count % max == 0{
            zeros+=1;
        }
    }
    return zeros;
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut filename = "test.txt";
    if let Some(f) = args.get(1) {
        filename = f;
    }

    let contents = fs::read_to_string(filename)
        .expect("Should have been able to read the file");

    let mut adds: Vec<i32> = Vec::new();
    for l in contents.lines(){
        let mut dir = 1;
        if &l.[0..1] == "L"{
            dir = -1;
        }
        match &l[1..].parse() {
            Ok(num) => adds.append(num*dir),
        }
    }

    let zeros = count_zeros(adds,99);
}
