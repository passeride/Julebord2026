// Coordinates mark a point on land in each country. IDs remain stable in stored RSVPs.
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
pub struct Dish {
    pub category: &'static str,
    pub flag: &'static str,
    pub recipe: &'static str,
    pub id: &'static str,
    pub country: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub lat: f64,
    pub lon: f64,
}

const DISHES: &[Dish] = &[
    Dish { category: "main", flag: "🇸🇪", recipe: "https://www.matguiden.no/en/recipes/sweden-julskinka", id: "se-julskinka", country: "Sverige", name: "Julskinka", description: "Juleskinke med et gyllent lag sennep og brødsmuler.", lat: 59.3, lon: 15.2 },
    Dish { category: "main", flag: "🇫🇮", recipe: "https://laplandchristmas.com/recipes/joulukinkku/", id: "fi-joulukinkku", country: "Finland", name: "Joulukinkku", description: "Langtidsstekt juleskinke, gjerne servert med sennep.", lat: 61.5, lon: 23.8 },
    Dish { category: "dessert", flag: "🇮🇹", recipe: "https://www.bbcgoodfood.com/recipes/panettone-2", id: "it-panettone", country: "Italia", name: "Panettone", description: "Et høyt, luftig julebrød med rosiner og kandisert sitrusskall.", lat: 45.5, lon: 9.2 },
    Dish { category: "main", flag: "🇯🇵", recipe: "https://www.justonecookbook.com/karaage/", id: "jp-chicken", country: "Japan", name: "Fritert julekylling", description: "Sprøstekt kylling har blitt en egen juletradisjon i Japan.", lat: 36.2, lon: 138.5 },
    Dish { category: "dessert", flag: "🇫🇷", recipe: "https://www.bbcgoodfood.com/recipes/yule-chocolate-log", id: "fr-buche", country: "Frankrike", name: "Bûche de Noël", description: "En julekake formet som en vedkubbe, ofte med sjokoladekrem.", lat: 47.0, lon: 2.4 },
    Dish { category: "dessert", flag: "🇸🇮", recipe: "https://www.slovenia.info/en/press-centre/news-of-the-tourism-press-agency/6435-potica-a-truly-sweet-ambassador-of-slovenia", id: "si-potica", country: "Slovenia", name: "Potica", description: "Søt gjærbakst rullet rundt et fyll, tradisjonelt med valnøtter.", lat: 46.1, lon: 14.5 },
    Dish { category: "main", flag: "🇩🇰", recipe: "https://nordicfoodliving.com/danish-roast-pork-with-crackling-flaeskesteg/", id: "dk-flaeskesteg", country: "Danmark", name: "Flæskesteg", description: "Dansk svinestek med sprø svor, gjerne med rødkål til.", lat: 55.5, lon: 9.4 },
    Dish { category: "dessert", flag: "🇵🇭", recipe: "https://www.kawalingpinoy.com/bibingka/", id: "ph-bibingka", country: "Filippinene", name: "Bibingka", description: "En lun riskake med kokosmelk, tradisjonelt bakt på bananblad.", lat: 15.1, lon: 120.6 },
    Dish { category: "small", flag: "🇲🇽", recipe: "https://recetasmexas.com/en-us/recipe/red-pork-tamales", id: "mx-tamales", country: "Mexico", name: "Tamales", description: "Dampede pakker av maisdeig med fyll, pakket i maisblad eller bananblad.", lat: 19.4, lon: -99.1 },
    Dish { category: "small", flag: "🇻🇪", recipe: "https://www.bonappetit.com/recipe/hallacas", id: "ve-hallacas", country: "Venezuela", name: "Hallacas", description: "Maisdeig med krydret kjøttfyll, pakket i bananblad.", lat: 9.9, lon: -67.4 },
    Dish { category: "dessert", flag: "🇨🇴", recipe: "https://www.mycolombianrecipes.com/natilla-tradicional-colombiana-colombian-christmas-sweet-custard/", id: "co-natilla", country: "Colombia", name: "Natilla", description: "En fast julepudding av melk og maisstivelse, gjerne med kanel.", lat: 4.7, lon: -74.1 },
    Dish { category: "small", flag: "🇸🇪", recipe: "https://www.swedishfood.com/starters/herring-pickled-various", id: "se-sill", country: "Sverige", name: "Inlagd sill", description: "Svensk julesild med løk og krydder i en syrlig lake.", lat: 59.3, lon: 15.2 },
];

pub const CATEGORIES: [(&str, &str, &str); 3] = [
    ("small", "Smårett", "🥟"),
    ("main", "Hovedrett", "🍽️"),
    ("dessert", "Dessert", "🍰"),
];

pub fn saved(id: Option<&str>) -> Option<&'static Dish> {
    DISHES.iter().find(|dish| Some(dish.id) == id)
}

// The invitation token is random. Revisiting or double-tapping gives the same draw.
pub fn draw(token: &str, category: &str, previous: Option<&str>) -> Option<&'static Dish> {
    if let Some(dish) = saved(previous).filter(|dish| dish.category == category) {
        return Some(dish);
    }
    let pool: Vec<_> = DISHES.iter().filter(|dish| dish.category == category).collect();
    if pool.is_empty() { return None; }
    let digest = Sha256::digest(format!("{token}:{category}").as_bytes());
    let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    Some(pool[number as usize % pool.len()])
}
