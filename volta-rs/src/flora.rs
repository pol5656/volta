// Which plant stands where. The map knows sixteen groups of trees, and place.js a shape for each; here every group gets its own species, the unknown trees what the city plants in such a street or park, and hedges, shrubs, beds, walls and tree pits their flowers.
// For the 76,000 trees of its parks and green zones the city says the species itself: data/species.bin, written by bake/species.py.
// Where a garden is known for what it grows, data/flora.json says so. Everything follows from the place alone, so that it is the same for everybody.
use crate::world::hash;
use serde_json::Value;
use std::collections::HashMap;

/// A garden, a beach or a hillside with plants of its own. every: metres between what is scattered over its grass, 0 for nothing.
struct Garden { x: f32, z: f32, r: f32, trees: Vec<String>, plants: Vec<String>, scatter: Vec<String>, every: f32 }
#[derive(Default)] pub struct Flora { gardens: Vec<Garden>, /** height and reach of each tree at scale 1 */ size: HashMap<String, [f32; 2]>, /** the models that species.bin names, and which of them stands at each quarter of a metre */ looks: Vec<String>, known: HashMap<(i32, i32), u8> }

/// How often each stands here follows the city's list of its parks: three in four of group 11 are robinias, two in three of group 12 bead trees.
/// Group 11 and 12 of the map stood as pagoda trees, 15 as a nettle tree, and 10, small trees, all as orange trees.
const PINNATE: [&str; 4] = ["robinia/0", "honey_locust/0", "robinia/0", "robinia/0"]; const DARK: [&str; 3] = ["melia/0", "koelreuteria/0", "melia/0"];
/// What the city plants where there is room for a crown, and where there is not.
const WIDE: [&str; 20] = ["privet_tree/0", "bottle_tree/0", "mulberry/0", "grevillea/0", "ash/0", "bottle_tree/0", "maple/0", "horse_chestnut/0", "ginkgo/0", "privet_tree/0", "magnolia/0", "silk_floss/0", "sweetgum/0", "bottle_tree/0", "box_elder/0", "catalpa/0", "albizia/0", "ash/0", "lagunaria/0", "mulberry/0"];
const NARROW: [&str; 10] = ["judas_tree/0", "privet_tree/0", "bottle_tree/0", "crape_myrtle/0", "judas_tree/0", "privet_tree/0", "lagunaria/0", "laurel/0", "bottle_tree/0", "pomegranate/0"];
const SMALL_STREET: [&str; 8] = ["orange_tree/0", "cherry_plum/0", "orange_tree/0", "pear_tree/0", "orange_tree/0", "cherry_plum/0", "orange_tree/0", "olive_tree/0"]; const SMALL_PARK: [&str; 8] = ["olive_tree/0", "olive_tree/0", "almond/0", "olive_tree/0", "cherry_plum/0", "orange_tree/0", "olive_tree/0", "loquat/0"];
/// The groves of a park.
const PARK: [&str; 20] = ["privet_tree/0", "judas_tree/0", "casuarina/0", "laurel/0", "pepper_tree/0", "mulberry/0", "carob/0", "magnolia/0", "ombu/0", "bottle_tree/0", "grevillea/0", "ash/0", "maple/0", "ginkgo/0", "eucalyptus/0", "albizia/0", "silk_floss/0", "mimosa/0", "rubber_tree/0", "horse_chestnut/0"];
/// Behind houses, where nobody has counted.
const YARD: [&str; 20] = ["orange_tree/0", "magnolia/0", "olive_tree/0", "nettle_tree/0", "cypress/0", "judas_tree/0", "stone_pine/0", "mimosa/0", "almond/0", "holm_oak/0", "loquat/0", "fig_tree/0", "cherry_plum/0", "pomegranate/0", "canary_palm/0", "crape_myrtle/0", "orange_tree/0", "tipuana/0", "privet_tree/0", "albizia/0"];
const LOW: [&str; 10] = ["photinia/0", "rosemary/0", "lavender/0", "lantana/0", "lantana/1", "cistus/0", "agapanthus/0", "grasses/0", "rosemary/0", "plumbago/0"];
const HIGH: [&str; 20] = ["hibiscus/0", "rose_bush/0", "plumbago/0", "small_palm/0", "strelitzia/0", "hibiscus/1", "rose_bush/1", "small_palm/1", "photinia/0", "grasses/1", "cistus/1", "hibiscus/2", "rose_bush/3", "small_palm/2", "broom/0", "lantana/0", "rosemary/0", "rose_bush/2", "cistus/0", "agapanthus/0"];
const CLIMB: [&str; 9] = ["bougainvillea/0", "bougainvillea/3", "bougainvillea/0", "bougainvillea/2", "bougainvillea/1", "bougainvillea/4", "bougainvillea/3", "bougainvillea/0", "bougainvillea/2"];
const PIT: [&str; 8] = ["wildflowers/0", "wildflowers/1", "wildflowers/4", "wildflowers/0", "wildflowers/3", "wildflowers/1", "wildflowers/2", "wildflowers/0"];

fn of<'a, S: AsRef<str>>(l: &'a [S], h: f32) -> &'a str { l[((h * l.len() as f32) as usize).min(l.len() - 1)].as_ref() }
fn block(x: f32, z: f32, s: f32, k: i32) -> f32 { hash((x / s).floor() as i32 * 31 + k * 977, (z / s).floor() as i32 * 17 + k) }
impl Flora {
    pub fn load(root: &str, size: &Value) -> Flora {
        let v: Value = std::fs::read(format!("{root}/data/flora.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null); let f = |q: &Value, k: &str| q[k].as_f64().unwrap_or(0.0); let names = |q: &Value| -> Vec<String> { q.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect() };
        let b = std::fs::read(format!("{root}/data/species.bin")).unwrap_or_default(); let cut = b.iter().position(|c| *c == b'\n').map_or(0, |i| i + 1); let looks = String::from_utf8_lossy(&b[..cut]).split_whitespace().map(String::from).collect();
        let known = b[cut..].chunks_exact(5).map(|q| ((i16::from_le_bytes([q[0], q[1]]) as i32, i16::from_le_bytes([q[2], q[3]]) as i32), q[4])).collect();
        Flora { looks, known, gardens: v["gardens"].as_array().into_iter().flatten().map(|q| Garden { x: ((f(q, "lon") - 2.17) * 83641.0) as f32, z: ((41.387 - f(q, "lat")) * 111061.0) as f32, r: f(q, "r") as f32, trees: names(&q["trees"]), plants: names(&q["plants"]), scatter: names(&q["scatter"]), every: f(q, "every") as f32 }).collect(),
            size: size.as_object().into_iter().flatten().map(|(k, s)| (k.clone(), [0, 1].map(|i| s[i].as_f64().unwrap_or(6.0) as f32))).collect() }
    }
    /// What the city's own list says stands here; the map's trees stand where the list has them, but for the last decimal.
    fn listed(&self, x: f32, z: f32) -> Option<&str> { let (i, j) = ((x * 4.0).round() as i32, (z * 4.0).round() as i32); [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].iter().find_map(|o| self.known.get(&(i + o.0, j + o.1))).and_then(|k| self.looks.get(*k as usize)).map(|s| s.as_str()) }
    fn garden(&self, x: f32, z: f32) -> Option<&Garden> { self.gardens.iter().filter(|g| (g.x - x).hypot(g.z - z) < g.r).min_by(|a, b| a.r.total_cmp(&b.r)) }
    /// The species of a tree of the map, and its size. v: group * 10 + size; was: the shape place.js gave it; street: a number for the street it stands in, if it does.
    pub fn tree<'a>(&'a self, v: f32, was: &'a str, s: [f32; 2], x: f32, z: f32, street: Option<i32>) -> (&'a str, [f32; 2]) {
        let g = (v / 10.0) as i32; let h = |k: i32| hash((x * 7.0) as i32 + k * 31, (z * 7.0) as i32); let old = self.size.get(was).copied().unwrap_or([8.0, 3.0]); let (tall, reach) = (old[0] * s[1], old[1] * s[0]);
        let lane = |l: &'static [&'static str]| match street { Some(n) => of(l, if h(3) < 0.1 { h(4) } else { hash(n, 53) }), None => of(l, (block(x, z, 46.0, 3) * 0.999 + (h(3) - 0.5) * 0.14).clamp(0.0, 0.999)) }; let own = self.garden(x, z).filter(|q| !q.trees.is_empty() && street.is_none());
        let listed = self.listed(x, z); let same = |a: &str| a.split('/').next() == was.split('/').next(); // one of the other shapes of the same tree is as true
        let new = match g {
            _ if listed.is_some() => listed.filter(|n| !same(n) || n.starts_with("palm")).unwrap_or(was),
            0 if own.is_some() => of(&own.unwrap().trees, (block(x, z, 30.0, 5) * 0.8 + h(5) * 0.2).min(0.999)),
            0 => match street { Some(_) if reach < 2.3 || tall < 5.2 => lane(&NARROW), Some(_) => lane(&WIDE), None if h(6) < 0.25 => was, None => lane(&PARK) },
            6 if was == "palm/0" && street.is_none() && block(x, z, 60.0, 7) < 0.55 => "canary_palm/0", 7 if street.is_none() && block(x, z, 70.0, 8) * 0.8 + h(8) * 0.2 < 0.55 => "aleppo_pine/0",
            10 if own.is_some_and(|_| h(9) < 0.5) => of(&own.unwrap().trees, h(5)), 10 => if street.is_some() { lane(&SMALL_STREET) } else { lane(&SMALL_PARK) }, 11 => lane(&PINNATE), 12 => lane(&DARK), 15 => "elm/0", _ => was };
        if new == was { return (was, s); } let Some(q) = self.size.get(new) else { return (was, s) }; let sy = (tall / q[0]).clamp(if new.starts_with("canary") { 0.7 } else { 0.6 }, 1.35); (new, [sy.powf(0.8).min((reach * 1.12 / q[1]).max(sy * 0.6)), sy]) // crowns stay off the walls
    }
    pub fn yard(&self, h: f32) -> &'static str { of(&YARD, h) }
    /// What flowers round the foot of a street tree, where the city has stopped weeding: one street in three.
    pub fn pit(&self, x: f32, z: f32, street: i32) -> Option<&'static str> { (hash(street, 61) < 0.36 && hash((x * 3.0) as i32, (z * 3.0) as i32) < 0.8).then(|| of(&PIT, block(x, z, 25.0, 9))) }
    pub fn climber(&self, x: f32, z: f32) -> &'static str { of(&CLIMB, block(x, z, 30.0, 11)) }
    /// What stands in the place of a plant of place.js: name, how far along its length, and size.
    pub fn plant<'a>(&'a self, was: &'a str, s: f32, x: f32, z: f32) -> Vec<(&'a str, f32, f32)> {
        let h = |k: i32| hash((x * 9.0) as i32 + k * 31, (z * 9.0) as i32); let b = block(x, z, 16.0, 1); let own = self.garden(x, z).filter(|g| !g.plants.is_empty()); let size = s.max(0.7) * (0.85 + 0.3 * h(1));
        if let Some(k) = was.strip_prefix("flower_bed/") { let k = k.parse::<i32>().unwrap_or(0) + (b * 2.0) as i32; return vec![(was, 0.0, s), (["bedding/0", "bedding/1"][k as usize % 2], 0.0, s), (["bedding/2", "bedding/3"][k as usize / 2 % 2], 0.0, s)]; } // one after the other: see year.rs
        if was.starts_with("ivy_wall") { return if b < 0.3 { vec![(was, 0.0, s)] } else { vec![(self.climber(x, z), 0.0, s)] }; }
        let keep = match was { "pittosporum/0" => 0.56, "shrub/3" => 0.3, _ => 0.34 }; if b < if own.is_some() { 0.15 } else { keep } { return vec![(was, 0.0, s)]; }
        let t = block(x, z, 16.0, 2); let new = match own { Some(g) => of(&g.plants, (t * 0.7 + h(2) * 0.3).min(0.999)), None if was == "pittosporum/0" || was == "shrub/3" => of(&LOW, t), None => of(&HIGH, (t * 0.85 + h(2) * 0.15).min(0.999)) };
        if was == "pittosporum/0" { vec![(new, -0.5, size), (new, 0.5, size * (0.9 + 0.2 * h(3)))] } else { vec![(new, 0.0, size)] }
    }
    /// What a garden has all over its grass, in one cell from a to b.
    pub fn scattered(&self, a: [f32; 2], b: [f32; 2], mut f: impl FnMut(&str, f32, f32, f32)) {
        for g in self.gardens.iter().filter(|g| g.every > 0.0 && !g.scatter.is_empty() && g.x + g.r > a[0] && g.x - g.r < b[0] && g.z + g.r > a[1] && g.z - g.r < b[1]) { let n = (g.r / g.every) as i32;
            for i in -n..=n { for j in -n..=n { let h = |k: i32| hash((g.x as i32 + i) * 131 + k, (g.z as i32 + j) * 7 + k * 53); let (x, z) = (g.x + (i as f32 + (h(1) - 0.5) * 0.9) * g.every, g.z + (j as f32 + (h(2) - 0.5) * 0.9) * g.every); if x < a[0] || x >= b[0] || z < a[1] || z >= b[1] || (x - g.x).hypot(z - g.z) > g.r { continue; } f(of(&g.scatter, (block(x, z, 9.0, 13) * 0.7 + h(3) * 0.3).min(0.999)), x, z, h(4)); } } }
    }
}

#[cfg(test)] mod tests {
    /// A wrong name would leave a hole in the city without a word.
    #[test] fn every_plant_has_a_model_and_a_wind() {
        let root = env!("CARGO_MANIFEST_DIR"); let v: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{root}/data/flora.json")).unwrap()).unwrap(); let mut all: Vec<String> = [&super::PINNATE[..], &super::DARK, &super::WIDE, &super::NARROW, &super::SMALL_STREET, &super::SMALL_PARK, &super::PARK, &super::YARD, &super::LOW, &super::HIGH, &super::CLIMB, &super::PIT].concat().iter().map(|s| s.to_string()).collect();
        for g in v["gardens"].as_array().unwrap() { for k in ["trees", "plants", "scatter"] { all.extend(g[k].as_array().into_iter().flatten().map(|s| s.as_str().unwrap().to_string())); } } assert!(all.len() > 100);
        for n in super::Flora::load(root, &serde_json::Value::Null).looks { all.push(n); } for n in all { let id = n.split('/').next().unwrap(); assert!(std::path::Path::new(&format!("{root}/../src/models/{id}.js")).exists(), "{n}"); assert!(crate::year::kind(&n) > 0 || matches!(id, "agave" | "prickly_pear" | "cactus"), "{n} has no season"); }
    }
}
