use rand::distr::Distribution;

const PREFABS: [char; 6] = ['0', 'n', 'p', 'J', 's', 'H'];
const MAP_SIZE: u32 = 16;

pub fn generate(
    weights: [u32; 6],
    min: i32,
    max: i32,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut map_data: String = String::new();
    for _i in 0..MAP_SIZE {
        for _j in 0..MAP_SIZE {
            let r: i32 = rand::random_range(min..=max);
            if (0..10).contains(&r) {
                map_data.push_str(&r.to_string());
            } else {
                map_data.push_str(&format!("({})", r));
            }
        }
        map_data.push('\n');
    }

    let mut rng = rand::rng();
    let distribution = rand::distr::weighted::WeightedIndex::new(weights)?;

    map_data.push('\n');

    for _i in 0..MAP_SIZE {
        for _j in 0..MAP_SIZE {
            let choice = PREFABS[distribution.sample(&mut rng)];
            map_data.push(choice);
        }
        map_data.push('\n');
    }

    Ok(map_data)
}
