use rand::Rng;
use rand::seq::SliceRandom;
use std::fs;
use std::io;

const PREFABS: [char; 6] = ['0', 'n', 'p', 'J', 's', 'H'];
const MAP_SIZE: u32 = 16;

fn main() -> std::io::Result<()> {
    let mut inputs: Vec<String> = vec![String::new(), String::new(), String::new()];

    println!("Input the lowest height to generate: ");
    io::stdin().read_line(&mut inputs[0])?;
    let lowest: i32 = inputs[0].trim().parse().expect("bro that isnt a number or you spammed too much and went past the 32 bit integer limit you absolute doofus");

    println!("Input the highest height to generate: ");
    io::stdin().read_line(&mut inputs[1])?;
    let highest: i32 = inputs[1].trim().parse().expect("bro that isnt a number or you spammed too much and went past the 32 bit integer limit you absolute doofus");

    println!(
        "---SELECT YOUR PREFABS---
0 is nothing
n is melee enemy
p is projectile enemy
J (uppercase) is jump pad
s is stairs
H (uppercase) is hideous mass
---IMPORTANT: ALL PREFABS ARE CASE-SENSITIVE!---
Enter your prefabs (no spaces to seperate them):"
    );

    io::stdin().read_line(&mut inputs[2])?;
    inputs[2] = inputs[2].trim().to_string();

    let mut selected_prefabs = vec![];

    for c in inputs[2].chars() {
        if PREFABS.contains(&c) {
            selected_prefabs.push(c);
        } else {
            println!(
                "Character {c} is not a valid prefab. Please refer to the table above and check if you have correct capitalisation."
            );
            return Ok(());
        }
    }

    let mut map_data: String = String::new();
    for _i in 0..MAP_SIZE {
        for _j in 0..MAP_SIZE {
            let r: i32 = rand::thread_rng().gen_range(lowest..=highest);
            if (0..10).contains(&r) {
                map_data.push_str(&r.to_string());
            } else {
                map_data.push_str(&format!("({})", r));
            }
        }
        map_data.push('\n');
    }

    map_data.push('\n');

    let mut rng = rand::thread_rng();

    for _i in 0..MAP_SIZE {
        for _j in 0..MAP_SIZE {
            let r = selected_prefabs.choose(&mut rng).copied().unwrap();
            map_data.push_str(&format!("{r}"));
        }
        map_data.push('\n');
    }

    fs::write("rng.cgp", map_data.trim())?;

    Ok(())
}
