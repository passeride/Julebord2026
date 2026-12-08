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

    pub fn draw(&self, token: &str, category: &str, previous: Option<&str>) -> Option<&Dish> {
        if let Some(dish) = self.saved(previous).filter(|dish| dish.category == category) {
            return Some(dish);
        }
        let pool: Vec<_> = self.in_category(category).collect();
        if pool.is_empty() {
            return None;
        }
        let digest = Sha256::digest(format!("{token}:{category}").as_bytes());
        let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
        Some(pool[number as usize % pool.len()])
    }
}
