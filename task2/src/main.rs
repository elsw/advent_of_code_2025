use std::fs;
use std::env;

fn get_num_from_str(s : &str, i: usize, result: &mut u64) -> bool {
    let mut range = s.split('-');
    match range.nth(i) {
        Some(s) => {
            match s.parse::<u64>() {
                Ok(i) => *result = i,
                Err(_e) => return false
            }
        },
        None => return false
    }
    true
}

fn check_valid_index(i: u64) -> bool{
    let i_str = i.to_string();
    let i_len = i_str.len();
    for x in 2..i_len+1 {
        if i_str.len() % x != 0 {
            // X iteration not divisable
            continue;
        }

        // Divide string into x sections
        let mut parts: Vec<String> = Vec::new();
        let divider = i_len / x;
        let mut y = 0;
        while y < i_len {
            parts.push(i_str[y..y + divider].to_string());
            y += divider;
        }

        // Check of they all match
        let mut all_match = true;
        for j in 1..parts.len() {
            if parts[j] != parts[0] {
                all_match = false;
            }
        }
        if all_match  {
            return false
        }
    }

    true
}   

fn main() {
        let args: Vec<String> = env::args().collect();

    let mut filename = "test.txt";
    if let Some(f) = args.get(1) {
        filename = f;
    }

    let contents = fs::read_to_string(filename)
        .expect("Should have been able to read the file");

    let mut count: u64 = 0;
    for l in contents.split(','){
        
        let mut lower = 0;
        let mut higher = 0;

        if get_num_from_str(l,0,&mut lower) == false {
            println!("Expected number but got {l}");
            continue;
        };
        if get_num_from_str(l,1,&mut higher) == false {
            println!("Expected number but got {l}");
            continue;
        };
        
        for i in lower..higher+1 {
            if !check_valid_index(i) { 
                println!("Found invalid ID {i}");
                count+= i; 
            }
        }
    }

    println!("Count of invalids: {count}")
}
