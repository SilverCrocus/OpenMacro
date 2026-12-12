//! A picture for each food in a list, worked out from its name.
//!
//! The foods have no categories, so a short table of words picks a picture:
//! the first entry with a word the name has wins, so phrases and dishes come
//! before what they're made of ("peanut butter" before "butter", "chicken
//! salad" is a salad). A word matches the start of a word in the name, so
//! "egg" finds "eggs" but not "veggie", and "chicken" doesn't find
//! "chickpeas". A trailing space makes it a whole word: "tea " isn't
//! "teaspoon".
//!
//! Foods with matching Glaze illustrations use the bundled artwork. Other
//! categories keep a platform emoji compatible with Android 8.

use Picture::{Art, Emoji};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Picture {
    /// A bundled filename chosen by the table, never text from the user.
    Art(&'static str),
    Emoji(&'static str),
}

pub const FALLBACK: Picture = Art("plate");

const TABLE: &[(&[&str], Picture)] = &[
    // Phrases that would otherwise match a word inside them.
    (&["peanut butter", "almond butter"], Art("peanut")),
    (
        &[
            "chocolate milk",
            "almond milk",
            "soy milk",
            "oat milk",
            "rice milk",
        ],
        Art("milk"),
    ),
    (&["ice cream", "gelato", "frozen yog"], Emoji("🍨")),
    (&["rice cake", "rice cracker"], Emoji("🍘")),
    (&["sweet potato", "kumara"], Emoji("🍠")),
    (&["butter chicken", "tikka masala"], Emoji("🍛")),
    (&["hot dog"], Emoji("🌭")),
    (&["egg noodle"], Emoji("🍜")),
    (&["eggplant", "aubergine"], Emoji("🍆")),
    // A few menu items have no category in the name once logged.
    (
        &[
            "protein pro ",
            "double burger",
            "double cheeseburger",
            "cheeseburger double",
            "double big mac",
            "double quarter pounder",
        ],
        Art("double-burger"),
    ),
    (
        &[
            "big mac",
            "whopper",
            "cheeseburger",
            "hamburger",
            "quarter pounder",
            "big arch",
            "filet o fish",
            "barbeque powerhouse",
            "simply grill d",
            "betty s classic",
        ],
        Art("burger"),
    ),
    (
        &["fries", "hot chips", "potato chips", "crisps", "wedges"],
        Emoji("🍟"),
    ),
    // Drinks.
    (
        &[
            "coffee",
            "latte",
            "cappuccino",
            "espresso",
            "flat white",
            "mocha",
            "americano",
        ],
        Art("coffee"),
    ),
    (&["tea ", "teas ", "matcha", "chai"], Emoji("🍵")),
    (
        &[
            "smoothie",
            "shake",
            "juice",
            "cola",
            "soft drink",
            "soda",
            "lemonade",
            "energy drink",
            "sports drink",
        ],
        Emoji("🥤"),
    ),
    (&["beer", "lager", "cider"], Emoji("🍺")),
    (&["wine", "champagne", "prosecco"], Emoji("🍷")),
    // Dishes, before what's in them.
    (&["salad", "coleslaw"], Art("salad")),
    (
        &["sandwich", "wrap", "sub ", "panini", "toastie"],
        Art("sandwich"),
    ),
    (&["protein pickle", "pickle burger"], Art("pickle-burger")),
    (
        &[
            "hotbird",
            "chicken burger",
            "mcchicken",
            "zinger burger",
            "zen hen",
            "chicken blt burger",
        ],
        Art("chicken-burger"),
    ),
    (&["burger"], Art("burger")),
    (&["pizza"], Art("pizza")),
    (&["sushi", "sashimi", "nigiri", "poke"], Emoji("🍣")),
    (&["burrito", "quesadilla", "enchilada"], Emoji("🌯")),
    (&["taco", "nachos"], Emoji("🌮")),
    (
        &["kebab", "gyro", "souvlaki", "falafel", "shawarma"],
        Emoji("🥙"),
    ),
    (
        &["dumpling", "gyoza", "dim sim", "dim sum", "bao "],
        Emoji("🥟"),
    ),
    (&["curry", "dal ", "dhal"], Emoji("🍛")),
    (
        &["soup", "stew", "broth", "chowder", "casserole"],
        Emoji("🍲"),
    ),
    (
        &[
            "noodle",
            "ramen",
            "pho ",
            "udon",
            "laksa",
            "pad thai",
            "chow mein",
        ],
        Emoji("🍜"),
    ),
    (
        &[
            "pasta",
            "spaghetti",
            "macaroni",
            "penne",
            "lasagn",
            "fettuccin",
            "linguin",
            "gnocchi",
            "ravioli",
            "tortellini",
        ],
        Art("pasta"),
    ),
    (
        &["fried rice", "risotto", "paella", "sushi rice"],
        Art("white-rice"),
    ),
    (
        &[
            "oat",
            "porridge",
            "muesli",
            "granola",
            "cereal",
            "cornflakes",
            "weet bix",
            "weetbix",
            "bran ",
        ],
        Art("oats"),
    ),
    (&["pancake", "crepe", "waffle", "pikelet"], Emoji("🥞")),
    (&["omelet", "frittata", "scrambled"], Emoji("🍳")),
    // Bakery and sweets.
    (&["croissant"], Emoji("🥐")),
    (&["pie ", "pies ", "tart ", "quiche"], Emoji("🥧")),
    (&["cookie", "biscuit", "cracker"], Emoji("🍪")),
    (
        &["cake", "brownie", "muffin", "cupcake", "slice "],
        Emoji("🍰"),
    ),
    (&["donut", "doughnut"], Emoji("🍩")),
    (
        &[
            "bread",
            "toast",
            "roll ",
            "rolls ",
            "bun ",
            "buns ",
            "baguette",
            "sourdough",
            "pita",
            "tortilla",
            "bagel",
            "crumpet",
            "naan",
            "focaccia",
        ],
        Art("whole-wheat-bread"),
    ),
    (&["pretzel"], Emoji("🥨")),
    (&["chocolate", "cocoa", "nutella"], Emoji("🍫")),
    (
        &[
            "candy",
            "lolly",
            "lollies",
            "gummy",
            "jelly bean",
            "marshmallow",
        ],
        Emoji("🍬"),
    ),
    (&["popcorn"], Emoji("🍿")),
    (&["honey", "maple syrup", "jam "], Emoji("🍯")),
    // Dairy and eggs.
    (&["protein powder", "whey"], Art("whey-protein-powder")),
    (&["butter "], Art("salted-butter")),
    (&["yogurt", "yoghurt", "skyr"], Art("yogurt")),
    (
        &[
            "cheese",
            "cheddar",
            "mozzarella",
            "parmesan",
            "feta",
            "ricotta",
            "brie",
            "halloumi",
            "cottage",
        ],
        Art("cheddar-cheese"),
    ),
    (&["milk", "cream ", "kefir"], Art("milk")),
    (&["egg"], Art("whole-eggs")),
    // Meat and seafood.
    (
        &["peri peri chicken", "periperi chicken"],
        Art("peri-chicken"),
    ),
    (
        &["half chicken", "whole chicken", "roast chicken"],
        Art("roast-chicken"),
    ),
    (&["chicken breast", "chicken fillet"], Art("chicken")),
    (
        &["ground beef", "minced beef", "beef mince", "beef ground"],
        Art("ground-beef"),
    ),
    (&["salmon"], Art("atlantic-salmon")),
    (
        &[
            "chicken",
            "turkey",
            "drumstick",
            "wing",
            "nugget",
            "zinger",
            "schnitzel",
        ],
        Emoji("🍗"),
    ),
    (
        &["bacon", "ham ", "prosciutto", "salami", "pepperoni"],
        Emoji("🥓"),
    ),
    (&["sausage", "frankfurt", "chorizo", "kransky"], Emoji("🌭")),
    (
        &[
            "beef", "steak", "lamb", "pork", "veal", "mince", "meat", "venison", "kangaroo",
            "brisket", "ribs",
        ],
        Emoji("🥩"),
    ),
    (&["prawn", "shrimp"], Emoji("🍤")),
    (&["crab", "lobster", "crayfish"], Emoji("🦀")),
    (&["squid", "calamari", "octopus"], Emoji("🦑")),
    (
        &[
            "tuna",
            "fish",
            "cod ",
            "barramundi",
            "snapper",
            "trout",
            "sardine",
            "mackerel",
            "anchov",
            "basa",
            "hoki",
        ],
        Emoji("🐟"),
    ),
    // Fruit.
    (&["coconut"], Emoji("🥥")),
    (&["pineapple"], Emoji("🍍")),
    (&["watermelon"], Emoji("🍉")),
    (
        &["melon", "rockmelon", "cantaloupe", "honeydew"],
        Emoji("🍈"),
    ),
    (
        &[
            "strawberr",
            "raspberr",
            "blueberr",
            "blackberr",
            "berries",
            "cranberr",
        ],
        Emoji("🍓"),
    ),
    (&["cherr"], Emoji("🍒")),
    (&["grape", "raisin", "sultana"], Emoji("🍇")),
    (&["banana"], Art("banana")),
    (&["apple"], Art("apple")),
    (&["pear"], Emoji("🍐")),
    (
        &["peach", "nectarine", "apricot", "plum", "mango"],
        Emoji("🍑"),
    ),
    (
        &[
            "orange",
            "mandarin",
            "clementine",
            "tangerine",
            "grapefruit",
        ],
        Emoji("🍊"),
    ),
    (&["lemon", "lime"], Emoji("🍋")),
    (&["kiwi"], Emoji("🥝")),
    (&["avocado", "guacamole"], Art("avocado")),
    // Vegetables.
    (&["tomato", "passata"], Emoji("🍅")),
    (&["potato", "mash", "hash brown"], Art("potato")),
    (&["carrot"], Emoji("🥕")),
    (&["broccoli", "broccolini"], Art("broccoli")),
    (&["cauliflower"], Emoji("🥦")),
    (
        &["cucumber", "zucchini", "courgette", "pickle", "gherkin"],
        Emoji("🥒"),
    ),
    (&["corn"], Emoji("🌽")),
    (&["mushroom"], Emoji("🍄")),
    (&["chilli", "chili", "jalapeno"], Emoji("🌶")),
    (
        &[
            "lettuce",
            "spinach",
            "kale",
            "rocket",
            "cabbage",
            "bok choy",
            "silverbeet",
            "greens",
        ],
        Art("salad"),
    ),
    // Grains, nuts and the rest.
    (&["rice"], Art("white-rice")),
    (&["almond"], Art("almonds")),
    (&["black bean"], Art("black-beans")),
    (
        &[
            "cashew",
            "walnut",
            "peanut",
            "pistachio",
            "macadamia",
            "pecan",
            "hazelnut",
            "nut ",
            "nuts ",
        ],
        Emoji("🥜"),
    ),
    (
        &[
            "bean",
            "lentil",
            "chickpea",
            "hummus",
            "edamame",
            "baked beans",
        ],
        Emoji("🥫"),
    ),
    (&["olive oil"], Art("olive-oil")),
    (&["water"], Emoji("💧")),
];

/// The picture for a food called `name`, or [`FALLBACK`].
pub fn food_icon(name: &str) -> Picture {
    // Lower case, punctuation as spaces, with a space at each end so every
    // word starts after one and a trailing space marks a word's end.
    let mut words = String::with_capacity(name.len() + 2);
    words.push(' ');
    let mut space = true;
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            words.push(c);
            space = false;
        } else if !space {
            words.push(' ');
            space = true;
        }
    }
    if !space {
        words.push(' ');
    }
    TABLE
        .iter()
        .find(|(keys, _)| {
            keys.iter().any(|key| {
                let mut needle = String::with_capacity(key.len() + 1);
                needle.push(' ');
                needle.push_str(key);
                words.contains(&needle)
            })
        })
        .map_or(FALLBACK, |(_, icon)| *icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foods_from_the_database_get_their_picture() {
        assert_eq!(food_icon("Egg, whole, cooked"), Art("whole-eggs"));
        assert_eq!(food_icon("Oats, rolled, dry"), Art("oats"));
        assert_eq!(food_icon("Greek yogurt, plain, nonfat"), Art("yogurt"));
        assert_eq!(food_icon("Peanut butter, smooth"), Art("peanut"));
        assert_eq!(
            food_icon("Chicken breast, roasted, skinless"),
            Art("chicken")
        );
        assert_eq!(food_icon("Salmon, raw"), Art("atlantic-salmon"));
        assert_eq!(food_icon("Whole wheat bread"), Art("whole-wheat-bread"));
        assert_eq!(food_icon("Avocado, raw"), Art("avocado"));
        assert_eq!(food_icon("Potato, baked, with skin"), Art("potato"));
        assert_eq!(food_icon("Water"), Emoji("💧"));
        assert_eq!(food_icon("Olive oil"), Art("olive-oil"));
    }

    #[test]
    fn a_word_matches_only_at_the_start_of_a_word() {
        // Not chicken, tea, apple, egg or milk.
        assert_eq!(food_icon("Chickpeas, canned"), Emoji("🥫"));
        assert_eq!(food_icon("Beef steak, grilled"), Emoji("🥩"));
        assert_eq!(food_icon("Pineapple, fresh"), Emoji("🍍"));
        assert_eq!(food_icon("Eggplant, raw"), Emoji("🍆"));
        assert_eq!(food_icon("Veggie burger"), Art("burger"));
        assert_eq!(food_icon("Sugar, 1 teaspoon"), FALLBACK);
    }

    #[test]
    fn dishes_come_before_what_is_in_them() {
        assert_eq!(food_icon("Caesar salad with chicken"), Art("salad"));
        assert_eq!(food_icon("Chicken soup"), Emoji("🍲"));
        assert_eq!(food_icon("Ham and cheese sandwich"), Art("sandwich"));
        assert_eq!(food_icon("Cheese pizza"), Art("pizza"));
        assert_eq!(food_icon("Coffee with milk"), Art("coffee"));
        assert_eq!(food_icon("Carrot cake"), Emoji("🍰"));
        assert_eq!(food_icon("Oat milk"), Art("milk"));
    }

    #[test]
    fn meals_and_similar_ingredients_stay_distinct() {
        assert_eq!(food_icon("Tuna in spring water"), Emoji("🐟"));
        assert_eq!(food_icon("Ground beef, 90% lean"), Art("ground-beef"));
        assert_eq!(food_icon("Roast beef"), Emoji("🥩"));
        assert_eq!(food_icon("Black beans"), Art("black-beans"));
        assert_eq!(food_icon("Salted butter"), Art("salted-butter"));
        assert_eq!(food_icon("Butter chicken"), Emoji("🍛"));
        assert_eq!(food_icon("Chicken burger"), Art("chicken-burger"));
        assert_eq!(food_icon("Half Chicken"), Art("roast-chicken"));
        assert_eq!(food_icon("Half PERi-PERi Chicken"), Art("peri-chicken"));

        assert_eq!(food_icon("Whey protein powder"), Art("whey-protein-powder"));
        assert_eq!(food_icon("Protein shake"), Emoji("🥤"));
    }

    #[test]
    fn restaurant_burgers_keep_their_picture_when_customised() {
        assert_eq!(food_icon("Barbeque Powerhouse"), Art("burger"));
        assert_eq!(
            food_icon("Protein Pro, no crispy bacon"),
            Art("double-burger")
        );
        assert_eq!(food_icon("HotBird, no mayo"), Art("chicken-burger"));
        assert_eq!(food_icon("Protein Pickle"), Art("pickle-burger"));
        assert_eq!(food_icon("Double Quarter Pounder"), Art("double-burger"));
    }

    #[test]
    fn illustrations_exist() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons/foods");
        let drawings: std::collections::BTreeSet<_> = directory
            .read_dir()
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|file| file.extension().is_some_and(|ext| ext == "svg"))
            .collect();
        let referenced = TABLE
            .iter()
            .map(|(_, picture)| *picture)
            .chain(std::iter::once(FALLBACK))
            .filter_map(|picture| match picture {
                Art(file) => Some(directory.join(format!("{file}.svg"))),
                Emoji(_) => None,
            })
            .collect();
        assert_eq!(drawings, referenced);
    }

    #[test]
    fn unknown_foods_get_the_plate() {
        assert_eq!(food_icon("Quinoa, cooked"), Art("plate"));
        assert_eq!(food_icon(""), FALLBACK);
    }
}
