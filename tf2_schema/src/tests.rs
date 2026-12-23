//! A small file, made up for these tests, with each of the shapes that the real one has.
use crate::*;
use keyvalues::{parse, Document};

const FILE: &[u8] = br##"
"items_game"
{
    "qualities"
    {
        "Plain"   { "value" "0" }
        "rare1"   { "value" "6" }
        "broken"  { "value" "six" }
        "none"    { "other" "7" }
    }
    "prefabs"
    {
        "base"
        {
            "item_slot"    "melee"
            "Item_Quality" "Plain"
            "capabilities" { "nameable" "1"  "paintable" "1" }
            "static_attrs" { "weight" "3"  "color" "10" }
        }
        "left"   { "prefab" "base"  "side" "left"   "only_left" "yes" }
        "right"  { "prefab" "base"  "side" "right"  "item_slot" "primary" }
        "ring_a" { "prefab" "ring_b" }
        "ring_b" { "prefab" "ring_a" }
        "self"   { "prefab" "self" }
        "word"   "no block"
    }
    "items"
    {
        "default" { "item_slot" "none" }
        "1"       { "prefab" "base"  "item_quality" "rare1"  "capabilities" { "paintable" "0" } }
        "2"       { "prefab" "left  right "  "attributes" { "color" { "attribute_class" "c"  "value" "11" } } }
        "3"       { "prefab" "unknown base word" }
        "4"       { "prefab" "left"  "side" { "inner" "1" } }
        "5"       { "prefab" "ring_a" }
        "6"       { "prefab" "self" }
        "7"       { "name" "bare" }
        "7"       { "name" "again" }
        "08"      { "name" "eight" }
        "4294967296" { "name" "too large" }
    }
    "attributes"
    {
        "142" { "name" "color"  "attribute_class" "c"  "stored_as_integer" "0"  "hidden" "1"  "can_affect_market_name" "1" }
        "143" { "name" "weight"  "hidden" "0"  "effect_type" "neutral" }
    }
    "attribute_controlled_attached_particles"
    {
        "cosmetic_unusual_effects" { "13" { "system" "fire" }  "x" { "system" "none" } }
        "Weapon_Unusual_Effects"   { "701" { "system" "hot" } }
        "taunt_unusual_effects"    { "3001" { "other" "1" } }
        "killstreak_eyeglows"      { "2002" { "system" "eyes" } }
        "other_particles"          { "1" { "system" "smoke" } }
    }
    "kill_eater_score_types"
    {
        "0" { "type_name" "Kills" }
        "1" { "type_name" "Points"  "level_data" "PointRanks" }
    }
    "item_levels"
    {
        "PointRanks" { "1" { "score" "10" }  "2" { "score" "25" }  "3" { "rank" "last" } }
    }
    "string_lookups" { "Colors" { "0" "Red"  "1" "Blue"  "many" "All" } }
    "string_lookups" { "Colors" { "9" "Never read" } }
}"##;

fn text(text: Option<&[u8]>) -> Option<&str> {
    text.map(|text| std::str::from_utf8(text).unwrap())
}

fn with_file(check: impl Fn(&Schema<'_>)) {
    let document: Document = parse(FILE, false).ok().unwrap();
    check(&Schema::read(&document).ok().unwrap());
}

fn with_item(defindex: u32, check: impl Fn(Item<'_>)) {
    with_file(|schema| check(schema.item(defindex).ok().unwrap().unwrap()));
}

fn rows<'a>(rows: &[Row<'a>]) -> Vec<(u32, &'a str)> {
    rows.iter().map(|row| (row.number, std::str::from_utf8(row.name).unwrap())).collect()
}

#[test]
fn numbers_items() {
    // Neither `default` nor a number that doesn't fit is an item.
    with_file(|schema| assert_eq!(schema.defindexes(), [1, 2, 3, 4, 5, 6, 7, 7, 8]));
    with_file(|schema| assert!(schema.item(9).ok().unwrap().is_none()));
}

#[test]
fn own_keys_win() {
    with_item(1, |item| {
        assert_eq!(item.defindex, 1);
        assert_eq!(text(item.text(b"item_quality")), Some("rare1"));
        assert_eq!(text(item.text(b"ITEM_SLOT")), Some("melee"));
        assert!(item.can(b"nameable"));
        assert!(!item.can(b"paintable"));
        assert!(!item.can(b"strangify"));
    });
}

#[test]
fn earlier_prefabs_win() {
    with_item(2, |item| {
        assert_eq!(text(item.text(b"side")), Some("left"));
        assert_eq!(text(item.text(b"only_left")), Some("yes"));
        // `left` lies on `base` too, which goes over what `right` says.
        assert_eq!(text(item.text(b"item_slot")), Some("melee"));
    });
}

#[test]
fn attributes_win_over_static_ones() {
    with_item(2, |item| {
        assert_eq!(text(item.attribute(b"color")), Some("11"));
        assert_eq!(item.number(b"color"), Some(11));
        assert_eq!(item.number(b"weight"), Some(3));
        assert_eq!(item.number(b"height"), None);
    });
}

#[test]
fn skips_prefabs_that_are_not_there() {
    with_item(3, |item| assert_eq!(text(item.text(b"item_slot")), Some("melee")));
}

#[test]
fn keeps_a_text_and_a_block_of_one_name() {
    with_item(4, |item| {
        let side = item.keys.get(b"side").unwrap();
        assert_eq!(text(side.text), Some("left"));
        assert_eq!(text(side.inside.text(b"inner")), Some("1"));
    });
}

#[test]
fn refuses_circles() {
    with_file(|schema| {
        assert_eq!(schema.item(5).err(), Some(Error::CircularPrefabs));
        assert_eq!(schema.item(6).err(), Some(Error::CircularPrefabs));
        assert!(schema.item(7).is_ok());
    });
}

#[test]
fn takes_the_first_of_two_items() {
    with_item(7, |item| assert_eq!(text(item.text(b"name")), Some("bare")));
    with_item(8, |item| assert_eq!(text(item.text(b"name")), Some("eight")));
}

#[test]
fn lists_names_once() {
    with_item(1, |item| {
        let names: Vec<_> = item.keys.names().into_iter().map(|name| text(Some(name)).unwrap()).collect();
        assert_eq!(names, ["item_slot", "Item_Quality", "capabilities", "static_attrs", "prefab"]);
        assert_eq!(item.keys.inside(b"capabilities").names().len(), 2);
        assert!(item.keys.inside(b"nothing").names().is_empty());
    });
}

#[test]
fn reads_other_sections() {
    with_file(|schema| {
        assert_eq!(rows(&schema.values(b"qualities")), [(0, "Plain"), (6, "rare1")]);
        assert!(schema.values(b"rarities").is_empty());
        // As in the game, only the first of two blocks with one name counts.
        assert_eq!(rows(&schema.string_lookup(b"colors")), [(0, "Red"), (1, "Blue")]);
        assert!(schema.section(b"item_levels").is_some() && schema.section(b"item_sets").is_none());

        let effects: Vec<_> = schema.effects().iter().map(|effect| (effect.id, effect.kind, text(effect.system))).collect();
        assert_eq!(effects, [
            (13, EffectKind::Cosmetic, Some("fire")),
            (701, EffectKind::Weapon, Some("hot")),
            (3001, EffectKind::Taunt, None),
            (2002, EffectKind::Eyeglow, Some("eyes")),
            (1, EffectKind::Other, Some("smoke")),
        ]);

        let [color, weight] = schema.attributes()[..] else { panic!() };
        assert_eq!((color.defindex, text(color.name), text(color.class)), (142, Some("color"), Some("c")));
        assert_eq!((color.hidden, color.stored_as_integer, color.can_affect_market_name), (true, false, true));
        assert_eq!((weight.hidden, text(weight.class), text(weight.effect_type)), (false, None, Some("neutral")));

        let scores: Vec<_> = schema.score_types().iter().map(|kind| (kind.id, text(kind.type_name), text(kind.level_data))).collect();
        assert_eq!(scores, [(0, Some("Kills"), None), (1, Some("Points"), Some("PointRanks"))]);
        let levels = schema.levels();
        assert_eq!(levels.len(), 1);
        let ranks: Vec<_> = levels[0].levels.iter().map(|level| (level.level, level.score)).collect();
        assert_eq!(ranks, [(1, Some(10)), (2, Some(25)), (3, None)]);
    });
}

#[test]
fn needs_items_game() {
    let document = parse(b"\"other\" { }", false).ok().unwrap();
    assert_eq!(Schema::read(&document).err(), Some(Error::NoItemsGame));
    let document = parse(b"\"items_game\" { }", false).ok().unwrap();
    assert!(Schema::read(&document).ok().unwrap().defindexes().is_empty());
}

#[test]
fn reads_whole_numbers() {
    assert_eq!(whole_number(b"0042"), Some(42));
    assert_eq!(whole_number(b"4294967295"), Some(u32::MAX));
    for wrong in [&b""[..], b"4294967296", b"-1", b"1.0", b" 1", b"99999999999999999999"] {
        assert_eq!(whole_number(wrong), None);
    }
}

#[test]
fn tells_differences() {
    let row = |number, name| Row { number, name };
    let (one, two, too) = (row(1, &b"one"[..]), row(2, &b"two"[..]), row(2, &b"too"[..]));
    assert!(differences(&[one, two], &[two, one, one]).is_empty());
    let found = differences(&[one, two], &[too, one]);
    let [Difference::OnlyFirst(first), Difference::OnlySecond(second)] = found[..] else { panic!() };
    assert_eq!((first.name, second.name), (two.name, too.name));
}

#[test]
fn finds_texts() {
    let file = br##""lang" { "Language" "English"  "Tokens" {
        "Bat" "A \"bat\""
        "Attrib_Particle13" "Fire"
        "9_12_field { field_number: 2 }" "Paint"
        "9_x_field { field_number: 2 }"  "No number"
        "9_12_field { field_number: 3 }" "Other field"
    } }"##;
    let document = parse(file, true).ok().unwrap();
    let texts = Texts::read(&document).unwrap();
    assert_eq!(text(texts.get(b"#bat")), Some("A \"bat\""));
    assert_eq!(text(texts.named(b"Bat")), Some("A \"bat\""));
    assert_eq!(text(texts.get(b"#Ball")), None);
    assert_eq!(text(texts.get(b"Plain words")), Some("Plain words"));
    assert_eq!(text(texts.get(b"")), Some(""));
    assert_eq!(rows(&texts.war_paints()), [(12, "Paint")]);
    assert_eq!((text(texts.effect(13)), text(texts.effect(1))), (Some("Fire"), None));
    assert!(Texts::read(&parse(b"\"lang\" { }", true).ok().unwrap()).is_none());
}

#[test]
fn turns_utf_16_into_utf_8() {
    // Each kind of length, a pair at each end, halves in every wrong place, and the mark.
    let texts: [&[u16]; 12] = [
        &[], &[0xFEFF], &[0xFEFF, 0xFEFF, 0x41], &[0x41, 0xFEFF], &[0x7F, 0x80, 0x7FF, 0x800, 0xD7FF, 0xE000, 0xFFFF],
        &[0xD800, 0xDC00, 0xDBFF, 0xDFFF], &[0xD800], &[0xDC00], &[0xD800, 0x41], &[0xDC00, 0xD800], &[0xD800, 0xD800, 0xDC00],
        &[0xFEFF, 0xD83D, 0xDE00, 0x21],
    ];
    for units in texts {
        let bytes: Vec<u8> = units.iter().flat_map(|unit| unit.to_le_bytes()).collect();
        let without_mark = units.strip_prefix(&[0xFEFF]).unwrap_or(units);
        assert_eq!(utf8(&bytes).unwrap(), String::from_utf16_lossy(without_mark).as_bytes(), "{units:x?}");
    }
    assert!(utf8(&[0x41]).is_none());
}
