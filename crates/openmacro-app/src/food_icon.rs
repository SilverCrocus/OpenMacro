//! A picture for each food in a list, worked out from its name.
//!
//! The foods have no categories, so a short table of words picks an emoji:
//! the first entry with a word the name has wins, so phrases and dishes come
//! before what they're made of ("peanut butter" before "butter", "chicken
//! salad" is a salad). A word matches the start of a word in the name, so
//! "egg" finds "eggs" but not "veggie", and "chicken" doesn't find
//! "chickpeas". A trailing space makes it a whole word: "tea " isn't
//! "teaspoon".
//!
//! Emoji are the phone's own, so they cost nothing to ship. The app runs on
//! Android 8, whose emoji end at Unicode 10, so none here are newer (no
//! butter, beans or bagel); foods that only those would fit get the plate.

/// What a food with no better match shows: a plate with a knife and fork.
pub const FALLBACK: &str = "🍽";

/// Words, and the emoji for names that have one. Order matters: see the
/// module's notes.
const TABLE: &[(&[&str], &str)] = &[
    // Phrases that would otherwise match a word inside them.
    (&["peanut butter", "almond butter"], "🥜"),
    (
        &[
            "chocolate milk",
            "almond milk",
            "soy milk",
            "oat milk",
            "rice milk",
        ],
        "🥛",
    ),
    (&["ice cream", "gelato", "frozen yog"], "🍨"),
    (&["rice cake", "rice cracker"], "🍘"),
    (&["sweet potato", "kumara"], "🍠"),
    (&["butter chicken", "tikka masala"], "🍛"),
    (&["hot dog"], "🌭"),
    (&["egg noodle"], "🍜"),
    (&["eggplant", "aubergine"], "🍆"),
    (
        &[
            "big mac",
            "whopper",
            "mcchicken",
            "cheeseburger",
            "hamburger",
        ],
        "🍔",
    ),
    (
        &["fries", "hot chips", "potato chips", "crisps", "wedges"],
        "🍟",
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
        "☕",
    ),
    (&["tea ", "teas ", "matcha", "chai"], "🍵"),
    (
        &[
            "smoothie",
            "shake",
            "protein powder",
            "whey",
            "juice",
            "cola",
            "soft drink",
            "soda",
            "lemonade",
            "energy drink",
            "sports drink",
        ],
        "🥤",
    ),
    (&["beer", "lager", "cider"], "🍺"),
    (&["wine", "champagne", "prosecco"], "🍷"),
    // Dishes, before what's in them.
    (&["salad", "coleslaw"], "🥗"),
    (&["sandwich", "wrap", "sub ", "panini", "toastie"], "🥪"),
    (&["burger"], "🍔"),
    (&["pizza"], "🍕"),
    (&["sushi", "sashimi", "nigiri", "poke"], "🍣"),
    (&["burrito", "quesadilla", "enchilada"], "🌯"),
    (&["taco", "nachos"], "🌮"),
    (&["kebab", "gyro", "souvlaki", "falafel", "shawarma"], "🥙"),
    (&["dumpling", "gyoza", "dim sim", "dim sum", "bao "], "🥟"),
    (&["curry", "dal ", "dhal"], "🍛"),
    (&["soup", "stew", "broth", "chowder", "casserole"], "🍲"),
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
        "🍜",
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
        "🍝",
    ),
    (&["fried rice", "risotto", "paella", "sushi rice"], "🍚"),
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
        "🥣",
    ),
    (&["pancake", "crepe", "waffle", "pikelet"], "🥞"),
    (&["omelet", "frittata", "scrambled"], "🍳"),
    // Bakery and sweets.
    (&["croissant"], "🥐"),
    (&["pie ", "pies ", "tart ", "quiche"], "🥧"),
    (&["cookie", "biscuit", "cracker"], "🍪"),
    (&["cake", "brownie", "muffin", "cupcake", "slice "], "🍰"),
    (&["donut", "doughnut"], "🍩"),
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
        "🍞",
    ),
    (&["pretzel"], "🥨"),
    (&["chocolate", "cocoa", "nutella"], "🍫"),
    (
        &[
            "candy",
            "lolly",
            "lollies",
            "gummy",
            "jelly bean",
            "marshmallow",
        ],
        "🍬",
    ),
    (&["popcorn"], "🍿"),
    (&["honey", "maple syrup", "jam "], "🍯"),
    // Dairy and eggs.
    (&["yogurt", "yoghurt", "skyr"], "🥣"),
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
        "🧀",
    ),
    (&["milk", "cream ", "kefir"], "🥛"),
    (&["egg"], "🥚"),
    // Meat and seafood.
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
        "🍗",
    ),
    (
        &["bacon", "ham ", "prosciutto", "salami", "pepperoni"],
        "🥓",
    ),
    (&["sausage", "frankfurt", "chorizo", "kransky"], "🌭"),
    (
        &[
            "beef", "steak", "lamb", "pork", "veal", "mince", "meat", "venison", "kangaroo",
            "brisket", "ribs",
        ],
        "🥩",
    ),
    (&["prawn", "shrimp"], "🍤"),
    (&["crab", "lobster", "crayfish"], "🦀"),
    (&["squid", "calamari", "octopus"], "🦑"),
    (
        &[
            "salmon",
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
        "🐟",
    ),
    // Fruit.
    (&["coconut"], "🥥"),
    (&["pineapple"], "🍍"),
    (&["watermelon"], "🍉"),
    (&["melon", "rockmelon", "cantaloupe", "honeydew"], "🍈"),
    (
        &[
            "strawberr",
            "raspberr",
            "blueberr",
            "blackberr",
            "berries",
            "cranberr",
        ],
        "🍓",
    ),
    (&["cherr"], "🍒"),
    (&["grape", "raisin", "sultana"], "🍇"),
    (&["banana"], "🍌"),
    (&["apple"], "🍎"),
    (&["pear"], "🍐"),
    (&["peach", "nectarine", "apricot", "plum", "mango"], "🍑"),
    (
        &[
            "orange",
            "mandarin",
            "clementine",
            "tangerine",
            "grapefruit",
        ],
        "🍊",
    ),
    (&["lemon", "lime"], "🍋"),
    (&["kiwi"], "🥝"),
    (&["avocado", "guacamole"], "🥑"),
    // Vegetables.
    (&["tomato", "passata"], "🍅"),
    (&["potato", "mash", "hash brown"], "🥔"),
    (&["carrot"], "🥕"),
    (&["broccoli", "broccolini", "cauliflower"], "🥦"),
    (
        &["cucumber", "zucchini", "courgette", "pickle", "gherkin"],
        "🥒",
    ),
    (&["corn"], "🌽"),
    (&["mushroom"], "🍄"),
    (&["chilli", "chili", "jalapeno"], "🌶"),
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
        "🥗",
    ),
    // Grains, nuts and the rest.
    (&["rice"], "🍚"),
    (
        &[
            "almond",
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
        "🥜",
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
        "🥫",
    ),
    (&["water"], "💧"),
];

/// The emoji for a food called `name`, or [`FALLBACK`].
pub fn food_icon(name: &str) -> &'static str {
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
        .map_or(FALLBACK, |(_, icon)| icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foods_from_the_database_get_their_picture() {
        assert_eq!(food_icon("Egg, whole, cooked"), "🥚");
        assert_eq!(food_icon("Oats, rolled, dry"), "🥣");
        assert_eq!(food_icon("Greek yogurt, plain, nonfat"), "🥣");
        assert_eq!(food_icon("Peanut butter, smooth"), "🥜");
        assert_eq!(food_icon("Chicken breast, roasted, skinless"), "🍗");
        assert_eq!(food_icon("Salmon, raw"), "🐟");
        assert_eq!(food_icon("Whole wheat bread"), "🍞");
        assert_eq!(food_icon("Avocado, raw"), "🥑");
        assert_eq!(food_icon("Potato, baked, with skin"), "🥔");
        assert_eq!(food_icon("Water"), "💧");
    }

    #[test]
    fn a_word_matches_only_at_the_start_of_a_word() {
        // Not chicken, tea, apple, egg or milk.
        assert_eq!(food_icon("Chickpeas, canned"), "🥫");
        assert_eq!(food_icon("Beef steak, grilled"), "🥩");
        assert_eq!(food_icon("Pineapple, fresh"), "🍍");
        assert_eq!(food_icon("Eggplant, raw"), "🍆");
        assert_eq!(food_icon("Veggie burger"), "🍔");
        assert_eq!(food_icon("Sugar, 1 teaspoon"), FALLBACK);
    }

    #[test]
    fn dishes_come_before_what_is_in_them() {
        assert_eq!(food_icon("Caesar salad with chicken"), "🥗");
        assert_eq!(food_icon("Chicken soup"), "🍲");
        assert_eq!(food_icon("Ham and cheese sandwich"), "🥪");
        assert_eq!(food_icon("Cheese pizza"), "🍕");
        assert_eq!(food_icon("Coffee with milk"), "☕");
        assert_eq!(food_icon("Carrot cake"), "🍰");
        assert_eq!(food_icon("Oat milk"), "🥛");
    }

    #[test]
    fn unknown_foods_get_the_plate() {
        assert_eq!(food_icon("Quinoa, cooked"), FALLBACK);
        assert_eq!(food_icon(""), FALLBACK);
    }
}
