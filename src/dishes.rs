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
    Dish {
        category: "small", flag: "🇵🇱", id: "pl-barszcz",
        country: "Polen", name: "Barszcz wigilijny",
        description: "Polsk rødbetsuppe med soppfylte uszka, servert i små skåler på julaften.",
        recipe: "https://polishhousewife.com/polish-christmas-eve-borscht-recipe-barszcz-wigilijny/",
        lat: 52.23, lon: 21.01,
    },
    Dish {
        category: "small", flag: "🇲🇽", id: "mx-nochebuena",
        country: "Mexico", name: "Ensalada de Nochebuena",
        description: "Julaftenssalat med rødbeter, frukt og nøtter. Passer som et friskt innslag på julebordet.",
        recipe: "https://www.gob.mx/agricultura/articulos/ensalada-de-nochebuena",
        lat: 19.4, lon: -99.1,
    },
    Dish {
        category: "small", flag: "🇸🇪", id: "se-jansson",
        country: "Sverige", name: "Janssons frestelse",
        description: "En kremet potetgrateng med løk og svensk ansjos som kan deles i små porsjoner på julbordet.",
        recipe: "https://www.swedishfood.com/mains/janssons",
        lat: 59.3, lon: 15.2,
    },
    Dish {
        category: "small", flag: "🇬🇧", id: "gb-blinis",
        country: "Storbritannia", name: "Blinis med røkt laks",
        description: "Små pannekaker med røkt laks og crème fraîche, en forrett til britisk julefeiring.",
        recipe: "https://www.bbcgoodfood.com/recipes/smoked-salmon-easy-blinis",
        lat: 51.5, lon: -0.12,
    },
    Dish {
        category: "main", flag: "🇳🇴", id: "no-ribbe",
        country: "Norge", name: "Ribbe",
        description: "Svinets ribbeside med sprø svor, gjerne med surkål, poteter og julesaus.",
        recipe: "https://www.matprat.no/oppskrifter/tradisjon/ribbe/",
        lat: 60.8, lon: 11.1,
    },
    Dish {
        category: "main", flag: "🇳🇴", id: "no-pinnekjott",
        country: "Norge", name: "Pinnekjøtt",
        description: "Saltede lammeribber servert med rotmos og poteter, særlig utbredt på Vestlandet.",
        recipe: "https://www.matprat.no/oppskrifter/tradisjon/pinnekjott-med-rotmos/",
        lat: 60.4, lon: 5.32,
    },
    Dish {
        category: "main", flag: "🇵🇹", id: "pt-bacalhau",
        country: "Portugal", name: "Bacalhau com todos",
        description: "Salt torsk med poteter, kål og egg til den portugisiske julaftensmiddagen.",
        recipe: "https://outsider.pt/bacalhau-cozido-com-todos/",
        lat: 39.4, lon: -8.2,
    },
    Dish {
        category: "main", flag: "🇨🇿", id: "cz-carp",
        country: "Tsjekkia", name: "Julekarpe med potetsalat",
        description: "Panert og stekt karpe med potetsalat, en tsjekkisk julaftensklassiker.",
        recipe: "https://www.visitczechia.com/en-us/things-to-do/places/gastronomic-tourism/recipes/g-fried-carp-with-potato-salad",
        lat: 49.98, lon: 15.4,
    },
    Dish {
        category: "dessert", flag: "🇬🇷", id: "gr-melomakarona",
        country: "Hellas", name: "Melomakarona",
        description: "Greske julekaker med appelsin og krydder, dyppet i sirup og toppet med valnøtter.",
        recipe: "https://akispetretzikis.com/en/recipe/no-sugar-greek-christmas-honey-cookies-melomakarona",
        lat: 37.98, lon: 23.73,
    },
    Dish {
        category: "dessert", flag: "🇩🇪", id: "de-stollen",
        country: "Tyskland", name: "Christstollen",
        description: "Tysk julebrød med tørket frukt og et tykt dryss melis.",
        recipe: "https://www.kingarthurbaking.com/recipes/christmas-stollen-recipe",
        lat: 51.05, lon: 13.74,
    },
    Dish {
        category: "dessert", flag: "🇬🇧", id: "gb-mince-pies",
        country: "Storbritannia", name: "Mince pies",
        description: "Små britiske julepaier fylt med krydret tørket frukt.",
        recipe: "https://www.bbcgoodfood.com/recipes/unbelievably-easy-mince-pies",
        lat: 51.5, lon: -0.12,
    },
    Dish {
        category: "dessert", flag: "🇩🇰", id: "dk-risalamande",
        country: "Danmark", name: "Risalamande",
        description: "Dansk juledessert med ris, krem, hakkede mandler og kirsebærsaus.",
        recipe: "https://nordicfoodliving.com/risalamande-Danish-Rice-Dessert/",
        lat: 55.5, lon: 9.4,
    },
];

pub const CATEGORIES: [(&str, &str, &str); 3] = [
    ("small", "Smårett", "🥟"),
    ("main", "Hovedrett", "🍽️"),
    ("dessert", "Dessert", "🍰"),
];

pub fn in_category(category: &str) -> impl Iterator<Item = &'static Dish> + '_ {
    DISHES.iter().filter(move |dish| dish.category == category)
}

pub fn saved(id: Option<&str>) -> Option<&'static Dish> {
    DISHES.iter().find(|dish| Some(dish.id) == id)
}

// The invitation token is random. Revisiting or double-tapping gives the same draw.
pub fn draw(token: &str, category: &str, previous: Option<&str>) -> Option<&'static Dish> {
    if let Some(dish) = saved(previous).filter(|dish| dish.category == category) {
        return Some(dish);
    }
    let pool: Vec<_> = in_category(category).collect();
    if pool.is_empty() { return None; }
    let digest = Sha256::digest(format!("{token}:{category}").as_bytes());
    let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    Some(pool[number as usize % pool.len()])
}
