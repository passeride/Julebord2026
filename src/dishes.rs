// Coordinates mark a point on land in each country. IDs remain stable in stored RSVPs.
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Serialize)]
pub struct Dish {
    pub id: &'static str,
    pub country: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub lat: f64,
    pub lon: f64,
}

const DISHES: &[Dish] = &[
    Dish { id: "se-julskinka", country: "Sverige", name: "Julskinka", description: "Juleskinke med et gyllent lag sennep og brødsmuler.", lat: 59.3, lon: 15.2 },
    Dish { id: "fi-joulukinkku", country: "Finland", name: "Joulukinkku", description: "Langtidsstekt juleskinke, gjerne servert med sennep.", lat: 61.5, lon: 23.8 },
    Dish { id: "it-panettone", country: "Italia", name: "Panettone", description: "Et høyt, luftig julebrød med rosiner og kandisert sitrusskall.", lat: 45.5, lon: 9.2 },
    Dish { id: "jp-chicken", country: "Japan", name: "Fritert julekylling", description: "Sprøstekt kylling har blitt en egen juletradisjon i Japan.", lat: 36.2, lon: 138.5 },
    Dish { id: "fr-buche", country: "Frankrike", name: "Bûche de Noël", description: "En julekake formet som en vedkubbe, ofte med sjokoladekrem.", lat: 47.0, lon: 2.4 },
    Dish { id: "si-potica", country: "Slovenia", name: "Potica", description: "Søt gjærbakst rullet rundt et fyll, tradisjonelt med valnøtter.", lat: 46.1, lon: 14.5 },
    Dish { id: "dk-flaeskesteg", country: "Danmark", name: "Flæskesteg", description: "Dansk svinestek med sprø svor, gjerne med rødkål til.", lat: 55.5, lon: 9.4 },
    Dish { id: "ph-bibingka", country: "Filippinene", name: "Bibingka", description: "En lun riskake med kokosmelk, tradisjonelt bakt på bananblad.", lat: 15.1, lon: 120.6 },
    Dish { id: "mx-tamales", country: "Mexico", name: "Tamales", description: "Dampede pakker av maisdeig med fyll, pakket i maisblad eller bananblad.", lat: 19.4, lon: -99.1 },
    Dish { id: "ve-hallacas", country: "Venezuela", name: "Hallacas", description: "Maisdeig med krydret kjøttfyll, pakket i bananblad.", lat: 9.9, lon: -67.4 },
    Dish { id: "co-natilla", country: "Colombia", name: "Natilla", description: "En fast julepudding av melk og maisstivelse, gjerne med kanel.", lat: 4.7, lon: -74.1 },
];

pub fn saved(id: Option<&str>) -> Option<&'static Dish> {
    DISHES.iter().find(|dish| Some(dish.id) == id)
}

// The invitation token is random. Revisiting or double-tapping gives the same draw.
pub fn draw(token: &str, previous: Option<&str>) -> &'static Dish {
    saved(previous).unwrap_or_else(|| {
        let digest = Sha256::digest(token.as_bytes());
        let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
        &DISHES[number as usize % DISHES.len()]
    })
}
