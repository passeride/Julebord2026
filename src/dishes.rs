use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, io, path::Path};

#[derive(Deserialize, Serialize)]
pub struct Dish {
    pub category: String,
    pub flag: String,
    pub recipe: String,
    pub mealie_url: Option<String>,
    expires_at: Option<i64>,
    #[serde(default)]
    pub country_code: String,
    #[serde(default)]
    active: bool,
    pub id: String,
    pub country: String,
    pub name: String,
    pub description: String,
    pub lat: f64,
    pub lon: f64,
}

pub fn name_key(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

pub const CATEGORIES: [(&str, &str, &str); 3] = [
    ("small", "Smårett", "🥟"),
    ("main", "Hovedrett", "🍽️"),
    ("dessert", "Dessert", "🍰"),
];

pub struct Catalogue(Vec<Dish>);

impl Catalogue {
    pub fn read() -> io::Result<Self> {
        let mut recipes = Self::load(Path::new("data/mealie-catalogue.json"))?;
        let legacy = Self::load(Path::new("data/mealie-legacy.json"))?;
        let existing: HashSet<_> = recipes.0.iter().map(|dish| dish.id.clone()).collect();
        recipes.0.extend(legacy.0.into_iter().filter(|dish| !existing.contains(&dish.id)).map(|mut dish| {
            dish.active = false;
            dish
        }));
        Ok(recipes)
    }

    fn load(path: &Path) -> io::Result<Self> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self(Vec::new())),
            Err(error) => return Err(error),
        };
        let mut dishes: Vec<Dish> = serde_json::from_slice(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let mut ids = HashSet::new();
        let now = chrono::Utc::now().timestamp();
        for dish in &mut dishes {
            if dish.id.trim().is_empty() || !ids.insert(dish.id.clone())
                || !CATEGORIES.iter().any(|(id, _, _)| *id == dish.category.as_str())
                || !(-90.0..=90.0).contains(&dish.lat) || !(-180.0..=180.0).contains(&dish.lon)
            {
                return Err(io::Error::new(io::ErrorKind::InvalidData, format!("Ugyldig rett i {}: {}", path.display(), dish.id)));
            }
            dish.mealie_url = dish.mealie_url.take().filter(|url| {
                url.starts_with("https://oppskrifter.xn--langy-yua.com/") &&
                    dish.expires_at.is_some_and(|expiry| expiry > now)
            });
        }
        Ok(Self(dishes))
    }

    pub fn countries(&self) -> std::collections::BTreeMap<&str, &str> {
        self.0.iter().filter(|dish| dish.active)
            .map(|dish| (dish.country_code.as_str(), dish.country.as_str())).collect()
    }

    pub fn in_category<'a, 'b>(&'a self, category: &'b str) -> impl Iterator<Item = &'a Dish> + use<'a, 'b> {
        self.0.iter().filter(move |dish| dish.active && dish.category == category)
    }

    pub fn saved(&self, id: Option<&str>) -> Option<&Dish> {
        self.0.iter().find(|dish| Some(dish.id.as_str()) == id)
    }

    pub fn draw_options(&self, token: &str, category: &str, previous: Option<&str>) -> Vec<&Dish> {
        let saved = self.saved(previous).filter(|dish| dish.category == category);
        let mut pool: Vec<_> = self.in_category(category)
            .filter(|dish| Some(dish.id.as_str()) != saved.map(|dish| dish.id.as_str()))
            .collect();
        if !pool.is_empty() {
            let digest = Sha256::digest(format!("{token}:{category}").as_bytes());
            let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
            let first = number as usize % pool.len();
            pool.rotate_left(first);
        }
        if let Some(dish) = saved {
            pool.insert(0, dish);
        }
        pool
    }

    // An archived dish can share its original recipe with a current Mealie dish.
    pub fn claim_key<'a>(&'a self, id: &'a str) -> &'a str {
        self.saved(Some(id)).map(|dish| dish.recipe.trim_end_matches('/'))
            .filter(|source| !source.is_empty()).unwrap_or(id)
    }

    pub fn equivalent_ids<'a>(&'a self, id: &'a str) -> Vec<&'a str> {
        let key = self.claim_key(id);
        let mut ids = vec![id];
        ids.extend(self.0.iter().map(|dish| dish.id.as_str())
            .filter(|other| *other != id && self.claim_key(other) == key));
        ids
    }

    pub fn ids_named(&self, key: &str) -> Vec<&str> {
        self.0.iter().filter(|dish| name_key(&dish.name) == key)
            .flat_map(|dish| self.equivalent_ids(&dish.id)).collect()
    }

    pub fn chosen(&self, category: &str, previous: Option<&str>, id: &str) -> Option<&Dish> {
        self.saved(Some(id)).filter(|dish| dish.category == category && (dish.active || Some(id) == previous))
    }
}
