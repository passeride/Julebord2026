use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, io, path::Path};

#[derive(Deserialize, Serialize)]
pub struct Dish {
    pub category: String,
    pub flag: String,
    pub recipe: String,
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
    pub fn load(path: &Path) -> io::Result<Self> {
        let bytes = fs::read(path).map_err(|err| {
            io::Error::new(err.kind(), format!("{}: {err}", path.display()))
        })?;
        let invalid = |message: &str| {
            io::Error::new(io::ErrorKind::InvalidData, format!("{}: {message}", path.display()))
        };
        let dishes: Vec<Dish> = serde_json::from_slice(&bytes)
            .map_err(|err| invalid(&err.to_string()))?;

        let mut ids = HashSet::new();
        for dish in &dishes {
            if dish.id.trim().is_empty() || !ids.insert(&dish.id) {
                return Err(invalid(&format!("Tom eller duplisert rett-ID: {:?}", dish.id)));
            }
            if !CATEGORIES.iter().any(|(id, _, _)| *id == dish.category.as_str()) {
                return Err(invalid(&format!("Ukjent kategori for {}", dish.id)));
            }
            if !(-90.0..=90.0).contains(&dish.lat) || !(-180.0..=180.0).contains(&dish.lon) {
                return Err(invalid(&format!("Ugyldig posisjon for {}", dish.id)));
            }
        }
        let catalogue = Self(dishes);
        for (category, _, _) in CATEGORIES {
            if catalogue.in_category(category).next().is_none() {
                return Err(invalid(&format!("Ingen retter i kategorien {category}")));
            }
        }
        Ok(catalogue)
    }

    pub fn in_category<'a, 'b>(&'a self, category: &'b str) -> impl Iterator<Item = &'a Dish> + use<'a, 'b> {
        self.0.iter().filter(move |dish| dish.category == category)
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
