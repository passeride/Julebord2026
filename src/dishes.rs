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
    Dish {
        category: "small", flag: "🇫🇮", id: "fi-rosolli",
        country: "Finland", name: "Rosolli",
        description: "Finsk julesalat med rødbeter, poteter og gulrøtter, gjerne med en rosa kremdressing.",
        recipe: "https://finland.fi/christmas/christmas-cookbook/",
        lat: 60.17, lon: 24.94,
    },
    Dish {
        category: "small", flag: "🇱🇹", id: "lt-silke",
        country: "Litauen", name: "Silkė su grybais",
        description: "Sild med stekt løk og sopp, servert kald som del av det litauiske julaftensmåltidet Kūčios.",
        recipe: "https://pantryhand.com/recipes/lithuanian-herring-mushrooms/",
        lat: 54.69, lon: 25.28,
    },
    Dish {
        category: "small", flag: "🇧🇷", id: "br-farofa",
        country: "Brasil", name: "Farofa de Natal",
        description: "Ristet maniokmel med julefyll. Server som tilbehør eller i små skåler på buffeten.",
        recipe: "https://receitas.globo.com/datas-comemorativas/natal/farofa-de-natal-558f0fb04d388512e8000046.ghtml",
        lat: -15.8, lon: -47.9,
    },
    Dish {
        category: "small", flag: "🇻🇪", id: "ve-pan-de-jamon",
        country: "Venezuela", name: "Pan de jamón",
        description: "Venezuelansk julebrød rullet med skinke, oliven og rosiner. Skjær i skiver til julebordet.",
        recipe: "https://www.turecetatradicional.com/recetas/pan-de-jamon/",
        lat: 10.48, lon: -66.9,
    },
    Dish {
        category: "small", flag: "🇦🇷", id: "ar-vitel-tone",
        country: "Argentina", name: "Vitel toné",
        description: "Kaldt, tynt skåret kalvekjøtt med tunfisksaus og kapers, servert ved argentinske julebord.",
        recipe: "https://www.turecetatradicional.com/recetas/vitel-tone/",
        lat: -34.6, lon: -58.38,
    },
    Dish {
        category: "small", flag: "🇯🇲", id: "jm-gungo-rice",
        country: "Jamaica", name: "Gungo rice and peas",
        description: "Jamaicansk juletilbehør med ris, dueerter og kokosmelk. Passer i små porsjoner på buffet.",
        recipe: "https://www.jamaicaexperiences.com/blogs/details/article/flavors-of-the-season-recipe-for-jamaican-christmas-gungo-rice-and-peas",
        lat: 18.02, lon: -76.79,
    },
    Dish {
        category: "small", flag: "🇺🇸", id: "us-oyster-stew",
        country: "USA", name: "Christmas oyster stew",
        description: "En mild østerssuppe med melk og smør, en julaftenstradisjon i deler av USA.",
        recipe: "https://blindpigandtheacorn.com/making-oyster-stew-for-christmas/",
        lat: 36.16, lon: -86.78,
    },
    Dish {
        category: "small", flag: "🇬🇹", id: "gt-tamal-negro",
        country: "Guatemala", name: "Tamal negro",
        description: "Guatemalansk juletamal med en mørk saus, pakket i blad. Server én liten pakke per person.",
        recipe: "https://culturaguate.gob.gt/2023/06/15/tamal-negro/",
        lat: 14.61, lon: -90.52,
    },
    Dish {
        category: "main", flag: "🇨🇦", id: "ca-tourtiere",
        country: "Canada", name: "Tourtière",
        description: "Franskkanadisk kjøttpai med krydder, tradisjonelt servert rundt jul i Québec.",
        recipe: "https://frenchcanadians.kcc.edu/resources/recipes/quebectoutieremeatpie.html",
        lat: 46.81, lon: -71.21,
    },
    Dish {
        category: "main", flag: "🇵🇪", id: "pe-pavo-navideno",
        country: "Peru", name: "Pavo navideño",
        description: "Peruansk julekalkun marinert med blant annet hvitløk, krydder og chilipasta.",
        recipe: "https://buenazo.pe/recetas/platos-de-fondo/pavo-navideno-peruano-receta-207",
        lat: -12.05, lon: -77.04,
    },
    Dish {
        category: "main", flag: "🇮🇸", id: "is-hangikjot",
        country: "Island", name: "Hangikjöt",
        description: "Islandsk røkt lam til jul, gjerne med poteter, erter og hvit saus.",
        recipe: "https://icelandmat.no/post/hangikjot-uppstuf",
        lat: 64.13, lon: -21.88,
    },
    Dish {
        category: "main", flag: "🇷🇴", id: "ro-sarmale",
        country: "Romania", name: "Sarmale",
        description: "Rumenske kålruller med ris og krydret kjøttfyll, et vanlig innslag til jul.",
        recipe: "https://www.turismorumania.com/en/food-in-romania/sarmale",
        lat: 44.43, lon: 26.1,
    },
    Dish {
        category: "main", flag: "🇭🇺", id: "hu-halaszle",
        country: "Ungarn", name: "Halászlé",
        description: "Ungarsk fiskesuppe med paprika, ofte servert til julaften med elvefisk.",
        recipe: "https://bakukitchen.com/fisherman-s-soup/",
        lat: 46.25, lon: 20.15,
    },
    Dish {
        category: "main", flag: "🇵🇷", id: "pr-pernil",
        country: "Puerto Rico", name: "Pernil",
        description: "Langtidsstekt svineskulder med hvitløk og krydder til puertorikansk julefeiring.",
        recipe: "https://folklife.si.edu/magazine/foodways-holidays-puerto-rican-christmas",
        lat: 18.22, lon: -66.45,
    },
    Dish {
        category: "main", flag: "🇬🇧", id: "gb-turkey",
        country: "Storbritannia", name: "Roast turkey",
        description: "Helstekt kalkun med urter, en klassiker til britisk julemiddag.",
        recipe: "https://www.bbcgoodfood.com/recipes/classic-roast-turkey",
        lat: 52.48, lon: -1.89,
    },
    Dish {
        category: "dessert", flag: "🇱🇹", id: "lt-kuciukai",
        country: "Litauen", name: "Kūčiukai",
        description: "Små valmuefrøbrød til litauisk julaften, gjerne servert med valmuefrømelk.",
        recipe: "https://www.lrt.lt/en/news-in-english/19/1570916/how-to-make-lithuania-s-christmas-eve-specialty-kuciukai",
        lat: 54.69, lon: 25.28,
    },
    Dish {
        category: "dessert", flag: "🇵🇹", id: "pt-rabanadas",
        country: "Portugal", name: "Rabanadas",
        description: "Portugisiske arme riddere til jul, vendt i sukker og kanel.",
        recipe: "https://www.portugal.com/recipes/portuguese-french-toast-easy-christmas-rabanadas-recipe/",
        lat: 38.72, lon: -9.14,
    },
    Dish {
        category: "dessert", flag: "🇪🇸", id: "es-turron",
        country: "Spania", name: "Turrón de Jijona",
        description: "Myk mandelkonfekt med honning fra Alicante, en klassiker på spanske julebord.",
        recipe: "https://www.comunitatvalenciana.com/es/mediterraneo-en-accion/turron-de-jijona",
        lat: 38.54, lon: -0.5,
    },
    Dish {
        category: "dessert", flag: "🇨🇿", id: "cz-vanocka",
        country: "Tsjekkia", name: "Vánočka",
        description: "Flettet, søtt tsjekkisk julebrød med rosiner og mandler.",
        recipe: "https://www.cooklikeczechs.com/vanocka-recipe/",
        lat: 50.08, lon: 14.43,
    },
    Dish {
        category: "dessert", flag: "🇵🇱", id: "pl-makowiec",
        country: "Polen", name: "Makowiec",
        description: "Polsk julerull av gjærdeig med valmuefrøfyll.",
        recipe: "https://polishhousewife.com/makowiec-polish-poppy-seed-roll/",
        lat: 52.23, lon: 21.01,
    },
    Dish {
        category: "dessert", flag: "🇳🇱", id: "nl-kerststol",
        country: "Nederland", name: "Kerststol",
        description: "Nederlandsk julebrød med tørket frukt og en kjerne av mandelmasse.",
        recipe: "https://inlovewithnetherlands.com/5604/kerststol-recipe-the-dutch-christmas-bread/",
        lat: 52.09, lon: 5.12,
    },
    Dish {
        category: "dessert", flag: "🇳🇿", id: "nz-pavlova",
        country: "New Zealand", name: "Julepavlova",
        description: "Marengskake med krem og frukt, populær til jul midt på den newzealandske sommeren.",
        recipe: "https://www.dolenz.co.nz/recipes/christmas-pavlova",
        lat: -41.29, lon: 174.78,
    },
    Dish {
        category: "dessert", flag: "🇺🇦", id: "ua-kutia",
        country: "Ukraina", name: "Kutia",
        description: "Søt, seremoniell julaftensrett med hvetekorn, valmuefrø og honning.",
        recipe: "https://diasporiana.org.ua/wp-content/uploads/books/28424/file.pdf#page=17",
        lat: 50.45, lon: 30.52,
    },
    Dish {
        category: "dessert", flag: "🇫🇮", id: "fi-joulutorttu",
        country: "Finland", name: "Joulutorttu",
        description: "Stjerneformet finsk julebakst av butterdeig med sviskefyll.",
        recipe: "https://www.valio.fi/ruokasesongit/joulu/joulutortut/",
        lat: 61.5, lon: 23.8,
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
