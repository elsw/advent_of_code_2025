use std::env;
use std::fs;

/// Count the number of occurrences of the 0 index after running through the additions
fn count_zero_passes(adds: Vec<i32>,start: i32,max: i32) -> i32{
    let mut count = start;
    let mut zeros = 0;
    for add in adds {
        count += add;   
        if count >= max{
            let div: i32 = count / max;
            zeros += div;
            count -= div * max;
        } 
        else if count < 0{
            let div: i32 = -(count / max);
            zeros += div + 1;
            //If you start on zero then into minus, does not count as passing 0
            if add == count {
                zeros -= 1;
            }
            count += max * (div + 1);
        }
        else if count == 0 {
            zeros+=1;
        }
    }
    return zeros;
}

/// Count the number of occurrences of the 0 index after running through the additions
fn count_zeros(adds: Vec<i32>,start: i32,max: i32) -> u32{
    let mut count = start;
    let mut zeros = 0;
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
        if &l[0..1] == "L"{
            dir = -1;
        }
        match &l[1..].parse() {
            Ok(num) => adds.push(num*dir),
            Err(_e) => println!("Invalid Line {l}")
        }
    }

    let zeros = count_zero_passes(adds,50,100);
    println!("Zero Passes: {zeros}");
}
