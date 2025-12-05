use std::env;
use std::fs;
use std::fs::{File};
use std::io::LineWriter;
use std::io::Write;


/// Count the number of occurrences of the 0 index after running through the additions
fn zeros(adds: &Vec<i32>,start: i32,max: i32,count_passes: bool) -> i32{
    let mut count = start;
    let mut zeros = 0;

    let file = File::create("output_new.txt").expect("Could not creare debug file");
    let mut file = LineWriter::new(file);

    for add in adds {
        count += add; 
        let after_add = count;

        let div: i32 = count / max;
        let rem = count % max;

        if count >= max{
            if count_passes {
                zeros += div;
            }
            if rem == 0 {
                zeros -= 1;
            }
            count -= div * max;
        } 
        else if count < 0 {
            let mut div_plus = 1;
            if rem == 0 {
                div_plus = 0;
            }
            if count_passes {
                zeros += (-div) + 1;
                //If you start on zero then into minus, does not count as passing 0
                if *add == count {
                    zeros -= 1;
                }
            }
            count += max * ((-div) + div_plus);
        }

        if count == 0 {
            zeros+=1;
        }
        
        let mut direction = "L";
        if *add > 0 {
            direction = "R";
        }

        file.write_all(format!("{}{:<5} After add: {:<5} Zeros {} final: {} \n",direction,add,after_add,zeros,count).as_bytes()).expect("could not write to debug file");

    }

    file.flush().expect("could not close debug");
    return zeros;
}

/// Count the number of occurrences of the 0 index after running through the additions
fn count_zeros(adds: &Vec<i32>,start: i32,max: i32) -> u32{
    let mut count = start;
    let mut zeros = 0;

    let file = File::create("output_old.txt").expect("Could not creare debug file");
    let mut file = LineWriter::new(file);

    for add in adds{
        count += add;   
        if count % max == 0{
            zeros+=1;
        }

        if *add > 0 {
            file.write_all(format!("R{:<5} Count: {:<5} Zeros {} \n",add,count,zeros).as_bytes()).expect("could not write to debug file");
        }
        else {
            file.write_all(format!("L{:<5} Count: {:<5} Zeros {} \n",-add,count,zeros).as_bytes()).expect("could not write to debug file");
        }
    }
    file.flush().expect("could not close debug");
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

    let zeros1 = count_zeros(&adds,50,100);
    println!("Zeros: {zeros1}");

    let zeros2 = zeros(&adds,50,100,false);
    println!("Zeros: {zeros2}");

    let zero_passes = zeros(&adds,50,100,true);
    println!("Zero Passes: {zero_passes}");
}
