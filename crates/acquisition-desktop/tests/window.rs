//! The browser-driven check (C187) of the window's page: `acq-desktop
//! --no-window` over the seeded world with a tab of 1,200 items recorded
//! beside it (`harness::world`), its page loaded in the headless browser
//! the harness starts and driven as a user's keys and pointer would. What
//! the page draws is compared with what `POST /ask` answers for the same
//! ask, so each check holds the page to the window's rules and holds no
//! rule of its own. The refresh's check runs over a logged-in mock world
//! with a daemon instead, and compares the page with what `GET /update`
//! answers.

use serde_json::{Value, json};

use crate::harness::{self, Desktop, Page, Scratch, seeded};

/// The page's list, the name input, the query box.
const LIST: &str = "document.getElementById('list')";
const NAME: &str = "document.querySelector('[data-input=\"name\"]')";
const QUERY: &str = "document.querySelector('[data-input=\"query\"]')";

/// The program over the world, its page open at `width` × `height`, the
/// first document drawn.
fn opened(tag: &str, more: &[&str], width: u32, height: u32) -> (Scratch, Desktop, Page) {
    opened_as(tag, &[], more, width, height, Page::blank)
}

/// [`opened`], for a test that holds the page's requests (`Cdp::hold`).
fn opened_holding(tag: &str, more: &[&str], width: u32, height: u32) -> (Scratch, Desktop, Page) {
    opened_as(tag, &[], more, width, height, Page::blank_holding)
}

/// [`opened`] or [`opened_holding`], over the world with `cards` in its
/// tab of cards (`harness::world_with`).
fn opened_as(
    tag: &str,
    cards: &[Value],
    more: &[&str],
    width: u32,
    height: u32,
    blank: fn(&std::path::Path) -> Page,
) -> (Scratch, Desktop, Page) {
    let scratch = harness::world_with(tag, cards);
    let desk = harness::start(&scratch.0, more);
    let mut page = blank(&harness::profile_of(&scratch));
    size(&mut page, width, height);
    page.navigate(&desk.url);
    page.cdp
        .until("document.getElementById('league').options.length > 0");
    (scratch, desk, page)
}

/// Take `page` off the program it shows, before the test ends that
/// program. A page left on one reads its bar again within seconds (the
/// idle reading), no program answers, and the browser logs the request
/// that failed, which fails the test as it ends: only on a machine slow
/// enough for a reading to fall due first (#620). At a test's end the
/// page is dropped before its program for the same reason, by its
/// place among the declarations or by name.
fn leave(page: &mut Page) {
    page.navigate("about:blank");
}

fn size(page: &mut Page, width: u32, height: u32) {
    page.cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({ "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false }),
    );
}

/// The address the page holds in its URL.
fn address(page: &mut Page) -> String {
    page.cdp
        .eval("decodeURIComponent(location.hash.slice(1))")
        .as_str()
        .expect("an address")
        .to_string()
}

/// The place head of `place` in the list, drawn.
fn head(place: &str) -> String {
    format!("document.querySelector('#body .row.place[data-place=\"{place}\"]')")
}

/// The item row of `id` in the list, drawn.
fn item(id: &str) -> String {
    format!("document.querySelector('#body .row.item[data-id=\"{id}\"]')")
}

/// The next ask of the page that is held (`Cdp::hold`), and the acts it
/// carries.
fn held_ask(page: &mut Page) -> (Value, Value) {
    let held = page.cdp.held();
    let sent: Value =
        serde_json::from_str(held["params"]["request"]["postData"].as_str().unwrap()).unwrap();
    let acts = sent["acts"].clone();
    (held, acts)
}

/// `act` as a page sends it, made on the search the window opens on,
/// whose key is 1 (`Act::On`).
fn on(act: Value) -> Value {
    json!({ "on": { "search": "1", "act": act } })
}

/// The long tab opened by a click on its head, once its rows are drawn.
fn open_bulk(page: &mut Page) {
    page.cdp
        .until(&format!("{} !== null", head(harness::BULK_TAB)));
    page.cdp.click(&head(harness::BULK_TAB));
    let bulk = head(harness::BULK_TAB);
    page.cdp.until(&format!(
        "{bulk} !== null && {bulk}.querySelector('.mark').textContent === '\\u25be'"
    ));
}

/// The rows the view shows, read off the page: each row's index, where it
/// is drawn, and what it shows; once every row in view is held.
fn in_view(page: &mut Page) -> Value {
    page.cdp.until("Drawer.shows()");
    page.cdp.eval(
        "(() => { const v = Drawer.view(); const rows = []; \
           for (let at = v.first; at < v.first + v.shown; at += 1) { \
             const el = document.querySelector(`#body .row[data-row=\"${at}\"]`); \
             if (!el) continue; \
             rows.push(el.dataset.id !== undefined \
               ? { row: at, top: el.offsetTop, id: el.dataset.id, cells: Array.from(el.children, (c) => c.textContent) } \
               : { row: at, top: el.offsetTop, place: el.dataset.place ?? '', name: el.querySelector('.name').textContent, \
                   beside: el.querySelector('.beside')?.textContent ?? null, title: el.querySelector('.name').title, \
                   count: el.querySelector('.count').textContent }); } \
           return { first: v.first, shown: v.shown, h: v.h, rows }; })()",
    )
}

/// The rows `POST /ask` answers for `address` and `count` rows from
/// `first`, as [`in_view`] reads them off the page.
fn answered(desk: &Desktop, address: &str, first: u64, count: u64) -> Vec<Value> {
    let document = desk
        .ask(&json!({ "address": address, "rows": { "at": { "row": first }, "count": count } }));
    document["body"]["drawn"]["list"]["drawn"]
        .as_array()
        .expect("the rows drawn")
        .iter()
        .map(|row| match (&row["head"], &row["item"]) {
            (head, Value::Null) => json!({ "row": head["row"], "place": head["place"],
                "name": head["name"],
                "beside": head["beside"].as_str().map(|beside| format!("({beside})")),
                "title": head.get("hint").unwrap_or(&head["name"]), "count": head["counted"] }),
            (_, item) => json!({ "row": item["row"], "id": item["id"], "cells": item["cells"] }),
        })
        .collect()
}

/// [`in_view`] held to [`answered`]: the same rows, in order, each drawn
/// at its index times the row's height.
fn shows_the_answer(page: &mut Page, desk: &Desktop, at: &str) -> Value {
    let view = in_view(page);
    let (first, shown, h) = (
        view["first"].as_u64().unwrap(),
        view["shown"].as_u64().unwrap(),
        view["h"].as_f64().unwrap(),
    );
    let address = address(page);
    let mut drawn = Vec::new();
    for row in view["rows"].as_array().unwrap() {
        let mut row = row.clone();
        let top = row
            .as_object_mut()
            .unwrap()
            .shift_remove("top")
            .unwrap()
            .as_f64()
            .unwrap();
        assert_eq!(top, row["row"].as_f64().unwrap() * h, "{at}: {row}");
        drawn.push(row);
    }
    assert!(!drawn.is_empty(), "{at}: no row in view");
    assert_eq!(drawn, answered(desk, &address, first, shown), "{at}");
    view
}

/// The layout at two sizes, the C++ app's and a small one: the document
/// never scrolls, at its start or after the panes are scrolled; the list,
/// several views long, scrolls itself; and the form, made longer than its
/// pane as a person drags its query box taller, scrolls itself.
///
/// The card of a long item (a long name, many lines, a tall flavour
/// text) scrolls itself: at each size its pane is taller than it shows,
/// nothing in it is wider than the pane, and scrolled to its end, the
/// line that says where the item lies stands in view.
#[test]
fn the_document_never_scrolls_and_each_pane_does() {
    let (_scratch, _desk, mut page) = opened_as(
        "layout",
        &[long_item()],
        &harness::PC_STANDARD,
        1280,
        720,
        Page::blank,
    );
    pick_card(&mut page, "k-long");
    open_bulk(&mut page);
    for (width, height) in [(1280, 720), (800, 500), (640, 400)] {
        size(&mut page, width, height);
        page.cdp
            .eval(&format!("{QUERY}.style.height = '{}px'; true", height * 2));
        let scrolled = page.cdp.eval(&format!(
            "new Promise((done) => {{ const form = document.getElementById('form-pane'); \
               {LIST}.scrollTop = 4000; form.scrollTop = 300; \
               requestAnimationFrame(() => {{ const doc = document.scrollingElement; done({{ \
                 doc: [doc.scrollHeight - doc.clientHeight, doc.scrollWidth - doc.clientWidth, doc.scrollTop], \
                 list: [{LIST}.scrollHeight > {LIST}.clientHeight, {LIST}.scrollTop], \
                 form: [form.scrollHeight > form.clientHeight, form.scrollTop] }}); }}); }})"
        ));
        assert_eq!(
            scrolled["doc"],
            json!([0, 0, 0]),
            "{width}×{height}: {scrolled}"
        );
        assert_eq!(scrolled["list"][0], true, "{width}×{height}: {scrolled}");
        assert!(
            scrolled["list"][1].as_f64().unwrap() > 0.0,
            "{width}×{height}: {scrolled}"
        );
        assert_eq!(
            scrolled["form"],
            json!([true, 300]),
            "{width}×{height}: {scrolled}"
        );
        // the card's pane, at its start, turned by the wheel to its end as a
        // person turns it: the line of where the item lies comes into view
        const PANE: &str = "document.getElementById('card-pane')";
        const LIES: &str = "(() => { const lies = document.querySelector('#card .lies').getBoundingClientRect(); \
             const shown = document.getElementById('card-pane').getBoundingClientRect(); \
             return lies.top >= shown.top && lies.bottom <= shown.bottom; })()";
        page.cdp.eval(&format!("{PANE}.scrollTop = 0; true"));
        let tall = page.cdp.eval(&format!(
            "[{PANE}.scrollHeight > {PANE}.clientHeight, {PANE}.scrollWidth - {PANE}.clientWidth, {LIES}]"
        ));
        assert_eq!(
            tall,
            json!([true, 0, false]),
            "{width}×{height}: the long item's card is taller than its pane and no wider"
        );
        page.cdp.wheel(PANE, 100_000.0);
        page.cdp.until(LIES);
        let card = page.cdp.eval(
            "(() => { const doc = document.scrollingElement; \
               return [doc.scrollHeight - doc.clientHeight, doc.scrollWidth - doc.clientWidth, doc.scrollTop]; })()",
        );
        assert_eq!(
            card,
            json!([0, 0, 0]),
            "{width}×{height}: the long item's card"
        );
    }
}

/// The art of the items in the tab of cards, on GGG's CDN: a test that
/// draws one holds its request and answers it or fails it, and no
/// request reaches the host.
const ART: &str = "https://web.poecdn.com/gen/image/test/Unique.png";
const ART_REFUSED: &str = "https://web.poecdn.com/gen/image/test/Rare.png";

/// A 2 × 2 PNG, the art a held request is answered with.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x08, 0x02, 0x00, 0x00, 0x00, 0xfd, 0xd4, 0x9a,
    0x73, 0x00, 0x00, 0x00, 0x10, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xd8, 0x1c, 0xc2, 0x00,
    0x44, 0x0c, 0x10, 0x0a, 0x00, 0x1f, 0x9e, 0x04, 0x1d, 0xf0, 0xd5, 0x1d, 0x13, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// A unique with its art, properties, a requirement, a line of two rows
/// and a flavour text; a rare with its art, an implicit and an explicit
/// line, and a line of a source no stylesheet names a colour for.
fn card_items() -> Vec<Value> {
    vec![
        json!({ "id": "k-unique", "name": "Alpha's Howl", "typeLine": "Sinner Tricorne",
            "baseType": "Sinner Tricorne", "rarity": "Unique", "frameTypeId": "Unique",
            "identified": true, "ilvl": 85, "x": 0, "y": 0, "icon": ART,
            "properties": [{ "name": "Evasion Rating", "values": [["690", 1]], "displayMode": 0 }],
            "requirements": [{ "name": "Level", "values": [["70", 0]], "displayMode": 0 }],
            "explicitMods": ["+16 to Strength", "Adds 1 to 2 Fire Damage\nto Attacks"],
            "flavourText": ["Nature respects the strong\r", "And paints the snow red"] }),
        json!({ "id": "k-rare", "name": "Empyrean Knot", "typeLine": "Coral Ring",
            "baseType": "Coral Ring", "rarity": "Rare", "frameTypeId": "Rare", "identified": true,
            "ilvl": 83, "x": 1, "y": 0, "icon": ART_REFUSED,
            "implicitMods": ["+22 to maximum Life"], "explicitMods": ["+16 to Strength"],
            "omenMods": ["A line no stylesheet colours"] }),
    ]
}

/// An item whose card is longer than any pane shows: a long name, many
/// lines and a tall flavour text, and no art.
fn long_item() -> Value {
    let lines: Vec<String> = (1..=40)
        .map(|n| format!("+{n}% increased Damage with Attacks against Enemies"))
        .collect();
    let flavour: Vec<String> = (1..=15)
        .map(|n| format!("Verse {n} of a lament that runs longer than any card\r"))
        .collect();
    json!({ "id": "k-long", "name": "Wailing Hymn of the Thousandfold Drowned Kings Beneath",
        "typeLine": "Vaal Regalia", "baseType": "Vaal Regalia", "rarity": "Unique",
        "frameTypeId": "Unique", "identified": true, "ilvl": 86, "x": 2, "y": 0,
        "properties": [{ "name": "Energy Shield", "values": [["412", 1]], "displayMode": 0 }],
        "explicitMods": lines, "flavourText": flavour })
}

/// The tab of cards opened and `id` clicked in it, once its card is
/// drawn.
fn pick_card(page: &mut Page, id: &str) {
    let cards = head(harness::CARDS_TAB);
    page.cdp.until(&format!("{cards} !== null"));
    if page.cdp.eval(&format!("{} === null", item(id))) == json!(true) {
        page.cdp.click(&cards);
        page.cdp.until(&format!("{} !== null", item(id)));
    }
    page.cdp.click(&item(id));
    page.cdp.until(&format!(
        "document.getElementById('card').dataset.frame !== undefined && \
         Array.from(document.querySelectorAll('#body .row.picked'), (r) => r.dataset.id).join() === '{id}' && \
         document.querySelectorAll('#card .block').length > 0"
    ));
}

/// The card's button finds more like its item: a search is
/// added with the item's query in its box, its list holds the item, picked
/// still, and one like it and not the lesser one, and closing it leaves
/// the search the person was in, its text as typed. What the query is
/// without is said beside the button.
#[test]
fn the_cards_button_finds_more_like_its_item() {
    let ring = |id: &str, x: u32, life: u32| {
        json!({ "id": id, "name": "Empyrean Knot", "typeLine": "Coral Ring",
            "baseType": "Coral Ring", "rarity": "Rare", "frameTypeId": "Rare",
            "identified": true, "ilvl": 83, "x": x, "y": 0,
            "explicitMods": [format!("+{life} to maximum Life")],
            "omenMods": ["A line of a source the search has no word for"] })
    };
    let cards = [
        ring("k-held", 0, 50),
        ring("k-like", 1, 60),
        ring("k-less", 2, 40),
    ];
    let (_scratch, _desk, mut page) = opened_as(
        "morelike",
        &cards,
        &harness::PC_STANDARD,
        1000,
        600,
        Page::blank,
    );
    page.cdp.click(QUERY);
    page.cdp.keys("base:coral");
    page.cdp
        .until("document.getElementById('query').textContent.includes('base:coral')");
    pick_card(&mut page, "k-held");
    assert_eq!(
        page.cdp
            .eval("document.querySelector('#card .left-out').textContent"),
        json!("1 part of this item is left out: the search does not match the item by it")
    );

    page.cdp.click("document.querySelector('#card .more')");
    page.cdp.until(&format!("{} === null", item("k-less")));
    let query = r##"base="Coral Ring" line("# to maximum Life" source=explicit arg1>=50)"##;
    assert_eq!(page.cdp.eval(&format!("{QUERY}.value")), json!(query));
    assert_eq!(
        page.cdp.eval(
            "Array.from(document.querySelectorAll('#body .row.item'), \
             (r) => [r.dataset.id, r.classList.contains('picked')])"
        ),
        json!([["k-held", true], ["k-like", false]])
    );
    let searches = "Array.from(document.querySelectorAll('#searches .search'), \
         (tab) => tab.classList.contains('shown'))";
    assert_eq!(page.cdp.eval(searches), json!([false, true]));

    page.cdp
        .click("document.querySelector('#searches .search.shown .close')");
    page.cdp.until(&format!("{QUERY}.value === 'base:coral'"));
    page.cdp.until(&format!("{} !== null", item("k-less")));
}

/// What the program's card copies of the item picked, as `POST /ask`
/// answers it.
fn copies(desk: &Desktop, page: &mut Page) -> Value {
    let document = desk.ask(&json!({ "address": address(page) }));
    document["body"]["drawn"]["card"]["copies"].clone()
}

/// The browser's word on whether the page of `desk` may write the
/// clipboard, or read it.
fn clipboard(page: &mut Page, desk: &Desktop, name: &str, setting: &str) {
    let origin = desk.url.split('/').take(3).collect::<Vec<_>>().join("/");
    page.cdp.call(
        "Browser.setPermission",
        json!({ "origin": origin, "permission": { "name": name }, "setting": setting }),
    );
}

/// The card's button puts its item's text on the clipboard, every byte of
/// it as the window answers it (Windows' clipboard makes a lone line feed
/// a carriage return and a line feed), and the card says so until another
/// card is drawn. An item with no text has the reason and no button.
#[test]
fn the_cards_button_copies_its_item_and_says_so() {
    let mut cards = card_items();
    // no art: nothing is asked of GGG's CDN
    for card in &mut cards {
        card.as_object_mut().unwrap().shift_remove("icon");
    }
    let (_scratch, desk, mut page) = opened_as(
        "copy",
        &cards,
        &harness::PC_STANDARD,
        1000,
        600,
        Page::blank,
    );
    clipboard(&mut page, &desk, "clipboard-read", "granted");
    pick_card(&mut page, "k-unique");
    let says = "document.querySelector('#card .copy-says').textContent";
    assert_eq!(
        page.cdp.eval(&format!(
            "[document.querySelector('#card .copy').textContent, {says}]"
        )),
        json!(["Copy item", ""])
    );
    page.cdp.click("document.querySelector('#card .copy')");
    page.cdp.until(&format!("{says} === 'Copied'"));
    let text = copies(&desk, &mut page)["text"].clone();
    assert!(
        text.as_str()
            .is_some_and(|text| text.starts_with("Item Class: Helmets\r\n")),
        "{text}"
    );
    let held = match cfg!(windows) {
        true => json!(
            text.as_str()
                .unwrap()
                .replace("\r\n", "\n")
                .replace('\n', "\r\n")
        ),
        false => text,
    };
    assert_eq!(page.cdp.eval("navigator.clipboard.readText()"), held);

    pick_card(&mut page, "k-rare");
    page.cdp
        .until("document.querySelector('#card .copy-not') !== null");
    assert_eq!(
        page.cdp.eval(
            "[document.querySelector('#card .copy-not').textContent, \
             document.querySelectorAll('#card .copy, #card .copy-says').length]"
        ),
        json!([copies(&desk, &mut page)["not"], 0])
    );
    leave(&mut page);
}

/// A browser that refuses the clipboard: the card says so and shows the
/// text, selected, to copy by hand.
#[test]
fn a_refused_clipboard_shows_the_text_to_copy_by_hand() {
    let (_scratch, desk, mut page) = opened_as(
        "copyrefused",
        &[long_item()],
        &harness::PC_STANDARD,
        1000,
        600,
        Page::blank,
    );
    clipboard(&mut page, &desk, "clipboard-write", "denied");
    pick_card(&mut page, "k-long");
    page.cdp.click("document.querySelector('#card .copy')");
    page.cdp
        .until("document.querySelector('#card .copy-text') !== null");
    // a text box holds each break as LF whatever it is given
    let text = copies(&desk, &mut page)["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        page.cdp.eval(
            "(() => { const box = document.querySelector('#card .copy-text'); \
               return [document.querySelector('#card .copy-says').firstChild.textContent, box.value, \
                 document.activeElement === box && box.selectionEnd - box.selectionStart === box.value.length]; })()"
        ),
        json!([
            "Your browser did not allow the copy. Copy the text from here:",
            text.replace("\r\n", "\n").replace('\r', "\n"),
            true
        ])
    );
    leave(&mut page);
}

/// The card drawn: the lines of its price, then block by block, each line
/// its kind and its text.
fn card_drawn(page: &mut Page) -> Value {
    page.cdp.eval(
        "[Array.from(document.querySelectorAll('#card .priced'), (p) => p.textContent), \
          ...Array.from(document.querySelectorAll('#card .block'), (b) => \
            Array.from(b.children, (p) => [p.dataset.kind, p.textContent]))]",
    )
}

/// The card `POST /ask` answers for the page's address, as
/// [`card_drawn`] reads one.
fn card_answered(desk: &Desktop, page: &mut Page) -> Value {
    let document =
        desk.ask(&json!({ "address": address(page), "rows": { "at": "pick", "count": 4 } }));
    let card = &document["body"]["drawn"]["card"];
    assert_ne!(
        card["priced"],
        json!([]),
        "a line of the trade site: {card}"
    );
    let blocks = card["blocks"]
        .as_array()
        .expect("a card's blocks")
        .iter()
        .map(|b| {
            b["lines"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| json!([l["kind"], l["text"]]))
                .collect()
        });
    json!(
        std::iter::once(card["priced"].clone())
            .chain(blocks)
            .collect::<Vec<Value>>()
    )
}

/// The computed colour of the first element `selector` names.
fn colour(page: &mut Page, selector: &str) -> Value {
    page.cdp.eval(&format!(
        "getComputedStyle(document.querySelector('{selector}')).color"
    ))
}

/// A picked item's card, drawn: its blocks in the document's order with a
/// rule between two, a line of two rows two rows high, a line coloured
/// by its kind and a kind the stylesheet does not name in the text's
/// own, the head by the item's frame. Its art, held, stands only once
/// answered, after the lines; refused, the card shows every line and no
/// image. No request reaches GGG's CDN: each is held and answered here.
#[test]
fn a_picked_items_card_draws_its_blocks_by_kind_and_its_art_once_loaded() {
    let (_scratch, desk, mut page) = opened_as(
        "card",
        &card_items(),
        &harness::PC_STANDARD,
        1280,
        720,
        Page::blank_holding,
    );
    page.cdp.hold("https://web.poecdn.com/*");

    // the unique: its lines stand while its art is held, and the art after
    pick_card(&mut page, "k-unique");
    let held = page.cdp.held();
    assert_eq!(held["params"]["request"]["url"], ART);
    assert_eq!(card_drawn(&mut page), card_answered(&desk, &mut page));
    assert_eq!(
        page.cdp.eval("Array.from(document.querySelectorAll('#card img'), (i) => i.hidden || i.getBoundingClientRect().width === 0)"),
        json!([true]),
        "the art stands before it is answered"
    );
    page.cdp.fulfil(&held, "image/png", PNG);
    page.cdp.until(
        "(() => { const art = document.querySelector('#card img'); \
           return art !== null && !art.hidden && art.naturalWidth === 2 && art.getBoundingClientRect().width > 0; })()",
    );
    // a rule between two blocks and none before the first
    let rules = page.cdp.eval(
        "Array.from(document.querySelectorAll('#card .block'), (b) => getComputedStyle(b).borderTopStyle !== 'none' && getComputedStyle(b).borderTopWidth !== '0px')",
    );
    // the price's lines stand before the blocks
    let blocks = card_drawn(&mut page).as_array().unwrap().len() - 1;
    let mut expected = vec![false];
    expected.resize(blocks, true);
    assert_eq!(rules, json!(expected));
    // a line of two rows is drawn two rows high
    let heights = page.cdp.eval(
        "Array.from(document.querySelectorAll('#card [data-kind=\"explicit\"]'), (p) => p.getBoundingClientRect().height)",
    );
    let (one, two) = (heights[0].as_f64().unwrap(), heights[1].as_f64().unwrap());
    assert!(
        (two / one - 2.0).abs() < 0.05,
        "one row {one}, two rows {two}"
    );
    // an explicit line is coloured apart from a property's
    let explicit = colour(&mut page, "#card [data-kind=\"explicit\"]");
    assert_ne!(
        explicit,
        colour(&mut page, "#card [data-kind=\"property\"]")
    );
    let unique = colour(&mut page, "#card .name");

    // the rare: its art refused, the card shows every line and no image
    page.expects_wrong("ERR_CONNECTION_REFUSED");
    pick_card(&mut page, "k-rare");
    let held = page.cdp.held();
    assert_eq!(held["params"]["request"]["url"], ART_REFUSED);
    page.cdp.fail(&held, "ConnectionRefused");
    page.cdp
        .until("document.querySelector('#card img') === null");
    assert_eq!(card_drawn(&mut page), card_answered(&desk, &mut page));
    assert_ne!(
        colour(&mut page, "#card .name"),
        unique,
        "a unique's head and a rare's"
    );
    assert_eq!(
        colour(&mut page, "#card [data-kind=\"omen\"]"),
        colour(&mut page, "#card"),
        "a kind the stylesheet does not name draws in the text's own"
    );
}

/// The account a first run logs in as.
const NEWCOMER: &str = "Newcomer#1";

/// The seeded world's hostile tab and its item's note, each drawn as its
/// own characters: the tab's head, the league chosen in the bar, shows the
/// name as written and no element of its markup; the item, picked by a
/// click, shows its note as its card's last line, as written.
#[test]
fn the_hostile_names_are_drawn_as_their_own_characters() {
    let (_scratch, _desk, mut page) = opened("hostile", &[], 1280, 720);
    // the window opens on the leagues to choose from
    page.cdp.until("!document.getElementById('choose').hidden");
    assert_eq!(
        page.cdp
            .eval("document.querySelector('#choose p').textContent"),
        "Choose a league:"
    );
    page.cdp.click(
        "Array.from(document.querySelectorAll('#choose button')).find((b) => b.dataset.name === 'Hardcore' && b.dataset.realm === 'pc')",
    );
    page.cdp
        .until(&format!("{} !== null", head(seeded::HOSTILE_TAB)));
    let name = page.cdp.eval(&format!(
        "{}.querySelector('.name').textContent",
        head(seeded::HOSTILE_TAB)
    ));
    assert_eq!(name, json!(seeded::HOSTILE_TAB_NAME));
    page.cdp.click(&head(seeded::HOSTILE_TAB));
    page.cdp
        .until(&format!("{} !== null", item(seeded::HOSTILE_ITEM)));
    page.cdp.click(&item(seeded::HOSTILE_ITEM));
    page.cdp
        .until("document.querySelector('#card [data-kind=\"note\"]') !== null");
    let note = page
        .cdp
        .eval("document.querySelector('#card .block:last-of-type > :last-child').dataset.kind + '|' + document.querySelector('#card [data-kind=\"note\"]').textContent");
    assert_eq!(note, json!(format!("note|{}", seeded::HOSTILE_NOTE)));
    assert_eq!(
        page.cdp
            .eval("document.querySelectorAll('main script, main b, main i').length"),
        json!(0),
        "markup of a name or a note became elements"
    );
}

/// Every cell of each item row in view, and every head, stands on its
/// row's one line: the columns lie side by side however many the list
/// has. The heads' columns are answered, for the caller to hold.
fn stands_on_one_line(page: &mut Page, at: &str) -> Value {
    let seen = page.cdp.eval(
        "(() => { const top = (el) => Math.round(el.getBoundingClientRect().top);
            const off = (row, cells) => cells.filter((cell) => top(cell) !== top(row)).length;
            const heads = document.getElementById('heads');
            const rows = Array.from(document.querySelectorAll('#body .row.item'));
            return { heads: Array.from(heads.querySelectorAll(':scope > .head'), (h) => h.dataset.column),
                rows: rows.length,
                off: off(heads, Array.from(heads.children))
                    + rows.reduce((n, row) => n + off(row, Array.from(row.children)), 0) }; })()",
    );
    assert!(
        seen["rows"].as_u64().unwrap() > 0,
        "{at}: an item row is in view: {seen}"
    );
    assert_eq!(
        seen["off"],
        json!(0),
        "{at}: a head or a cell stands off its row's line: {seen}"
    );
    seen["heads"].clone()
}

/// The list's window: at the long tab's top, its middle and its end, the
/// rows in view are the rows `POST /ask` answers for the same rows wanted,
/// each drawn at its index times the row's height.
#[test]
fn the_rows_in_view_are_those_the_window_answers() {
    let (_scratch, desk, mut page) = opened("rows", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    let rows = page
        .cdp
        .eval("Math.round(document.getElementById('spacer').offsetHeight / Drawer.view().h)")
        .as_u64()
        .unwrap();
    assert!(
        rows > harness::BULK as u64,
        "the list holds the long tab: {rows} rows"
    );
    for (at, scroll) in [
        ("the top", "0".to_string()),
        ("the middle", format!("{LIST}.scrollHeight / 2")),
        ("the end", format!("{LIST}.scrollHeight")),
        ("the top again", "0".to_string()),
    ] {
        page.cdp.eval(&format!("{LIST}.scrollTop = {scroll}; true"));
        let view = shows_the_answer(&mut page, &desk, at);
        if at == "the end" {
            let last = view["rows"].as_array().unwrap().last().unwrap()["row"].clone();
            assert_eq!(last, json!(rows - 1), "the end shows the last row");
        }
    }
    // a value the query compares stands in a column of its own, beside
    // the name and the price, in every row in view
    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=60");
    page.cdp
        .until("document.getElementById('query').textContent.includes('ilvl>=60')");
    page.cdp
        .eval(&format!("{LIST}.scrollTop = {LIST}.scrollHeight / 2; true"));
    let view = shows_the_answer(&mut page, &desk, "a value in view");
    let heads = page
        .cdp
        .eval("Array.from(document.querySelectorAll('#heads .head'), (h) => h.dataset.column)");
    assert_eq!(heads, json!(["name", "price", "ilvl"]), "{view}");
    assert_eq!(stands_on_one_line(&mut page, "a value in view"), heads);
    assert!(
        view["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["id"].is_string())
            .all(|row| row["cells"][2].as_str().unwrap().parse::<u64>().unwrap() >= 60),
        "each item row shows its item level: {view}"
    );
    // the price's head clicked: the list ordered by the price's word, and
    // each head's tooltip what the document says of it, whatever its words
    let price = "document.querySelector('#heads > .head[data-column=\"price\"]')";
    page.cdp.click(price);
    page.cdp
        .until(&format!("{price}.textContent === 'Price\u{25b2}'"));
    let document = desk.ask(&json!({ "address": address(&mut page) }));
    let columns = &document["body"]["drawn"]["list"]["columns"];
    assert_ne!(columns[1]["said"], "", "{document}");
    assert_eq!(
        page.cdp.eval(&format!(
            "[{price}.title, document.querySelector('#heads > .head[data-column=\"name\"]').title]"
        )),
        json!([columns[1]["said"], columns[0]["said"]])
    );
}

/// A reload draws the same search and pick, and the rows at the pick:
/// a name typed, the last item picked by its key, then the page loaded
/// again from its URL alone. As it goes, the page says it is leaving
/// (`POST /bye`), which a program serving `--no-window` answers and
/// otherwise leaves be.
#[test]
fn a_reload_draws_the_same_search_and_pick_and_the_rows_at_the_pick() {
    let (_scratch, desk, mut page) = opened_holding("reload", &harness::PC_STANDARD, 1000, 600);
    page.cdp.click(NAME);
    page.cdp.keys("bulk 11");
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk 11')");
    // a search that compares nothing has the name and the price alone,
    // and they still lie side by side
    assert_eq!(
        stands_on_one_line(&mut page, "a name typed"),
        json!(["name", "price"])
    );
    page.cdp.click(LIST);
    page.cdp.press("End");
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('picked')",
        item("b1199"),
        item("b1199")
    ));
    let before = address(&mut page);
    // the page's leave, held: its network events miss a request a page
    // sends as it unloads
    page.cdp.hold("*/bye");
    page.cdp.call("Page.reload", json!({}));
    let held = page.cdp.held();
    assert_eq!(held["params"]["request"]["method"], json!("POST"), "{held}");
    assert_eq!(
        held["params"]["request"]["url"],
        json!(format!("{}bye", desk.root())),
        "the page did not say it was leaving"
    );
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.loaded_again();
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('picked')",
        item("b1199"),
        item("b1199")
    ));
    assert_eq!(page.cdp.eval(&format!("{NAME}.value")), json!("bulk 11"));
    assert_eq!(address(&mut page), before);
    assert_eq!(
        page.cdp
            .eval("document.querySelector('#card .name').textContent"),
        json!("Bulk 1199")
    );
    let view = shows_the_answer(&mut page, &desk, "after the reload");
    assert!(
        view["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == "b1199"),
        "the pick's row is in view: {view}"
    );
}

/// Text typed while an ask is held is never rewritten, and the list
/// settles on the last text typed. The first letter's ask is held
/// (`Cdp::hold`), the rest typed meanwhile and a part of it selected. The held ask is let go and the next held in its
/// turn, which the page sends only once the first answer is drawn: then,
/// under that answer, the input holds the whole text, its selection and
/// the focus, and the status line says the first answer's query. Let go
/// too, the next ask carries the whole text, which the list then draws,
/// the input still as typed.
#[test]
fn text_typed_while_an_ask_is_held_is_never_rewritten() {
    let (_scratch, desk, mut page) = opened_holding("typed", &harness::PC_STANDARD, 1000, 600);
    let opened_at = address(&mut page);
    page.cdp.click(NAME);
    page.cdp.hold("*/ask");
    let as_typed = |page: &mut Page, at: &str| {
        assert_eq!(
            page.cdp.eval(&format!(
                "[{NAME}.value, {NAME}.selectionStart, {NAME}.selectionEnd, document.activeElement === {NAME}]"
            )),
            json!(["bulk 0007", 2, 5, true]),
            "{at}: the text, its selection or the focus moved"
        );
    };
    page.cdp.keys("b");
    let (first, sent) = held_ask(&mut page);
    assert_eq!(
        sent,
        json!([on(json!({ "edit": { "input": "name", "text": "b" } }))])
    );
    page.cdp.keys("ulk 0007");
    page.cdp
        .eval(&format!("{NAME}.setSelectionRange(2, 5); true"));
    as_typed(&mut page, "while the first ask is held");

    page.cdp.let_go(&first);
    let (second, sent) = held_ask(&mut page);
    assert_eq!(
        sent,
        json!([on(
            json!({ "edit": { "input": "name", "text": "bulk 0007" } })
        )]),
        "the next ask carries the whole text"
    );
    let drawn = desk.ask(&json!({ "address": opened_at,
        "acts": [on(json!({ "edit": { "input": "name", "text": "b" } }))] }));
    assert_eq!(
        page.cdp
            .eval("document.getElementById('query').textContent"),
        drawn["body"]["drawn"]["query"],
        "the first answer is drawn"
    );
    as_typed(&mut page, "under the first answer");

    page.cdp.hold_no_more();
    page.cdp.let_go(&second);
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk 0007')");
    as_typed(&mut page, "under the last answer");
    page.cdp.until(&format!("{} !== null", item("b0007")));
    shows_the_answer(&mut page, &desk, "the last text typed");
}

/// A head's click opens and closes its place, its count drawn; in the
/// list the keys move the pick, into rows never drawn, and bring it into
/// view.
#[test]
fn a_heads_click_toggles_it_and_the_keys_move_the_pick_into_view() {
    let (_scratch, desk, mut page) = opened("keys", &harness::PC_STANDARD, 1000, 600);
    let bulk = head(harness::BULK_TAB);
    page.cdp.until(&format!("{bulk} !== null"));
    let shut = page
        .cdp
        .eval("document.getElementById('spacer').offsetHeight");
    assert_eq!(
        page.cdp
            .eval(&format!("{bulk}.querySelector('.count').textContent")),
        json!(harness::BULK.to_string())
    );
    open_bulk(&mut page);
    assert_eq!(
        page.cdp.eval(&format!("{} === null", item("b1199"))),
        json!(true),
        "the last row was drawn before the key moved there"
    );
    page.cdp.click(LIST);
    page.cdp.press("End");
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('picked')",
        item("b1199"),
        item("b1199")
    ));
    let view = shows_the_answer(&mut page, &desk, "after End");
    assert!(
        view["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == "b1199"),
        "End's pick is out of view: {view}"
    );
    // Home picks the first item and shows the top of the list, the heads
    // over that item with it
    page.cdp.press("Home");
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('picked')",
        item("b0000"),
        item("b0000")
    ));
    let home = shows_the_answer(&mut page, &desk, "after Home");
    assert_eq!(home["first"], 0, "{home}");
    assert!(home["rows"][0]["place"].is_string(), "{home}");
    // a page down and one more: the row a page and one below
    let page_rows = page.cdp.eval("Drawer.view().page").as_u64().unwrap();
    let below = format!("b{:04}", page_rows + 1);
    page.cdp.press("PageDown");
    page.cdp.press("ArrowDown");
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('picked')",
        item(&below),
        item(&below)
    ));
    let moved = shows_the_answer(&mut page, &desk, "after PageDown and ArrowDown");
    assert!(
        moved["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == below.as_str()),
        "the pick's row is out of view: {moved}"
    );
    page.cdp.eval(&format!("{LIST}.scrollTop = 0; true"));
    page.cdp.until(&format!("{bulk} !== null"));
    page.cdp.click(&bulk);
    page.cdp.until(&format!(
        "{bulk} !== null && {bulk}.querySelector('.mark').textContent === '\\u25b8'"
    ));
    assert_eq!(
        page.cdp
            .eval("document.getElementById('spacer').offsetHeight"),
        shut,
        "closed again, the list is as long as before it opened"
    );
    // every head in view, a character's with what marks it as one
    let heads = shows_the_answer(&mut page, &desk, "closed again");
    let marked = |row: &Value| row["beside"] == "(character)";
    assert!(
        heads["rows"].as_array().unwrap().iter().any(marked),
        "{heads}"
    );
}

/// An order chosen by a head's click brings the list to its top, from its
/// far end, and the rows there are those the window answers.
#[test]
fn an_order_chosen_brings_the_list_to_its_top() {
    let (_scratch, desk, mut page) = opened("order-top", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    page.cdp.click(LIST);
    page.cdp.press("End");
    page.cdp.until(&format!(
        "{} !== null && {LIST}.scrollTop > 0",
        item("b1199")
    ));
    page.cdp
        .click("document.querySelector('#heads > .head[data-column=\"price\"]')");
    page.cdp.until(
        "document.querySelector('#heads .head[data-column=\"price\"]').textContent.includes('\u{25b2}')",
    );
    // the answer that marks the head is the one that moves the list
    assert_eq!(page.cdp.eval(&format!("{LIST}.scrollTop")), json!(0));
    let view = shows_the_answer(&mut page, &desk, "ordered from the end");
    assert_eq!(view["first"], 0, "{view}");
}

/// At 768 wide: the arrow of the order stands whole in its column's head,
/// the head's words cut short beside it; a place's count stands beside its
/// name; and a choice of the form is wide enough to read.
#[test]
fn an_orders_arrow_a_places_count_and_a_forms_choice_stand_whole_in_a_narrow_window() {
    let (_scratch, _desk, mut page) = opened("narrow", &harness::PC_STANDARD, 768, 800);
    // the bar takes a second line at this width as the account is named, and
    // moves what is under it
    page.cdp.until(&format!("{NAMED} !== ''"));
    page.cdp
        .click("document.querySelector('#form .heading[data-group=\"type_filters\"]')");
    const RARITY: &str = "document.querySelector('[data-input=\"type_filters.rarity.option\"]')";
    page.cdp.until(&format!(
        "{RARITY} !== null && {RARITY}.getClientRects().length > 0"
    ));
    // the words of its choice shown, and room beside them for its mark
    let room = page.cdp.eval(&format!(
        "(() => {{ const words = document.createElement('span'); \
           words.style.font = getComputedStyle({RARITY}).font; words.style.position = 'absolute'; \
           words.textContent = 'Any Non-Unique'; document.body.append(words); \
           const wide = words.offsetWidth; words.remove(); \
           return {RARITY}.clientWidth - wide; }})()"
    ));
    assert!(room.as_f64().unwrap() >= 16.0, "the choice's room: {room}");

    let bulk = head(harness::BULK_TAB);
    page.cdp.until(&format!("{bulk} !== null"));
    let gap = page.cdp.eval(&format!(
        "(() => {{ const words = document.createRange(); \
           words.selectNodeContents({bulk}.querySelector('.name')); \
           return {bulk}.querySelector('.count').getBoundingClientRect().left \
             - words.getBoundingClientRect().right; }})()"
    ));
    let gap = gap.as_f64().unwrap();
    assert!((0.0..=16.0).contains(&gap), "the count beside: {gap}");

    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=1");
    const LEVEL: &str = "document.querySelector('#heads > .head[data-column=\"ilvl\"]')";
    page.cdp.until(&format!("{LEVEL} !== null"));
    page.cdp.eval(&format!(
        "{LEVEL}.scrollIntoView({{ inline: 'end' }}); true"
    ));
    page.cdp.click(LEVEL);
    page.cdp.until(&format!("/[▲▼]/.test({LEVEL}.textContent)"));
    let stands = page.cdp.eval(&format!(
        "(() => {{ const head = {LEVEL}; const words = head.querySelector('.words'); \
           const arrow = head.querySelector('.arrow'); \
           return [words.scrollWidth > words.clientWidth, arrow !== null \
             && arrow.getBoundingClientRect().right <= head.getBoundingClientRect().right \
             && arrow.scrollWidth <= arrow.getBoundingClientRect().width + 1]; }})()"
    ));
    assert_eq!(
        stands,
        json!([true, true]),
        "the words are cut, the arrow not"
    );
}

/// The card's pane takes the focus by Tab, after the list, and the keys
/// scroll it to its end; and where a search leaves the card's item out,
/// the card stands and says so.
#[test]
fn the_card_is_reached_and_scrolled_by_the_keys_and_says_when_the_list_lacks_its_item() {
    const PANE: &str = "document.getElementById('card-pane')";
    let (_scratch, desk, mut page) = opened_as(
        "card-keys",
        &[long_item()],
        &harness::PC_STANDARD,
        1000,
        600,
        Page::blank,
    );
    let id = long_item()["id"].as_str().unwrap().to_string();
    pick_card(&mut page, &id);
    page.cdp.eval(&format!("{LIST}.focus(); true"));
    let mut tabs = 0;
    while page.cdp.eval(&format!("document.activeElement === {PANE}")) != json!(true) {
        tabs += 1;
        assert!(tabs < 100, "Tab never reaches the card");
        page.cdp.press("Tab");
    }
    assert_eq!(page.cdp.eval(&format!("{PANE}.scrollTop")), json!(0));
    page.cdp.press("End");
    page.cdp.until(&format!(
        "{PANE}.scrollTop > 0 && {PANE}.scrollTop + {PANE}.clientHeight >= {PANE}.scrollHeight - 1"
    ));

    const SAYS: &str = "document.getElementById('unlisted').textContent";
    assert_eq!(page.cdp.eval(SAYS), "");
    page.cdp.click(NAME);
    page.cdp.keys("bulk");
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk')");
    let document = desk.ask(&json!({ "address": address(&mut page) }));
    let unlisted = &document["body"]["drawn"]["unlisted"];
    assert!(unlisted.is_string(), "{document}");
    assert_eq!(page.cdp.eval(SAYS), *unlisted);
    // the card stands scrolled as it was, and the words are in view over it
    assert_eq!(
        page.cdp.eval(&format!(
            "(() => {{ const pane = {PANE}.getBoundingClientRect(); \
             const says = document.getElementById('unlisted').getBoundingClientRect(); \
             return [{PANE}.scrollTop > 0, says.top >= pane.top - 1 && says.bottom <= pane.bottom]; }})()"
        )),
        json!([true, true])
    );
    assert_eq!(card_drawn(&mut page), card_answered(&desk, &mut page));
}

/// A form that makes no query keeps the rows the page shows, dimmed,
/// with their heads (a refused document has no list, and the columns
/// are the list's), says the refusal's words by the form, and says in
/// the list's notice that the search is not run until the input can be
/// read: the words `POST /ask` answers for the same text. So does a text
/// a number box cannot read: `seventy` in a stat's min keeps the rows,
/// dimmed, with the refusal under that line, the sentence in the list's notice
/// and the text in the address, and `70` typed over it draws the list it
/// narrows to and clears both; a weighted sum's own min stands its
/// refusal under the group's head. At 800 x 600, a stat with a long
/// label refused, the notice stands in the list's pane and every pane in
/// the window.
#[test]
fn a_refused_form_keeps_its_rows_and_says_the_refusals_words() {
    let (_scratch, desk, mut page) = opened("refused", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    let held = page
        .cdp
        .eval("document.querySelectorAll('#body .row').length");
    let heads = "Array.from(document.querySelectorAll('#heads .head'), (h) => h.dataset.column)";
    let headed = page.cdp.eval(heads);
    assert_eq!(headed, json!(["name", "price", "stack"]));
    let before = address(&mut page);
    page.cdp.click(QUERY);
    page.cdp.keys("rarity=");
    page.cdp
        .until("document.getElementById('list-pane').classList.contains('refused')");
    let refusal = desk.ask(&json!({ "address": before,
        "acts": [on(json!({ "edit": { "input": "query", "text": "rarity=" } }))] }));
    let words = refusal["body"]["refused"]["error"]["message"].clone();
    assert!(words.is_string(), "{refusal}");
    page.cdp.until(&format!(
        "document.querySelector('#form .refusal p') !== null && document.querySelector('#form .refusal p').textContent === {words}"
    ));
    // the list's notice: the one sentence the refusal carries, naming
    // the query box
    const SAYS: &str = "document.getElementById('says')";
    let notice = format!("Array.from({SAYS}.children, (p) => p.textContent)");
    let said = refusal["body"]["refused"]["says"].clone();
    assert!(
        said.as_str()
            .is_some_and(|said| said.starts_with("This search is not run until Query can be read")),
        "{refusal}"
    );
    page.cdp
        .until(&format!("!{SAYS}.hidden && {notice}[0] === {said}"));
    assert_eq!(page.cdp.eval(&notice), json!([said]));
    assert_eq!(
        page.cdp
            .eval("document.querySelectorAll('#body .row').length"),
        held,
        "the rows shown were let go"
    );
    assert_eq!(
        page.cdp.eval(heads),
        headed,
        "the heads of the rows kept were let go"
    );
    assert_eq!(
        page.cdp.eval(
            "document.querySelector('#form .refusal').previousElementSibling === \
             document.querySelector('[data-input=\"query\"]').closest('.line')"
        ),
        json!(true),
        "the words stand by the input they refuse"
    );

    // a text that binds draws, and the refusal goes
    let refused = "document.getElementById('list-pane').classList.contains('refused')";
    let drawn = |page: &mut Page, desk: &Desktop| {
        page.cdp.until(&format!(
            "!{refused} && document.querySelector('#form .refusal').hidden"
        ));
        let answered = desk.ask(&json!({ "address": address(page) }));
        let query = answered["body"]["drawn"]["query"].clone();
        page.cdp.until(&format!(
            "document.getElementById('query').textContent === {query}"
        ));
        assert_eq!(
            answered["body"]["drawn"]["says"],
            json!([]),
            "the list drawn says nothing of itself"
        );
        assert_eq!(
            page.cdp
                .eval(&format!("[{SAYS}.hidden, {SAYS}.children.length]")),
            json!([true, 0]),
            "the notice is cleared"
        );
        answered
    };
    // what the page draws when the window refuses: the refusal's words
    // under the input, the one sentence in the list's notice
    let refused_as_answered = |page: &mut Page, desk: &Desktop| {
        let answered = desk.ask(&json!({ "address": address(page) }));
        let body = &answered["body"]["refused"];
        assert_eq!(
            page.cdp.eval(&format!(
                "[document.querySelector('#form .refusal p').textContent, {notice}]"
            )),
            json!([body["error"]["message"], [body["says"]]]),
            "{answered}"
        );
        answered
    };
    // `text` typed in `input`, once the address the page holds has it:
    // a text typed key by key slips on its way (`sevent`), so what a key
    // before the last drew is never taken for the last's
    let typed = |page: &mut Page, input: &str, text: &str| {
        page.cdp.keys(text);
        let name = page.cdp.eval(&format!("{input}.dataset.input"));
        let held = json!(format!("{}:{}", name, json!(text)));
        page.cdp.until(&format!(
            "decodeURIComponent(location.hash.slice(1)).includes({held})"
        ));
    };
    let over = |page: &mut Page, input: &str, text: &str| {
        page.cdp.click(input);
        page.cdp.eval(&format!("{input}.select(); true"));
        typed(page, input, text);
    };
    over(&mut page, QUERY, "rarity=rare");
    drawn(&mut page, &desk);

    // `seventy` in a stat's min
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    pick(&mut page, &desk, LONE_FINDER, "maximum life", LIFE);
    let min = "document.querySelector('[data-input=\"2.min\"]')";
    page.cdp.until(&format!("document.activeElement === {min}"));
    let held = page
        .cdp
        .eval("document.querySelectorAll('#body .row').length");
    typed(&mut page, min, "seventy");
    page.cdp.until(&format!(
        "{refused} && !document.querySelector('#form .refusal').hidden"
    ));
    let at = address(&mut page);
    let refusal = refused_as_answered(&mut page, &desk);
    assert_eq!(refusal["body"]["refused"]["input"], "2.min", "{refusal}");
    assert!(
        refusal["body"]["refused"]["says"]
            .as_str()
            .is_some_and(|said| said.contains("+# to maximum Life min can be read")),
        "{refusal}"
    );
    assert!(
        at.contains(r#""2.min":"seventy""#),
        "the address holds the text: {at}"
    );
    assert_eq!(
        page.cdp.eval(&format!(
            "[document.querySelectorAll('#body .row').length,               getComputedStyle(document.getElementById('body')).opacity < 1,               document.querySelector('#form .refusal').previousElementSibling === {min}.closest('.line'),               document.querySelector('#form .refusal p').textContent]"
        )),
        json!([held, true, true, refusal["body"]["refused"]["error"]["message"]]),
        "the rows kept, dimmed, the refusal's words under the stat's line"
    );
    // `70` over it draws the list it narrows to
    over(&mut page, min, "70");
    let narrowed = drawn(&mut page, &desk);
    assert!(
        narrowed["body"]["drawn"]["items"].as_u64() > Some(0),
        "{narrowed}"
    );

    // a weighted sum's own min, under the group's head; the stat's own
    // bound blanked first and the stat weighted, as a weighted sum that
    // runs has them
    page.cdp.click(min);
    page.cdp.eval(&format!("{min}.select(); true"));
    page.cdp.keys("\u{8}");
    page.cdp
        .until("!decodeURIComponent(location.hash.slice(1)).includes('\"2.min\"')");
    drawn(&mut page, &desk);
    let kind = "document.querySelector('.stat-group[data-key=\"1\"] .kind')";
    page.cdp.eval(&format!("{kind}.focus(); true"));
    page.cdp.type_ahead('w');
    let bound = "document.querySelector('[data-input=\"1.min\"]')";
    page.cdp
        .until(&format!("{kind}.value === 'weight' && {bound} !== null"));
    let weight = "document.querySelector('[data-input=\"2.weight\"]')";
    page.cdp.click(weight);
    typed(&mut page, weight, "1");
    page.cdp.click(bound);
    typed(&mut page, bound, "seventy");
    page.cdp.until(&format!(
        "{refused} && !document.querySelector('#form .refusal').hidden"
    ));
    assert_eq!(
        page.cdp.eval(&format!(
            "document.querySelector('#form .refusal').previousElementSibling === {bound}.closest('.stat-head')"
        )),
        json!(true),
        "a group's bound is refused under the group's head"
    );
    let refusal = refused_as_answered(&mut page, &desk);
    assert!(
        refusal["body"]["refused"]["says"]
            .as_str()
            .is_some_and(|said| said.contains("Weighted Sum min can be read")),
        "{refusal}"
    );
    over(&mut page, bound, "70");
    drawn(&mut page, &desk);

    // a stat with a long label refused at 800 x 600: the notice stands
    // whole in the list's pane, and every pane ends in the window
    size(&mut page, 800, 600);
    let finder = "document.querySelector('.stat-group[data-key=\"1\"] .finder')";
    pick(
        &mut page,
        &desk,
        finder,
        "instead gain up to your maximum number",
        LONG,
    );
    let long = "document.querySelector('[data-input=\"3.min\"]')";
    page.cdp
        .until(&format!("document.activeElement === {long}"));
    typed(&mut page, long, "seventy");
    page.cdp.until(&format!("{refused} && !{SAYS}.hidden"));
    refused_as_answered(&mut page, &desk);
    let seen = page.cdp.eval(&format!(
        "(() => {{ const box = (el) => el.getBoundingClientRect();            const says = box({SAYS}), pane = box(document.getElementById('list-pane'));            return {{ inPane: says.top >= pane.top && says.bottom <= pane.bottom && says.height > 0,              panes: Array.from(document.querySelectorAll('main > .pane'), (p) => box(p).bottom <= innerHeight && box(p).right <= innerWidth) }}; }})()"
    ));
    assert_eq!(seen["inPane"], json!(true), "{seen}");
    assert!(
        seen["panes"]
            .as_array()
            .is_some_and(|panes| !panes.is_empty() && panes.iter().all(|p| p == &json!(true))),
        "a pane ends past the window: {seen}"
    );
}

/// The form's groups in a browser. A headed group is its heading alone
/// until it is clicked. Open, it draws what the document says of each
/// line: a filter the search does not run is a label and its row's
/// sentence, with no control. A number typed in a range filter of the
/// site draws the rows `POST /ask` answers for the same edit. A group
/// opened by hand and one holding a text are open after a reload.
#[test]
fn a_group_opens_at_its_heading_and_a_site_filter_draws_the_rows_the_window_answers() {
    let (_scratch, desk, mut page) = opened("groups", &harness::PC_STANDARD, 1000, 600);
    let heading =
        |group: &str| format!("document.querySelector('#form .heading[data-group=\"{group}\"]')");
    let input = |name: &str| format!("document.querySelector('[data-input=\"{name}\"]')");
    let (ilvl, level) = (input("misc_filters.ilvl.min"), input("req_filters.lvl.min"));
    let lines = |page: &mut Page, group: &str| {
        page.cdp.eval(&format!(
            "Array.from({}.parentElement.querySelectorAll('.line'), (line) => [ \
               line.querySelector('label').textContent, \
               line.querySelectorAll('input, select, textarea').length, \
               line.querySelector('.told').textContent])",
            heading(group)
        ))
    };

    // closed, a group draws no line
    assert_eq!(lines(&mut page, "misc_filters"), json!([]));
    page.cdp.click(&heading("misc_filters"));
    page.cdp.until(&format!("{ilvl} !== null"));
    let document = desk.ask(&json!({ "address": address(&mut page) }));
    let said = |document: &Value, group: &str| -> Vec<Value> {
        document["form"]
            .as_array()
            .expect("the form")
            .iter()
            .find(|shown| shown["group"] == group)
            .expect("the group")["lines"]
            .as_array()
            .expect("its lines")
            .iter()
            .map(|line| {
                let words: Vec<&str> = line["told"]["words"]
                    .as_array()
                    .map(|words| words.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                json!([
                    line["label"],
                    line["inputs"].as_array().unwrap().len(),
                    words.join(" ")
                ])
            })
            .collect()
    };
    let open = said(&document, "misc_filters");
    assert_eq!(lines(&mut page, "misc_filters"), json!(open));
    let without_control: Vec<&Value> = open.iter().filter(|line| line[1] == 0).collect();
    assert!(
        !without_control.is_empty() && without_control.iter().all(|line| line[2] != ""),
        "a filter that does not run says why: {open:?}"
    );

    // a number typed in a range filter
    let before = address(&mut page);
    page.cdp.click(&ilvl);
    page.cdp.keys("84");
    let typed = desk.ask(&json!({ "address": before,
        "acts": [on(json!({ "edit": { "input": "misc_filters.ilvl.min", "text": "84" } }))] }));
    let query = typed["body"]["drawn"]["query"].clone();
    assert!(
        query.as_str().is_some_and(|query| !query.is_empty()),
        "{typed}"
    );
    page.cdp.until(&format!(
        "document.getElementById('query').textContent === {query}"
    ));
    page.cdp
        .until(&format!("{} !== null", head(harness::BULK_TAB)));
    assert_eq!(address(&mut page), typed["address"]);
    shows_the_answer(&mut page, &desk, "a range typed");

    // a second group opened by hand, holding no text; then a reload
    page.cdp.click(&heading("req_filters"));
    page.cdp.until(&format!("{level} !== null"));
    let before = address(&mut page);
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp.until(&format!(
        "{ilvl} !== null && {ilvl}.value === '84' && {level} !== null"
    ));
    assert_eq!(address(&mut page), before);
    for (group, open) in [
        ("misc_filters", "true"),
        ("req_filters", "true"),
        ("socket_filters", "false"),
    ] {
        assert_eq!(
            page.cdp
                .eval(&format!("{}.getAttribute('aria-expanded')", heading(group))),
            json!(open),
            "{group}"
        );
    }
    let reloaded = desk.ask(&json!({ "address": before }));
    assert_eq!(
        lines(&mut page, "misc_filters"),
        json!(said(&reloaded, "misc_filters"))
    );
    assert_eq!(lines(&mut page, "socket_filters"), json!([]));
    shows_the_answer(&mut page, &desk, "after the reload");

    // an open group with no text closes at its heading; one holding a
    // text stays open
    page.cdp.click(&heading("req_filters"));
    page.cdp.until(&format!("{level} === null"));
    page.cdp.click(&heading("misc_filters"));
    page.cdp.click(&heading("req_filters"));
    page.cdp.until(&format!("{level} !== null"));
    assert_eq!(page.cdp.eval(&format!("{ilvl} !== null")), json!(true));
}

/// A group's heading is one element for as long as the page stands, and
/// a group is not drawn again while an edit of one of its inputs waits.
/// So a heading that has the keyboard's focus keeps it through the
/// answer that opens its group, and the same key closes it again. And
/// where the answer to a closing click lands after a person has typed in
/// the group, the input typed in stands, with its text and the focus,
/// until that edit's answer draws the group open: the closing ask is
/// held (`Cdp::hold`), the text typed meanwhile, and the edit's ask held
/// in its turn, which the page sends only once the closing answer is
/// drawn.
#[test]
fn a_heading_keeps_the_focus_and_an_input_typed_in_outlives_its_groups_closing_answer() {
    let (_scratch, desk, mut page) = opened_holding("focus", &harness::PC_STANDARD, 1000, 600);
    let heading = "document.querySelector('#form .heading[data-group=\"req_filters\"]')";
    let level = "document.querySelector('[data-input=\"req_filters.lvl.min\"]')";
    let focused = |page: &mut Page, element: &str| {
        page.cdp
            .eval(&format!("document.activeElement === {element}"))
    };

    // the keyboard: Enter on the heading opens its group, closes it and
    // opens it again, the heading focused throughout
    page.cdp.eval(&format!("{heading}.focus(); true"));
    for open in [true, false, true] {
        page.cdp.keys("\r");
        page.cdp.until(&format!(
            "{heading}.getAttribute('aria-expanded') === '{open}' && ({level} !== null) === {open}"
        ));
        assert_eq!(
            focused(&mut page, heading),
            json!(true),
            "the heading lost the focus as its group drew {open}"
        );
    }
    let open_at = address(&mut page);

    // a closing click, its ask held; then a text typed in the group
    page.cdp.hold("*/ask");
    let close = on(json!({ "heading": { "group": "req_filters" } }));
    let edit = on(json!({ "edit": { "input": "req_filters.lvl.min", "text": "7" } }));
    page.cdp.click(heading);
    let (closing, sent) = held_ask(&mut page);
    assert_eq!(sent, json!([close]));
    page.cdp.click(level);
    page.cdp.keys("7");
    page.cdp.let_go(&closing);
    let (editing, sent) = held_ask(&mut page);
    assert_eq!(sent, json!([edit]), "the next ask carries the text");
    let as_typed = |page: &mut Page, at: &str| {
        assert_eq!(
            page.cdp.eval(&format!(
                "(() => {{ const el = {level}; \
                   return el === null ? null : [el.value, document.activeElement === el]; }})()"
            )),
            json!(["7", true]),
            "{at}: the input typed in, its text or the focus is gone"
        );
    };
    as_typed(&mut page, "under the closing answer");

    page.cdp.hold_no_more();
    page.cdp.let_go(&editing);
    let drawn = desk.ask(&json!({ "address": open_at, "acts": [close, edit] }));
    let query = drawn["body"]["drawn"]["query"].clone();
    assert!(
        query.as_str().is_some_and(|query| !query.is_empty()),
        "{drawn}"
    );
    page.cdp.until(&format!(
        "document.getElementById('query').textContent === {query}"
    ));
    as_typed(&mut page, "under the edit's answer");
    assert_eq!(address(&mut page), drawn["address"]);
    assert_eq!(
        page.cdp
            .eval(&format!("{heading}.getAttribute('aria-expanded')")),
        json!("true")
    );
}

/// An answer the page cannot draw stops nothing. The first letter's ask
/// is held (`Cdp::hold`), the rest typed meanwhile, and the drawer made to throw once,
/// under the first answer. The page still sends the next ask, carrying
/// the whole text, and says the failure in its status line; under the
/// next answer the list draws, the failure's words are gone and the
/// input is as typed.
#[test]
fn an_answer_the_page_cannot_draw_does_not_strand_the_text_typed_meanwhile() {
    let (_scratch, desk, mut page) = opened_holding("undrawn", &harness::PC_STANDARD, 1000, 600);
    // the one test whose page is made to fail: said before it does
    page.expects_wrong("no drawing");
    page.cdp.click(NAME);
    page.cdp.hold("*/ask");
    let said = "document.getElementById('failed').textContent";
    page.cdp.keys("b");
    let (first, _) = held_ask(&mut page);
    page.cdp.keys("ulk 0007");
    page.cdp.eval(
        "(() => { const draw = Drawer.draw; \
           Drawer.draw = () => { Drawer.draw = draw; throw new Error('no drawing'); }; \
           return true; })()",
    );
    page.cdp.let_go(&first);
    let (second, sent) = held_ask(&mut page);
    assert_eq!(
        sent,
        json!([on(
            json!({ "edit": { "input": "name", "text": "bulk 0007" } })
        )]),
        "the next ask carries the whole text"
    );
    let words = page.cdp.eval(said);
    assert!(
        words
            .as_str()
            .is_some_and(|words| words.contains("no drawing")),
        "the failure is not said: {words}"
    );
    // and the harness heard it, to say with a wait that stands too long
    let heard = page.cdp.said_wrong();
    assert!(
        heard.iter().any(|line| line.contains("no drawing")),
        "{heard:?}"
    );

    page.cdp.hold_no_more();
    page.cdp.let_go(&second);
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk 0007')");
    assert_eq!(page.cdp.eval(said), json!(""), "the next answer drew");
    assert_eq!(page.cdp.eval(&format!("{NAME}.value")), json!("bulk 0007"));
    page.cdp.until(&format!("{} !== null", item("b0007")));
    shows_the_answer(&mut page, &desk, "the last text typed");
}

/// A browser that refuses to write its address bar (Safari, past a
/// hundred in ten seconds) still has every answer drawn, and its bar
/// holds the last address once it takes one again.
#[test]
fn an_answer_is_drawn_though_the_browser_refuses_its_address() {
    let (_scratch, desk, mut page) = opened("unkept", &harness::PC_STANDARD, 1000, 600);
    let before = address(&mut page);
    page.cdp.eval(
        "(() => { window.takes = history.replaceState; \
           history.replaceState = () => { throw new Error('too many'); }; \
           return true; })()",
    );
    page.cdp.click(NAME);
    page.cdp.keys("bulk 0007");
    page.cdp.until(&format!(
        "{} !== null && {} === null",
        item("b0007"),
        item("b0008")
    ));
    assert_eq!(
        page.cdp
            .eval("document.getElementById('failed').textContent"),
        json!("")
    );
    assert_eq!(address(&mut page), before);
    page.cdp
        .eval("(() => { history.replaceState = window.takes; return true; })()");
    page.cdp
        .until("decodeURIComponent(location.hash).includes('0007')");
    shows_the_answer(&mut page, &desk, "after the address is kept");
}

/// Two stats of the site's, by the ids its query names them by, which
/// the seeded rings carry: `+# to maximum Life` and `+#% to Fire
/// Resistance`, explicit.
const LIFE: &str = "explicit.stat_3299347043";
const FIRE: &str = "explicit.stat_3372524247";
/// A total, which a weighted sum reads and runs at any weight but 0 and
/// below.
const FIRE_TOTAL: &str = "pseudo.pseudo_total_fire_resistance";
/// A stat of the longest texts the site has.
const LONG: &str = "explicit.stat_2119664154";

/// The stat section's heading, and the finder that stands in no group.
const STATS: &str = "document.querySelector('#form .heading[data-group=\"stats\"]')";
const LONE_FINDER: &str = "document.querySelector('.stats > .finder')";

/// The stat section as the page draws it: each group's key, kind and own
/// inputs, and each stat's key, text and inputs, an input its name and
/// the text it holds.
fn section_drawn(page: &mut Page) -> Value {
    page.cdp.eval(
        "(() => { const held = (el) => Array.from(el.querySelectorAll(':scope > .inputs > [data-input]'), \
             (input) => [input.dataset.input, input.value]); \
           return Array.from(document.querySelectorAll('.stat-group'), (group) => ({ \
             key: group.dataset.key, kind: group.querySelector('.kind').value, \
             inputs: held(group.querySelector('.stat-head')), \
             lines: Array.from(group.querySelectorAll('.line.stat'), (line) => ({ \
               key: line.dataset.key, label: line.querySelector('label').firstChild.textContent, \
               inputs: held(line) })) })); })()",
    )
}

/// [`section_drawn`], of the document `POST /ask` answers for `address`.
fn section_answered(desk: &Desktop, address: &str) -> Value {
    let document = desk.ask(&json!({ "address": address }));
    let section = document["form"]
        .as_array()
        .expect("the form")
        .iter()
        .find_map(|group| group.get("stats"))
        .expect("the stat section stands open")
        .clone();
    let held = |inputs: &Value| -> Vec<Value> {
        inputs
            .as_array()
            .expect("inputs")
            .iter()
            .map(|input| json!([input["name"], input["text"]]))
            .collect()
    };
    section["groups"]
        .as_array()
        .expect("the groups")
        .iter()
        .map(|group| {
            let lines: Vec<Value> = group["lines"]
                .as_array()
                .expect("its lines")
                .iter()
                .map(|line| {
                    json!({ "key": line["key"], "label": line["label"],
                            "inputs": held(&line["inputs"]) })
                })
                .collect();
            json!({ "key": group["key"], "kind": group["kind"],
                    "inputs": held(&group["inputs"]), "lines": lines })
        })
        .collect()
}

/// The ids a finder lists, in order, once its list is at rest, and the
/// id of the entry marked.
fn listed(page: &mut Page, finder: &str) -> (Value, Value) {
    page.cdp.until(&format!(
        "{finder}.querySelector('[role=listbox]').getAttribute('aria-busy') === null && \
         {finder}.querySelector('[role=option]') !== null"
    ));
    let listed = page.cdp.eval(&format!(
        "[Array.from({finder}.querySelectorAll('[role=option]'), (option) => option.dataset.id), \
          Array.from({finder}.querySelectorAll('[role=option][aria-selected=true]'), (option) => option.dataset.id)]"
    ));
    (listed[0].clone(), listed[1].clone())
}

/// The ids `POST /find` answers for the `kind` of finder's `words`.
fn found(desk: &Desktop, kind: &str, words: &str) -> Vec<Value> {
    desk.find(&json!({ "finder": kind, "words": words }))["entries"]
        .as_array()
        .expect("the entries")
        .iter()
        .map(|entry| entry["id"].clone())
        .collect()
}

/// Words typed in `finder` list what the program answers for them, the
/// first marked; the arrows then move the mark to `id`, and Enter picks
/// it.
fn pick(page: &mut Page, desk: &Desktop, finder: &str, words: &str, id: &str) {
    let kind = page.cdp.eval(&format!("{finder}.dataset.finder"));
    page.cdp.click(&format!("{finder}.querySelector('input')"));
    page.cdp.keys(words);
    let entries = found(desk, kind.as_str().expect("a finder's kind"), words);
    page.cdp.until(&format!(
        "{finder}.querySelectorAll('[role=option]').length === {}",
        entries.len()
    ));
    let (ids, marked) = listed(page, finder);
    assert_eq!(ids, json!(entries), "{words:?}");
    assert_eq!(marked, json!([entries[0]]), "the first entry is marked");
    let at = entries
        .iter()
        .position(|entry| entry == id)
        .unwrap_or_else(|| panic!("{words:?} lists no {id}: {entries:?}"));
    for _ in 0..at {
        page.cdp.press("ArrowDown");
    }
    assert_eq!(
        listed(page, finder).1,
        json!([id]),
        "the arrows move the mark"
    );
    page.cdp.keys("\r");
}

/// The stat filters in a browser. Words typed in the finder list the
/// entries the program answers; an arrow and Enter add the stat, its
/// group drawn in the section, open, and its `min` focused; a number
/// typed there draws the rows the window answers. A Count group added by
/// its control takes a stat from its own finder and a `min` of its own.
/// The page reloaded shows the same groups, stats and texts, and a stat
/// removed takes its line and no other.
#[test]
fn a_stat_is_picked_by_the_finder_bounded_grouped_and_kept_through_a_reload() {
    let (_scratch, desk, mut page) = opened("stats", &harness::PC_STANDARD, 1000, 700);
    let input = |name: &str| format!("document.querySelector('[data-input=\"{name}\"]')");
    let focused = |page: &mut Page| {
        page.cdp
            .eval("document.activeElement.dataset.input ?? null")
    };
    let opened_at = address(&mut page);

    // closed, the section is its heading alone
    assert_eq!(
        page.cdp.eval(&format!("{LONE_FINDER} === null")),
        json!(true)
    );
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));

    // a stat picked into no group: an And group holds it
    pick(&mut page, &desk, LONE_FINDER, "maximum life", LIFE);
    page.cdp.until(&format!("{} !== null", input("2.min")));
    assert_eq!(
        focused(&mut page),
        json!("2.min"),
        "the picked stat's first input is focused"
    );
    assert_eq!(
        page.cdp.eval(&format!(
            "[{STATS}.getAttribute('aria-expanded'), {LONE_FINDER}.hidden, \
              {LONE_FINDER}.querySelector('input').value, \
              {LONE_FINDER}.querySelectorAll('[role=option]').length]"
        )),
        json!(["true", true, "", 0]),
        "the section is open, and the finder that made the group is emptied and gone"
    );
    // a digit typed and answered, then another: the box typed in is the
    // one built with its line, through every answer that draws the line
    let lined = |text: &str| {
        desk.ask(&json!({ "address": opened_at, "acts": [
            on(json!({ "heading": { "group": "stats" } })), on(json!({ "stat": { "id": LIFE } })),
            on(json!({ "edit": { "input": "2.min", "text": text } }))] }))
    };
    let line = "document.querySelector('.line.stat[data-key=\"2\"]')";
    page.cdp.eval(&format!("window.lineBuilt = {line}; true"));
    page.cdp.keys("7");
    page.cdp.until(&format!(
        "document.getElementById('query').textContent === {}",
        lined("7")["body"]["drawn"]["query"]
    ));
    assert_eq!(
        page.cdp.eval(&format!(
            "[window.lineBuilt === {line}, document.activeElement.dataset.input ?? null]"
        )),
        json!([true, "2.min"]),
        "an answer rebuilt the line typed in, or took its focus"
    );
    page.cdp.keys("0");
    let bounded = lined("70");
    let query = bounded["body"]["drawn"]["query"].clone();
    assert!(
        query.as_str().is_some_and(|query| !query.is_empty()),
        "{bounded}"
    );
    page.cdp.until(&format!(
        "document.getElementById('query').textContent === {query}"
    ));
    assert_eq!(address(&mut page), bounded["address"]);
    shows_the_answer(&mut page, &desk, "a stat bounded");

    // a Count group, added by the choice after the groups, which shows
    // its prompt again
    page.cdp
        .eval("document.querySelector('.stats .adder').focus(); true");
    page.cdp.type_ahead('c');
    let count = "document.querySelector('.stat-group[data-key=\"3\"]')";
    page.cdp.until(&format!("{count} !== null"));
    assert_eq!(
        page.cdp.eval(&format!(
            "[{count}.querySelector('.kind').value, document.querySelector('.stats .adder').selectedIndex]"
        )),
        json!(["count", 0])
    );
    // it takes a stat from its own finder, and a `min` of its own
    pick(
        &mut page,
        &desk,
        &format!("{count}.querySelector('.finder')"),
        "fire res",
        FIRE,
    );
    page.cdp.until(&format!("{} !== null", input("4.min")));
    assert_eq!(focused(&mut page), json!("4.min"));
    page.cdp.keys("30");
    page.cdp.click(&input("3.min"));
    page.cdp.keys("1");
    let counted = desk.ask(&json!({ "address": bounded["address"], "acts": [
        on(json!({ "group": { "kind": "count" } })), on(json!({ "stat": { "id": FIRE, "group": "3" } })),
        on(json!({ "edit": { "input": "4.min", "text": "30" } })),
        on(json!({ "edit": { "input": "3.min", "text": "1" } }))] }));
    let query = counted["body"]["drawn"]["query"].clone();
    assert_ne!(query, bounded["body"]["drawn"]["query"], "{counted}");
    page.cdp.until(&format!(
        "document.getElementById('query').textContent === {query}"
    ));
    let before = address(&mut page);
    assert_eq!(json!(before), counted["address"]);
    let section = section_drawn(&mut page);
    assert_eq!(section, json!(section_answered(&desk, &before)));
    assert_eq!(
        section,
        json!([
            { "key": "1", "kind": "and", "inputs": [], "lines": [
                { "key": "2", "label": "+# to maximum Life", "inputs": [["2.min", "70"], ["2.max", ""]] }] },
            { "key": "3", "kind": "count", "inputs": [["3.min", "1"], ["3.max", ""]], "lines": [
                { "key": "4", "label": "+#% to Fire Resistance", "inputs": [["4.min", "30"], ["4.max", ""]] }] },
        ])
    );
    shows_the_answer(&mut page, &desk, "two groups");

    // the page reloaded shows the same groups, stats and texts
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp.until(&format!("{} !== null", input("4.min")));
    assert_eq!(address(&mut page), before);
    assert_eq!(section_drawn(&mut page), section);
    assert_eq!(focused(&mut page), Value::Null, "a reload moves no focus");

    // a group's kind chosen: a count's own bounds go with it
    page.cdp
        .eval(&format!("{count}.querySelector('.kind').focus(); true"));
    page.cdp.type_ahead('n');
    page.cdp.until(&format!("{} === null", input("3.min")));
    assert_eq!(section_drawn(&mut page)[1]["kind"], "not");

    // a stat removed takes its line and no other
    page.cdp
        .click("document.querySelector('.line.stat[data-key=\"2\"] .remove')");
    page.cdp.until(&format!("{} === null", input("2.min")));
    let after = address(&mut page);
    let left = section_drawn(&mut page);
    assert_eq!(left, json!(section_answered(&desk, &after)));
    assert_eq!(
        left,
        json!([
            { "key": "1", "kind": "and", "inputs": [], "lines": [] },
            { "key": "3", "kind": "not", "inputs": [], "lines": [
                { "key": "4", "label": "+#% to Fire Resistance", "inputs": [["4.min", "30"], ["4.max", ""]] }] },
        ])
    );
    // and a group removed, its stat with it
    page.cdp
        .click("document.querySelector('.stat-group[data-key=\"3\"] .stat-head .remove')");
    page.cdp.until(&format!("{} === null", input("4.min")));
    assert_eq!(section_drawn(&mut page).as_array().map(Vec::len), Some(1));
    page.cdp
        .until("document.getElementById('query').textContent === ''");
    shows_the_answer(&mut page, &desk, "the stats removed");
}

/// A finder low in the form: its list is brought wholly into the pane as
/// it opens, and the box stays in view over it.
#[test]
fn a_finders_list_is_in_view_as_it_opens() {
    let (_scratch, desk, mut page) = opened("finder-view", &harness::PC_STANDARD, 1000, 600);
    page.cdp.click(STATS);
    page.cdp.until(&format!(
        "{LONE_FINDER} !== null && {LONE_FINDER}.getClientRects().length > 0"
    ));
    page.cdp
        .click(&format!("{LONE_FINDER}.querySelector('input')"));
    page.cdp.keys("maximum life");
    let entries = found(&desk, "stat", "maximum life");
    page.cdp.until(&format!(
        "{LONE_FINDER}.querySelectorAll('[role=option]').length === {}",
        entries.len()
    ));
    let stands = page.cdp.eval(&format!(
        "(() => {{ const pane = document.getElementById('form-pane').getBoundingClientRect(); \
           const list = {LONE_FINDER}.querySelector('[role=listbox]').getBoundingClientRect(); \
           const box = {LONE_FINDER}.querySelector('input').getBoundingClientRect(); \
           return [list.height > 100, list.bottom <= pane.bottom, box.top >= pane.top]; }})()"
    ));
    assert_eq!(stands, json!([true, true, true]));
}

/// The finder a column is added by, after the list's heads.
const COLUMNS: &str = "document.querySelector('#heads > .finder')";

/// The list's heads as the page draws them: each column's key, its words
/// and the id its control that removes it sends, where it has one.
fn heads_drawn(page: &mut Page) -> Value {
    page.cdp.eval(
        "Array.from(document.querySelectorAll('#heads > .head'), (h) => [h.dataset.column, \
           h.querySelector('.words').textContent + (h.querySelector('.arrow')?.textContent ?? ''), \
           h.querySelector('.remove')?.dataset.column ?? null])",
    )
}

/// The heads `POST /ask` answers for `address`, as [`heads_drawn`] reads
/// them off the page.
fn heads_answered(desk: &Desktop, address: &str) -> Value {
    let document = desk.ask(&json!({ "address": address }));
    let columns = document["body"]["drawn"]["list"]["columns"]
        .as_array()
        .expect("the columns")
        .iter()
        .map(|c| {
            let mark = match c["ordered"].as_str() {
                Some("asc") => "\u{25b2}",
                Some("desc") => "\u{25bc}",
                _ => "",
            };
            json!([
                c["name"],
                format!("{}{mark}", c["head"].as_str().unwrap()),
                c["added"]
            ])
        })
        .collect();
    Value::Array(columns)
}

/// A column in a browser. Words typed in the heads' finder list the
/// entries the program answers; Enter adds the column, headed as the
/// document heads it and drawn with its cells in the rows in view; the
/// page reloaded shows it; its control that removes it takes it and no
/// other column. With two stretches each scrolled into view (the seeded
/// rings' tab at the top, the long tab in the middle), a column added and
/// then removed, the first stretch scrolled back to shows the answer's
/// cells each time.
#[test]
fn a_column_is_added_by_the_heads_finder_kept_through_a_reload_and_removed_by_its_control() {
    let (_scratch, desk, mut page) = opened("columns", &harness::PC_STANDARD, 1000, 600);
    // a filter in hand opens every tab: the rings' and the long one
    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=1");
    page.cdp
        .until("document.getElementById('query').textContent.includes('ilvl>=1')");
    let middle = format!("{LIST}.scrollTop = {LIST}.scrollHeight / 2; true");
    let top = format!("{LIST}.scrollTop = 0; true");
    let both = |page: &mut Page, at: &str| {
        page.cdp.eval(&middle);
        shows_the_answer(page, &desk, &format!("{at}, the long tab"));
        page.cdp.eval(&top);
        shows_the_answer(page, &desk, &format!("{at}, the rings' tab"))
    };
    let view = both(&mut page, "before");
    let rings: Vec<&Value> = view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["id"] == "r1")
        .collect();
    assert_eq!(rings.len(), 1, "the ring is in view at the top: {view}");
    let before = heads_drawn(&mut page);
    assert_eq!(before, heads_answered(&desk, &address(&mut page)));

    // picked in the middle of the long tab, the first stretch held
    page.cdp.eval(&middle);
    shows_the_answer(&mut page, &desk, "the long tab");
    pick(&mut page, &desk, COLUMNS, "to maximum life", LIFE);
    page.cdp.until(&format!(
        "document.querySelector('#heads > .head .remove[data-column=\"{LIFE}\"]') !== null"
    ));
    assert_eq!(
        page.cdp.eval(&format!(
            "[{COLUMNS}.querySelector('input').value, {COLUMNS}.querySelectorAll('[role=option]').length, \
              document.activeElement === {COLUMNS}.querySelector('input')]"
        )),
        json!(["", 0, false]),
        "the finder is emptied and lets go of the keys"
    );
    let added = heads_drawn(&mut page);
    assert_eq!(added, heads_answered(&desk, &address(&mut page)));
    let mut expected = before.as_array().unwrap().clone();
    expected.push(json!([added[3][0], "+# to maximum Life", LIFE]));
    assert_eq!(added, Value::Array(expected), "after the query's");
    assert_eq!(
        stands_on_one_line(&mut page, "a column added")
            .as_array()
            .map(Vec::len),
        Some(4)
    );
    shows_the_answer(&mut page, &desk, "added, the long tab");
    page.cdp.eval(&top);
    let view = shows_the_answer(&mut page, &desk, "added, the rings' tab");
    let ring = view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "r1")
        .unwrap();
    assert_eq!(
        ring["cells"][3],
        seeded::DOOM_LOOP_LIFE.to_string(),
        "{view}"
    );

    // the page reloaded shows it
    let kept = address(&mut page);
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp.until(&format!(
        "document.querySelector('#heads > .head .remove[data-column=\"{LIFE}\"]') !== null"
    ));
    assert_eq!(address(&mut page), kept);
    assert_eq!(heads_drawn(&mut page), added);
    both(&mut page, "reloaded");

    // its control removes it and no other column, from the middle
    page.cdp.eval(&middle);
    shows_the_answer(&mut page, &desk, "the long tab again");
    page.cdp.click(&format!(
        "document.querySelector('#heads .remove[data-column=\"{LIFE}\"]')"
    ));
    page.cdp.until(&format!(
        "document.querySelector('#heads .remove[data-column=\"{LIFE}\"]') === null"
    ));
    assert_eq!(heads_drawn(&mut page), before);
    both(&mut page, "removed");
}

/// A finder with its replies held (`Cdp::hold`). A later ask's entries
/// stand though the earlier ask is let go last. Escape empties the box
/// and its list, over an ask in flight too, whose reply then fills
/// nothing. Enter on an entry that cannot be picked adds nothing: the
/// entry says why, and the next act the page sends is answered an
/// address that holds no stat.
#[test]
fn a_finders_later_ask_stands_escape_empties_it_and_an_entry_that_cannot_be_picked_adds_nothing() {
    let (_scratch, desk, mut page) = opened_holding("finder", &harness::PC_STANDARD, 1000, 700);
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    let state = format!(
        "[{LONE_FINDER}.querySelector('input').value, \
          {LONE_FINDER}.querySelectorAll('[role=option]').length, \
          {LONE_FINDER}.querySelector('[role=listbox]').getAttribute('aria-busy')]"
    );
    let words_of = |held: &Value| -> Value {
        let sent: Value =
            serde_json::from_str(held["params"]["request"]["postData"].as_str().unwrap()).unwrap();
        assert_eq!(sent["finder"], "stat", "{sent}");
        sent["words"].clone()
    };
    // every reply of the route answered before now has been read by the
    // page: one more ask of it, the page's own, answered
    let settled = |page: &mut Page| {
        page.cdp.hold_no_more();
        page.cdp.eval(
            "fetch('find', { method: 'POST', headers: { 'Content-Type': 'application/json' }, \
               body: JSON.stringify({ finder: 'stat', words: 'zz' }) }).then((r) => r.text()).then(() => true)",
        );
    };

    // one letter asks nothing; two ask, and a third asks again
    page.cdp
        .click(&format!("{LONE_FINDER}.querySelector('input')"));
    page.cdp.hold("*/find");
    page.cdp.keys("li");
    let earlier = page.cdp.held();
    assert_eq!(words_of(&earlier), "li");
    page.cdp.keys("f");
    let later = page.cdp.held();
    assert_eq!(words_of(&later), "lif");
    assert_eq!(
        page.cdp.eval(&state),
        json!(["lif", 0, "true"]),
        "busy while it asks"
    );
    // the later ask answered, then the earlier let go
    page.cdp.let_go(&later);
    let lif = found(&desk, "stat", "lif");
    assert_eq!(listed(&mut page, LONE_FINDER).0, json!(lif));
    page.cdp.let_go(&earlier);
    settled(&mut page);
    assert_eq!(
        listed(&mut page, LONE_FINDER).0,
        json!(lif),
        "the earlier ask's entries took the later's place"
    );
    assert_ne!(
        lif,
        found(&desk, "stat", "li"),
        "the two asks list the same"
    );

    // Escape empties the box and its list
    page.cdp.press("Escape");
    assert_eq!(page.cdp.eval(&state), json!(["", 0, null]));
    // and over an ask in flight, whose reply then fills nothing
    page.cdp.hold("*/find");
    page.cdp.keys("li");
    let flying = page.cdp.held();
    page.cdp.press("Escape");
    assert_eq!(page.cdp.eval(&state), json!(["", 0, null]));
    page.cdp.let_go(&flying);
    settled(&mut page);
    assert_eq!(
        page.cdp.eval(&state),
        json!(["", 0, null]),
        "a reply after Escape filled the finder"
    );

    // an entry that cannot be picked says why, and Enter on it adds
    // nothing
    let words = "contain the sacred grove";
    let unrun = desk.find(&json!({ "finder": "stat", "words": words }));
    assert!(unrun["entries"][0]["why"].is_string(), "{unrun}");
    page.cdp.keys(words);
    let (_, marked) = listed(&mut page, LONE_FINDER);
    assert_eq!(marked, json!([unrun["entries"][0]["id"]]));
    assert_eq!(
        page.cdp.eval(&format!(
            "(() => {{ const marked = {LONE_FINDER}.querySelector('[aria-selected=true]'); \
               return [marked.getAttribute('aria-disabled'), marked.querySelector('.why').textContent]; }})()"
        )),
        json!(["true", unrun["entries"][0]["why"]])
    );
    page.cdp.keys("\r");
    // the next act's answer carries every act before it: a name typed
    page.cdp.click(NAME);
    page.cdp.keys("bulk 0007");
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk 0007')");
    assert_eq!(
        page.cdp
            .eval("document.querySelectorAll('.stat-group').length"),
        json!(0)
    );
    assert!(
        !address(&mut page).contains("\"stats\":["),
        "{}",
        address(&mut page)
    );
}

/// A page that says something went wrong fails its test as the test
/// ends, whatever the test asserted (the harness's closing check): here
/// the page throws from a timer, and the test's own lines all pass. The
/// test waits until the timer has run, so the exception is thrown before
/// the test ends, and it must fail with that exception's own words. So a
/// fault the page survives is a failure, with what the page said, and
/// never a pass.
#[test]
#[should_panic(expected = "the page threw: Error: thrown for the check")]
fn a_page_that_threw_fails_its_test_as_the_test_ends() {
    let (_scratch, _desk, mut page) = opened("threw", &harness::PC_STANDARD, 1000, 600);
    page.cdp.eval(
        "setTimeout(() => { window.thrownForTheCheck = true; \
           throw new Error('thrown for the check'); }, 0); true",
    );
    page.cdp.until("window.thrownForTheCheck === true");
}

/// A page one of whose files does not load says so and how to go on,
/// whichever file it is, the stylesheet too; one that loaded whole shows no
/// such words, and a reload after the failure is that page again.
#[test]
fn a_page_whose_file_does_not_load_says_so_whichever_file_it_is() {
    const SAYS: &str = "(() => { const words = document.getElementById('unloaded'); \
         const style = getComputedStyle(words); \
         return style.display !== 'none' && style.visibility === 'visible' \
             && words.textContent.includes('Reload'); })()";
    let (_scratch, desk, mut page) =
        opened_holding("unloadedwords", &harness::PC_STANDARD, 1000, 600);
    // a script missing leaves the others naming what it would have made
    page.expects_wrong("is not defined");
    page.expects_wrong("net::ERR_CONNECTION_RESET");
    for file in [
        "page.css",
        "draw.js",
        "ask.js",
        "find.js",
        "listen.js",
        "update.js",
    ] {
        page.cdp.until(
            "document.readyState === 'complete' \
             && getComputedStyle(document.getElementById('unloaded')).display === 'none'",
        );
        page.cdp.hold(&format!("*/assets/{file}"));
        page.cdp
            .eval("setTimeout(() => location.reload(), 0); true");
        let held = page.cdp.held();
        page.cdp.hold_no_more();
        page.cdp.fail(&held, "ConnectionReset");
        page.cdp.until(SAYS);
        // by way of another page: the address differs from the one shown by
        // its fragment alone, which would load nothing
        leave(&mut page);
        page.navigate(&desk.url);
    }
    page.cdp
        .until("document.getElementById('league').options.length > 0");
    leave(&mut page);
}

/// A page that cannot load one of its own assets ends the wait it stands
/// in at once, naming the asset, the browser's words and the wait, where
/// the wait would stand until the runner ends the test. In each case the
/// program is stopped and the page asks for its own script again, so the
/// request gets no answer and the condition waited for never holds; the
/// cases are the ways the browser's word can reach the test: read by the
/// wait itself, read by a hold while it reads what came before it, and
/// heard for a URL whose earlier request the test failed on purpose,
/// which excuses that one request and no later one.
#[test]
fn a_page_that_cannot_load_its_own_asset_ends_its_wait_at_once_naming_it() {
    const WAIT: &str = "in the page to hold `window.listenedAgain === true`";
    let cases: [(&str, &str, fn()); 3] = [
        ("read by the wait", WAIT, || {
            let (_scratch, mut desk, mut page) =
                opened("unloaded", &harness::PC_STANDARD, 1000, 600);
            stop(&mut desk, &mut page);
            listen_again(&mut page, "read by the wait");
            page.cdp.until("window.listenedAgain === true");
        }),
        (
            "read by a hold",
            "so the wait for what the page sent before the hold of `*/never`",
            || {
                let (_scratch, mut desk, mut page) =
                    opened_holding("unloadedheld", &harness::PC_STANDARD, 1000, 600);
                stop(&mut desk, &mut page);
                page.cdp.hold("*listen.js?read%20by%20a%20hold");
                listen_again(&mut page, "read by a hold");
                let held = page.cdp.held();
                page.cdp.hold_no_more();
                page.cdp.let_go(&held);
                // the page has met the failure, and the browser's word of it
                // waits unread on the page's socket for the hold to read
                page.look().until("window.listenedAgain === false");
                page.cdp.hold("*/never");
                page.cdp.until("window.listenedAgain === true");
            },
        ),
        ("after one failed on purpose", WAIT, || {
            let (_scratch, mut desk, mut page) =
                opened_holding("unloadedfailed", &harness::PC_STANDARD, 1000, 600);
            page.cdp
                .hold("*listen.js?after%20one%20failed%20on%20purpose");
            listen_again(&mut page, "after one failed on purpose");
            let held = page.cdp.held();
            page.cdp.fail(&held, "ConnectionReset");
            page.cdp.hold_no_more();
            page.cdp.until("window.listenedAgain === false");
            stop(&mut desk, &mut page);
            listen_again(&mut page, "after one failed on purpose");
            page.cdp.until("window.listenedAgain === true");
        }),
    ];
    for (case, wait, run) in cases {
        let said = std::panic::catch_unwind(run).expect_err(&format!(
            "{case}: the wait stood where it should have ended"
        ));
        let said = said
            .downcast_ref::<String>()
            .unwrap_or_else(|| panic!("{case}: the failure's words"));
        let query = case.replace(' ', "%20");
        assert!(
            said.contains(&format!(
                "/assets/listen.js?{query} (Failed to load resource: net::ERR_CONNECTION_REFUSED); \
                 so the wait for"
            )),
            "{case}: {said}"
        );
        assert!(said.contains(wait), "{case}: {said}");
    }
}

/// The program stopped, so a request of its page gets no answer. The page
/// asks nothing of itself from before the stop, and what it was asking is
/// dropped: its timer's next reading would be the request that failed, in
/// place of the one the test makes.
fn stop(desk: &mut Desktop, page: &mut Page) {
    page.cdp
        .eval("window.fetch = () => new Promise(() => {}); window.stop(); true");
    desk.proc.0.kill().expect("stopping the program");
    desk.proc.0.wait().expect("reaping the program");
}

/// The page asks for its own script again, under `query`: the page holds
/// `window.listenedAgain` true once it loads, false once it fails.
fn listen_again(page: &mut Page, query: &str) {
    page.cdp.eval(&format!(
        "document.head.append(Object.assign(document.createElement('script'), \
           {{ src: 'assets/listen.js?' + encodeURIComponent({}), \
             onload: () => {{ window.listenedAgain = true; }}, \
             onerror: () => {{ window.listenedAgain = false; }} }})); true",
        json!(query)
    ));
}

/// A hold is in effect when a test is given it (`Cdp::hold`): an ask the
/// page sends at once after the hold is asked for, with nothing between,
/// is held and goes nowhere until it is let go. A hold switched on under
/// a loaded page takes effect a moment after its reply, and an ask sent
/// in that gap is answered unheld (the harness's module doc). The gap
/// does not open on every machine, so this test holds the order's
/// result; that the gap cannot open is the harness's construction, which
/// the two refusals below pin.
#[test]
fn an_ask_sent_at_once_after_a_hold_is_asked_for_is_held() {
    let (_scratch, _desk, mut page) = opened_holding("held", &harness::PC_STANDARD, 1000, 600);
    let answered = "window.answeredUnheld";
    page.cdp.hold("*/ask");
    page.cdp.eval(&format!(
        "{answered} = false; \
         fetch('ask', {{ method: 'POST', headers: {{ 'Content-Type': 'application/json' }}, \
           body: JSON.stringify({{ address: '', acts: [], rows: {{ at: {{ row: 0 }}, count: 1 }} }}) }}) \
           .then(() => {{ {answered} = true; }}); true"
    ));
    let (held, acts) = held_ask(&mut page);
    assert_eq!(acts, json!([]));
    // held, it is not answered, however long the page is left
    assert_eq!(
        page.cdp.eval(&format!(
            "new Promise((done) => setTimeout(() => done({answered}), 150))"
        )),
        json!(false)
    );
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.cdp.until(&format!("{answered} === true"));
}

/// A hold cannot be asked of a page that was not opened to hold: it is
/// refused with what to do, never given unproven.
#[test]
#[should_panic(expected = "a hold is asked of a page that was not opened to hold")]
fn a_hold_asked_of_a_page_not_opened_to_hold_is_refused() {
    let (_scratch, _desk, mut page) = opened("unheld", &harness::PC_STANDARD, 1000, 600);
    page.cdp.hold("*/ask");
}

/// And there is no second way to hold: the protocol's own `Fetch`
/// methods are refused of a test.
#[test]
#[should_panic(expected = "a test holds a request through `Cdp::hold`")]
fn a_test_cannot_switch_the_interception_on_itself() {
    let (_scratch, _desk, mut page) = opened("direct", &harness::PC_STANDARD, 1000, 600);
    page.cdp.call(
        "Fetch.enable",
        json!({ "patterns": [{ "urlPattern": "*/ask" }] }),
    );
}

/// The tab of the search `key`, drawn.
fn tab(key: &str) -> String {
    format!("document.querySelector('#searches .search[data-search=\"{key}\"]')")
}

/// The control after the tabs that adds a search.
const ADDS: &str = "document.getElementById('adds')";

/// The tabs as the page draws them: each search's key and name, the one
/// shown marked `*`, and the count it says.
fn tabs_drawn(page: &mut Page) -> Value {
    page.cdp.eval(
        "Array.from(document.querySelectorAll('#searches .search'), (t) => \
           `${t.dataset.search}${t.classList.contains('shown') ? '*' : ''} \
${t.querySelector('.name').textContent}${t.querySelector('.count').hidden ? '' : ' ' + t.querySelector('.count').textContent}`)",
    )
}

/// The tabs `POST /ask` answers for `address`, as [`tabs_drawn`] reads
/// them off the page.
fn tabs_answered(desk: &Desktop, address: &str) -> Value {
    let document = desk.ask(&json!({ "address": address }));
    let items = &document["body"]["drawn"]["items"];
    document["searches"]
        .as_array()
        .expect("the searches")
        .iter()
        .map(|tab| {
            let shown = tab["shown"] == json!(true);
            let count = if shown && items.is_u64() {
                format!(" [{items}]")
            } else {
                String::new()
            };
            json!(format!(
                "{}{} {}{count}",
                tab["key"].as_str().unwrap(),
                if shown { "*" } else { "" },
                tab["name"].as_str().unwrap()
            ))
        })
        .collect()
}

/// The page once the search `key` is shown and its document drawn: the
/// address the page holds says it, and so do its tabs.
fn shown(page: &mut Page, desk: &Desktop, key: &str) {
    page.cdp.until(&format!(
        "{} !== null && {}.classList.contains('shown')",
        tab(key),
        tab(key)
    ));
    let address = address(page);
    assert_eq!(tabs_drawn(page), tabs_answered(desk, &address), "{key}");
}

/// The searches in a browser. A search added by its control is shown,
/// and a name typed in its form draws its own rows; each tab clicked
/// shows its own search's form and the rows the window answers. A name
/// is changed by a double click and Enter, or by leaving the box, and
/// left as it was by Escape; a double click on a tab not shown shows it
/// as well, its two clicks being clicks. The page reloaded shows the
/// searches, the same one shown; a tab's control closes its search and
/// no other.
#[test]
fn searches_are_added_switched_named_and_closed_by_their_tabs_and_kept_through_a_reload() {
    let (_scratch, desk, mut page) = opened("searches", &harness::PC_STANDARD, 1000, 600);
    shown(&mut page, &desk, "1");
    page.cdp.click(NAME);
    page.cdp.keys("bulk 11");
    page.cdp
        .until("document.getElementById('query').textContent.includes('bulk 11')");
    shows_the_answer(&mut page, &desk, "the first search");

    // added: shown, its form empty, and a name typed draws its rows
    page.cdp.click(ADDS);
    shown(&mut page, &desk, "2");
    page.cdp.until(&format!("{NAME}.value === ''"));
    page.cdp.click(NAME);
    page.cdp.keys("rune");
    page.cdp
        .until("document.getElementById('query').textContent.includes('rune')");
    shows_the_answer(&mut page, &desk, "the second search");

    // each tab shows its own search's form and rows
    page.cdp.click(&tab("1"));
    shown(&mut page, &desk, "1");
    page.cdp.until(&format!("{NAME}.value === 'bulk 11'"));
    shows_the_answer(&mut page, &desk, "the first search again");
    page.cdp.click(&tab("2"));
    shown(&mut page, &desk, "2");
    page.cdp.until(&format!("{NAME}.value === 'rune'"));
    shows_the_answer(&mut page, &desk, "the second search again");

    // named by a double click and Enter: the name typed replaces it
    let box_of = |key: &str| format!("{}.querySelector('.naming')", tab(key));
    let name_of = |key: &str| format!("{}.querySelector('.name')", tab(key));
    page.cdp.double_click(&name_of("2"));
    page.cdp.until(&format!(
        "{} !== null && document.activeElement === {}",
        box_of("2"),
        box_of("2")
    ));
    page.cdp.keys("Rings\r");
    page.cdp.until(&format!(
        "{} === null && {}.textContent === 'Rings'",
        box_of("2"),
        name_of("2")
    ));
    shown(&mut page, &desk, "2");
    // left by Escape: the name as it was, and no act that changes the
    // state sent
    let before = address(&mut page);
    page.cdp.double_click(&name_of("2"));
    page.cdp.until(&format!("{} !== null", box_of("2")));
    page.cdp.keys("Gone");
    page.cdp.press("Escape");
    page.cdp.until(&format!(
        "{} === null && !{}.hidden",
        box_of("2"),
        name_of("2")
    ));
    shown(&mut page, &desk, "2");
    assert_eq!(address(&mut page), before, "Escape names nothing");
    // a tab not shown named by leaving its box: its clicks show it
    page.cdp.double_click(&name_of("1"));
    page.cdp.until(&format!("{} !== null", box_of("1")));
    page.cdp.keys("Bulk");
    page.cdp.click(LIST);
    page.cdp.until(&format!(
        "{} === null && {}.textContent === 'Bulk'",
        box_of("1"),
        name_of("1")
    ));
    shown(&mut page, &desk, "1");

    // reloaded: both searches, the same one shown
    let kept = address(&mut page);
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    shown(&mut page, &desk, "1");
    assert_eq!(address(&mut page), kept);
    assert_eq!(
        tabs_drawn(&mut page),
        json!([format!("1* Bulk {}", page_count(&desk, &kept)), "2 Rings"])
    );
    page.cdp.until(&format!("{NAME}.value === 'bulk 11'"));
    shows_the_answer(&mut page, &desk, "reloaded");

    // a tab's control closes its search and no other
    page.cdp
        .click(&format!("{}.querySelector('.close')", tab("2")));
    page.cdp.until(&format!("{} === null", tab("2")));
    shown(&mut page, &desk, "1");
    assert_eq!(tabs_drawn(&mut page).as_array().map(Vec::len), Some(1));
    assert_eq!(page.cdp.eval(&format!("{NAME}.value")), json!("bulk 11"));
    shows_the_answer(&mut page, &desk, "the second closed");

    // more tabs than the bar is wide, one named with an unbroken name:
    // every tab, its close and the add control stand where a pointer
    // reaches them, at this width and at a narrow one. Each added once
    // the last is drawn: the control moves as tabs come
    for key in 3..=13 {
        page.cdp.click(ADDS);
        shown(&mut page, &desk, &key.to_string());
    }
    page.cdp.double_click(&name_of("13"));
    page.cdp.until(&format!("{} !== null", box_of("13")));
    page.cdp.keys(&format!("{}\r", "W".repeat(200)));
    page.cdp.until(&format!(
        "{}.textContent === '{}'",
        name_of("13"),
        "W".repeat(200)
    ));
    shown(&mut page, &desk, "13");
    for (width, height) in [(1000, 600), (400, 500)] {
        size(&mut page, width, height);
        let reach = tabs_in_reach(&mut page);
        assert_eq!(
            reach["held"],
            json!({ "missed": [], "bar": [0, 0], "document": [0, 0], "wider": false, "taller": false }),
            "{width}×{height}: {reach}"
        );
    }
    size(&mut page, 1000, 600);
    // the last tab's close and the add control, reached, work
    page.cdp
        .click(&format!("{}.querySelector('.close')", tab("13")));
    page.cdp.until(&format!("{} === null", tab("13")));
    shown(&mut page, &desk, "12");
    page.cdp.click(ADDS);
    shown(&mut page, &desk, "14");

    // sixty searches of long names, in a small window: the strip holds
    // three lines and the wheel over it scrolls it, bringing every tab
    // to the pointer, and the panes keep the height the bar leaves them
    let mut acts = vec![json!("add_search"); 48];
    acts.extend((1..=64).map(|key| {
        json!({ "name_search": { "search": key.to_string(), "name": format!("{key} {}", "W".repeat(200)) } })
    }));
    let many = desk.ask(&json!({ "address": address(&mut page), "acts": acts }));
    assert_eq!(many["searches"].as_array().map(Vec::len), Some(60));
    size(&mut page, 800, 500);
    page.cdp.eval(&format!(
        "location.hash = encodeURIComponent({}); true",
        many["address"]
    ));
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp
        .until("document.querySelectorAll('#searches .search').length === 60");
    let reach = tabs_in_reach(&mut page);
    assert_eq!(
        reach,
        json!({ "held": { "missed": [], "bar": [0, 0], "document": [0, 0], "wider": false, "taller": false },
                "scrolls": true, "moved": true }),
        "sixty searches: the wheel over the strip moves it and brings every tab to the pointer"
    );
    assert!(
        page.cdp
            .eval("document.querySelector('main').offsetHeight >= 500 - 3 * 30 - 60")
            == json!(true),
        "the panes gave way to the tabs"
    );
}

/// The strip of tabs.
const STRIP: &str = "document.getElementById('searches')";

/// Whether every tab, its close and the add control stand where a
/// pointer reaches them, the strip scrolled only as a user scrolls it:
/// the wheel turned over the strip, up to its top and then down a step
/// at a time until it moves no more. At each place the strip stands,
/// a control is reached where its middle lies in the strip's box and
/// the element under it is it or within it. No scroll is set and
/// nothing is scrolled into view. Beside that: whether the wheel moved
/// the strip, whether the bar or the document scrolled, whether the
/// strip is wider than its box or taller than three lines of tabs, and
/// whether it is taller inside than its box.
fn tabs_in_reach(page: &mut Page) -> Value {
    // where the strip stands once the wheel's scroll has come to rest,
    // and the controls a pointer reaches there
    let settled = |page: &mut Page| {
        page.cdp.eval(&format!(
            "new Promise((done) => {{ const strip = {STRIP}; let last = -1, still = 0; \
               const look = () => {{ if (strip.scrollTop === last) still += 1; else {{ still = 0; last = strip.scrollTop; }} \
                 if (still < 4) {{ requestAnimationFrame(look); return; }} \
                 const box = strip.getBoundingClientRect(); \
                 const targets = [...strip.querySelectorAll('.search')].flatMap((t) => \
                   [[t.dataset.search, t], ['close ' + t.dataset.search, t.querySelector('.close')]]) \
                   .concat([['add', document.getElementById('adds')]]); \
                 const reached = targets.filter(([, el]) => {{ const r = el.getBoundingClientRect(); \
                   const x = r.x + r.width / 2, y = r.y + r.height / 2; \
                   const inside = el.id === 'adds' || (x >= box.left && x <= box.right && y >= box.top && y <= box.bottom); \
                   const hit = document.elementFromPoint(x, y); \
                   return r.width > 0 && inside && hit !== null && (hit === el || el.contains(hit)); }}) \
                   .map(([key]) => key); \
                 done({{ top: strip.scrollTop, reached, all: targets.map(([key]) => key) }}); }}; \
               look(); }})"
        ))
    };
    page.cdp.wheel(STRIP, -100_000.0);
    let mut at = settled(page);
    let first = at["top"].clone();
    let mut reached = std::collections::BTreeSet::new();
    let mut tops = vec![first.clone()];
    loop {
        reached.extend(
            at["reached"]
                .as_array()
                .unwrap()
                .iter()
                .map(|key| key.as_str().unwrap().to_string()),
        );
        page.cdp.wheel(STRIP, 40.0);
        let next = settled(page);
        if next["top"] == at["top"] || tops.len() > 200 {
            break;
        }
        tops.push(next["top"].clone());
        at = next;
    }
    let missed: Vec<&Value> = at["all"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|key| !reached.contains(key.as_str().unwrap()))
        .collect();
    let held = page.cdp.eval(&format!(
        "(() => {{ const strip = {STRIP}; const bar = document.getElementById('bar'); \
           const doc = document.scrollingElement; const line = strip.querySelector('.search').offsetHeight; \
           return {{ bar: [bar.scrollLeft, bar.scrollTop], document: [doc.scrollLeft, doc.scrollTop], \
             wider: strip.scrollWidth > strip.clientWidth, taller: strip.clientHeight > 3 * line + 2 * 2 + 1, \
             scrolls: strip.scrollHeight > strip.clientHeight }}; }})()"
    ));
    json!({
        "held": { "missed": missed, "bar": held["bar"], "document": held["document"],
                  "wider": held["wider"], "taller": held["taller"] },
        "scrolls": held["scrolls"],
        "moved": tops.len() > 1,
    })
}

/// The count the shown tab says for `address`, as drawn.
fn page_count(desk: &Desktop, address: &str) -> String {
    let document = desk.ask(&json!({ "address": address }));
    format!("[{}]", document["body"]["drawn"]["items"])
}

/// What a page holds is one search's. Two searches whose stat lines
/// carry the same keys and other stats each show their own stats'
/// texts; two with one list, one having added a column its query
/// compares, each show their own heads' controls; and a search whose
/// form is refused, switched to from one with rows and a card, shows no
/// row and no card of the other.
#[test]
fn a_switch_of_search_lets_go_all_the_page_held_of_the_one_before() {
    let (_scratch, desk, mut page) = opened("switch", &harness::PC_STANDARD, 1000, 700);
    let input = |name: &str| format!("document.querySelector('[data-input=\"{name}\"]')");
    let section = |page: &mut Page, at: &str| {
        let address = address(page);
        assert_eq!(
            section_drawn(page),
            section_answered(&desk, &address),
            "{at}"
        );
    };
    let heads = |page: &mut Page, at: &str| {
        let address = address(page);
        assert_eq!(heads_drawn(page), heads_answered(&desk, &address), "{at}");
    };

    // the first search: life at the stat line keyed 2, and its query
    // compares the item level, a column added for it
    page.cdp.click(STATS);
    page.cdp.until(&format!("{LONE_FINDER} !== null"));
    pick(&mut page, &desk, LONE_FINDER, "maximum life", LIFE);
    page.cdp.until(&format!("{} !== null", input("2.min")));
    page.cdp.keys("7");
    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=1");
    page.cdp
        .until("document.getElementById('query').textContent.includes('ilvl>=1')");
    pick(&mut page, &desk, COLUMNS, "item level", "misc_filters.ilvl");
    page.cdp.until(
        "document.querySelector('#heads > .head .remove[data-column=\"misc_filters.ilvl\"]') !== null",
    );
    section(&mut page, "the first search");
    heads(&mut page, "the first search");

    // the second: fire at the same keys, the same query, no column added
    page.cdp.click(ADDS);
    shown(&mut page, &desk, "2");
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    pick(&mut page, &desk, LONE_FINDER, "fire resistance", FIRE);
    page.cdp.until(&format!("{} !== null", input("2.min")));
    page.cdp.keys("3");
    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=1");
    page.cdp
        .until("document.getElementById('query').textContent.includes('ilvl>=1')");
    section(&mut page, "the second search");
    heads(&mut page, "the second search");
    assert_eq!(
        page.cdp
            .eval("document.querySelectorAll('#heads .remove').length"),
        json!(0)
    );

    // each shown again: its own stats' texts and its own heads
    for key in ["1", "2", "1"] {
        page.cdp.click(&tab(key));
        shown(&mut page, &desk, key);
        let at = format!("search {key} shown again");
        section(&mut page, &at);
        heads(&mut page, &at);
    }

    // the first, with rows and a card; the second refused
    page.cdp.click(LIST);
    page.cdp.press("ArrowDown");
    page.cdp
        .until("document.querySelector('#card .name') !== null");
    page.cdp.click(&tab("2"));
    shown(&mut page, &desk, "2");
    page.cdp.click(QUERY);
    page.cdp.keys(" rarity=");
    page.cdp
        .until("document.getElementById('list-pane').classList.contains('refused')");
    page.cdp.click(&tab("1"));
    shown(&mut page, &desk, "1");
    page.cdp
        .until("document.querySelector('#card .name') !== null");
    shows_the_answer(&mut page, &desk, "the first search's rows");
    page.cdp.click(&tab("2"));
    shown(&mut page, &desk, "2");
    page.cdp
        .until("document.getElementById('list-pane').classList.contains('refused')");
    assert_eq!(
        page.cdp.eval(
            "[document.querySelectorAll('#body .row').length, \
              document.getElementById('card').children.length, \
              document.querySelectorAll('#heads > .head').length, \
              document.getElementById('counted').textContent]"
        ),
        json!([0, 0, 0, ""]),
        "the refused search shows nothing of the other's"
    );
}

/// Keys typed as a search is added stay in the search they were typed
/// in: the new search's query box never holds the old one's text, nor
/// the keys merged into it. With a text in the query box, the
/// control that adds a search is clicked and its ask held; keys typed in
/// the box meanwhile are an edit made on the first search, which the
/// window does not do once the new one is shown. The new search's box
/// is drawn empty and stays so, and the first search's text is as it
/// was, in the address and in its box once its tab is clicked.
#[test]
fn keys_typed_as_a_search_is_added_stay_out_of_the_new_search() {
    let (_scratch, desk, mut page) = opened_holding("added", &harness::PC_STANDARD, 1000, 600);
    shown(&mut page, &desk, "1");
    page.cdp.click(QUERY);
    page.cdp.keys("ilvl>=1");
    page.cdp
        .until("document.getElementById('query').textContent.includes('ilvl>=1')");

    page.cdp.hold("*/ask");
    page.cdp.click(ADDS);
    let (adding, sent) = held_ask(&mut page);
    assert_eq!(sent, json!(["add_search"]));
    page.cdp.click(QUERY);
    page.cdp.keys(" is:duplicated");
    // where in the first text the keys land is the click's place in the
    // box, which a font's width moves; the box's own text is what is held
    let typed_text = page.cdp.eval(&format!("{QUERY}.value"));
    let typed_str = typed_text.as_str().expect("the box's text");
    assert!(
        typed_str.contains(" is:duplicated") && typed_str.len() == "ilvl>=1 is:duplicated".len(),
        "typed while the add is held: {typed_str:?}"
    );
    page.cdp.let_go(&adding);
    let (typed, sent) = held_ask(&mut page);
    assert_eq!(
        sent,
        json!([on(
            json!({ "edit": { "input": "query", "text": typed_text } })
        )]),
        "the keys ride the next ask as an edit made on the first search"
    );
    assert_eq!(
        page.cdp.eval(&format!("{QUERY}.value")),
        json!(""),
        "the new search's box, drawn under the add's answer"
    );
    page.cdp.hold_no_more();
    page.cdp.let_go(&typed);
    shown(&mut page, &desk, "2");
    page.cdp
        .until("document.getElementById('query').textContent === ''");
    assert_eq!(page.cdp.eval(&format!("{QUERY}.value")), json!(""));
    let held: Value = serde_json::from_str(&address(&mut page)).unwrap();
    assert_eq!(held["searches"][0]["form"], json!({ "query": "ilvl>=1" }));
    assert_eq!(held["searches"][1], json!({ "key": 2, "name": "Search 2" }));

    page.cdp.click(&tab("1"));
    shown(&mut page, &desk, "1");
    page.cdp.until(&format!("{QUERY}.value === 'ilvl>=1'"));
}

/// A league chosen from the opening chooser draws the rows that fill the
/// list's view, with no scroll made, never a few rows and blank space
/// until the wheel moves it. The window opens on
/// the leagues to choose from, laid out By Item so the list is longer
/// than any view; the ask a click on a league sends is held: it asks for
/// more rows than the view then shows, and once it is answered every row
/// in view is drawn, with no other ask sent. At two sizes.
#[test]
fn a_league_chosen_from_the_chooser_draws_the_rows_that_fill_the_view() {
    for (width, height) in [(1280, 720), (1024, 768)] {
        let (_scratch, desk, mut page) =
            opened_as("chosen", &[], &[], width, height, Page::blank_holding);
        let by_item =
            r#"{"shown":1,"made":1,"searches":[{"key":1,"name":"Search 1","by":"item"}]}"#;
        let url = format!(
            "{}#{}",
            desk.url,
            by_item
                .bytes()
                .map(|b| format!("%{b:02X}"))
                .collect::<String>()
        );
        page.navigate("about:blank");
        page.navigate(&url);
        page.cdp.until(
            "!document.getElementById('choose').hidden \
               && document.querySelectorAll('#choose button').length > 0 \
               && document.getElementById('by').value === 'item'",
        );
        // each league with how much it holds
        let offered = desk.ask(&json!({ "address": by_item }))["leagues"].clone();
        let offered: Vec<String> = offered
            .as_array()
            .expect("the leagues")
            .iter()
            .map(|l| {
                format!(
                    "{}{}",
                    l["says"].as_str().unwrap(),
                    l["holds"].as_str().unwrap()
                )
            })
            .collect();
        assert_eq!(
            page.cdp.eval(
                "Array.from(document.querySelectorAll('#choose button'), (b) => b.textContent)"
            ),
            json!(offered)
        );
        // each ask the page sends from here on, counted
        page.cdp.eval(
            "(() => { const fetched = window.fetch; window.asks = 0; \
               window.fetch = function (url) { if (url === 'ask') window.asks += 1; \
                 return fetched.apply(this, arguments); }; return true; })()",
        );
        page.cdp.hold("*/ask");
        page.cdp.click(
            "Array.from(document.querySelectorAll('#choose button')).find((b) => b.dataset.name === 'Standard' && b.dataset.realm === 'pc')",
        );
        let (chosen, sent) = held_ask(&mut page);
        assert_eq!(
            sent,
            json!([{ "league": { "realm": "pc", "name": "Standard" } }])
        );
        let asked: Value =
            serde_json::from_str(chosen["params"]["request"]["postData"].as_str().unwrap())
                .unwrap();
        page.cdp.let_go(&chosen);
        page.cdp.until(
            "!document.getElementById('list').hidden \
               && document.querySelectorAll('#body .row').length > 0",
        );
        let seen = page.cdp.eval(
            "(() => { const v = Drawer.view(); return { first: v.first, shown: v.shown, \
               held: Drawer.shows(), \
               rows: Math.round(document.getElementById('spacer').offsetHeight / v.h), \
               top: document.getElementById('list').scrollTop }; })()",
        );
        let shown = seen["shown"].as_u64().unwrap();
        assert!(
            seen["rows"].as_u64().unwrap() > shown,
            "{width} x {height}: the list is longer than its view: {seen}"
        );
        assert_eq!(seen["top"], json!(0), "{width} x {height}: no scroll made");
        assert!(
            asked["rows"]["count"].as_u64().unwrap() > shown,
            "{width} x {height}: the league's ask wants more rows than the view shows: {asked} {seen}"
        );
        assert_eq!(
            seen["held"],
            json!(true),
            "{width} x {height}: every row in view is drawn: {seen}"
        );
        assert_eq!(
            page.cdp.eval("window.asks"),
            json!(1),
            "{width} x {height}: no other ask is sent"
        );
        // the league shown is its name alone in the bar, and says what it
        // holds under a pointer
        let shown = desk.ask(&json!({ "address": address(&mut page) }))["leagues"]
            .as_array()
            .and_then(|leagues| leagues.iter().find(|league| league["shown"] == true))
            .cloned()
            .expect("a league shown");
        assert_eq!(
            page.cdp.eval(
                "(() => { const l = document.getElementById('league'); \
                   return [l.selectedOptions[0].textContent, l.title]; })()"
            ),
            json!([shown["says"], shown["holds"]])
        );
    }
}

/// What the list says of itself stands under it, out of what scrolls: a
/// filter the search does not run, and a search that matches nothing,
/// are said beside the list, never left to a list drawn without them or
/// a blank one. A total picked into a group made a weighted sum, its
/// bound typed and the total weighted 0 (read, and not run): the notice
/// says what `POST /ask` says, in a told's colour, and stands whole in
/// the list's pane with the long tab's list scrolled to its end; at
/// 800 x 600 every pane still ends in the window and the list keeps rows
/// to show. The line removed, the notice is gone; a name nothing holds
/// says no item matches.
#[test]
fn what_the_list_leaves_out_is_said_under_it_and_gone_with_the_line() {
    let (_scratch, desk, mut page) = opened("says", &harness::PC_STANDARD, 1000, 600);
    const SAYS: &str = "document.getElementById('says')";
    open_bulk(&mut page);
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    let stood = page.cdp.eval(FIRST_ROW);
    pick(&mut page, &desk, LONE_FINDER, "total to fire", FIRE_TOTAL);
    let min = "document.querySelector('[data-input=\"2.min\"]')";
    page.cdp.until(&format!("document.activeElement === {min}"));
    let kind = "document.querySelector('.stat-group[data-key=\"1\"] .kind')";
    page.cdp.eval(&format!("{kind}.focus(); true"));
    page.cdp.type_ahead('w');
    let bound = "document.querySelector('[data-input=\"1.min\"]')";
    page.cdp
        .until(&format!("{kind}.value === 'weight' && {bound} !== null"));
    page.cdp.click(bound);
    page.cdp.keys("60");
    let weight = "document.querySelector('[data-input=\"2.weight\"]')";
    page.cdp.click(weight);
    page.cdp.keys("0");
    page.cdp.until(&format!(
        "!{SAYS}.hidden && {SAYS}.textContent.includes('is not run')"
    ));
    assert_eq!(page.cdp.eval(FIRST_ROW), stood, "the notice came");
    let answered = desk.ask(&json!({ "address": address(&mut page) }));
    assert_eq!(
        page.cdp.eval(&format!(
            "Array.from({SAYS}.children, (p) => p.textContent)"
        )),
        answered["body"]["drawn"]["says"],
        "the notice says what the window says"
    );
    let told = "document.querySelector('.line.stat[data-key=\"2\"] .told')";
    assert_eq!(
        page.cdp.eval(&format!(
            "[getComputedStyle({SAYS}).color === getComputedStyle({told}).color, \
              {told}.closest('.line').classList.contains('off')]"
        )),
        json!([true, true]),
        "the notice is in the colour of the line's told, which does not run"
    );

    let stands = |page: &mut Page, at: &str| {
        page.cdp
            .eval(&format!("{LIST}.scrollTop = {LIST}.scrollHeight; true"));
        let seen = page.cdp.eval(&format!(
            "(() => {{ const box = (el) => el.getBoundingClientRect(); \
               const says = box({SAYS}), list = box({LIST}), pane = box(document.getElementById('list-pane')); \
               const hit = document.elementFromPoint(says.left + 4, says.top + 4); \
               return {{ inPane: says.top >= pane.top && says.bottom <= pane.bottom, \
                 underList: says.top >= list.bottom, seen: says.height > 0 && {SAYS}.contains(hit), \
                 atEnd: {LIST}.scrollTop > 0 && {LIST}.scrollTop + {LIST}.clientHeight >= {LIST}.scrollHeight - 1, \
                 panes: Array.from(document.querySelectorAll('main > .pane'), (p) => box(p).bottom <= innerHeight && box(p).right <= innerWidth), \
                 rows: Math.floor({LIST}.clientHeight / Drawer.view().h) }}; }})()"
        ));
        assert_eq!(
            [
                &seen["inPane"],
                &seen["underList"],
                &seen["seen"],
                &seen["atEnd"]
            ],
            [&json!(true); 4],
            "{at}: the notice stands whole in the pane, under the list scrolled to its end: {seen}"
        );
        assert!(
            seen["panes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| p == &json!(true)),
            "{at}: a pane ends past the window: {seen}"
        );
        assert!(
            seen["rows"].as_u64().unwrap() >= 5,
            "{at}: the list keeps rows to show: {seen}"
        );
    };
    stands(&mut page, "1000 x 600");
    size(&mut page, 800, 600);
    stands(&mut page, "800 x 600");
    size(&mut page, 1000, 600);

    page.cdp
        .click("document.querySelector('.line.stat[data-key=\"2\"] .remove')");
    page.cdp.until(&format!(
        "{SAYS}.hidden && {SAYS}.children.length === 0 \
           && document.querySelector('.line.stat[data-key=\"2\"]') === null"
    ));
    page.cdp.eval(&format!("{LIST}.scrollTop = 0; true"));
    page.cdp.until("Drawer.shows()");
    assert_eq!(page.cdp.eval(FIRST_ROW), stood, "the notice went");

    page.cdp.click(NAME);
    page.cdp.keys("no such item at all");
    page.cdp.until(&format!(
        "!{SAYS}.hidden && document.getElementById('counted').textContent === '0 items'"
    ));
    let answered = desk.ask(&json!({ "address": address(&mut page) }));
    assert_eq!(answered["body"]["drawn"]["items"], json!(0));
    assert_eq!(
        page.cdp.eval(&format!(
            "Array.from({SAYS}.children, (p) => p.textContent)"
        )),
        answered["body"]["drawn"]["says"],
        "a search that matches nothing says so"
    );
}

/// The status line says how much of the league shown is here, beside its
/// count, and nothing in no league. It is one line of one height whatever
/// it says and however narrow the window: the text cut short is whole in
/// its tooltip, and a long query gives way before it.
#[test]
fn the_status_line_says_how_much_of_the_league_is_here_in_one_height() {
    let (_scratch, desk, mut page) = opened("updated", &harness::PC_STANDARD, 1000, 600);
    const FOOT: &str = "(() => { const at = (id) => document.getElementById(id); \
         return { tall: at('status').offsetHeight, says: at('updated').textContent, \
                  title: at('updated').title, cut: at('updated').scrollWidth > at('updated').clientWidth, \
                  counted: at('counted').getBoundingClientRect().right <= innerWidth, \
                  query: at('query').clientWidth }; })()";
    let says = "document.getElementById('updated').textContent";
    page.cdp.until(&format!("{says} !== ''"));
    let wide = page.cdp.eval(FOOT);
    let answered = desk.ask(&json!({ "address": address(&mut page) }));
    assert_eq!(wide["says"], answered["updated"], "{wide}");
    assert_eq!(
        (&wide["title"], &wide["cut"]),
        (&wide["says"], &json!(false))
    );

    page.cdp.click(QUERY);
    let long = "name:\"no such item\" ".repeat(8);
    page.cdp.keys(long.trim());
    page.cdp
        .until("document.getElementById('counted').textContent === '0 items'");
    let queried = page.cdp.eval(FOOT);
    assert_eq!(
        (&queried["says"], &queried["cut"], &queried["tall"]),
        (&wide["says"], &json!(false), &wide["tall"]),
        "the query gives way first: {queried}"
    );
    size(&mut page, 200, 600);
    let narrow = page.cdp.eval(FOOT);
    assert_eq!(
        [
            &narrow["title"],
            &narrow["cut"],
            &narrow["counted"],
            &narrow["tall"]
        ],
        [&wide["says"], &json!(true), &json!(true), &wide["tall"]],
        "{narrow}"
    );
    assert_eq!(narrow["query"], 0, "{narrow}");

    // another league's own; and in none, the line stands empty
    size(&mut page, 1000, 600);
    page.navigate(&desk.root());
    let hardcore = "document.querySelector('#choose [data-name=\"Hardcore\"]')";
    page.cdp.until(&format!("{hardcore} !== null"));
    let nowhere = page.cdp.eval(FOOT);
    assert_eq!(nowhere["says"], "", "{nowhere}");
    page.cdp.click(hardcore);
    page.cdp.until(&format!("{says} !== ''"));
    let other = page.cdp.eval(FOOT);
    assert_ne!(other["says"], wide["says"]);
    assert_eq!(other["tall"], wide["tall"], "{other}");
}

/// A search's tab is a control the keyboard reaches, and it says how a
/// search is renamed. With three searches and the focus nowhere, the Tab key
/// alone reaches the second search's tab, Enter shows it; Tab twice more
/// reaches the third's (past the second's close), and Space shows it.
/// F2 puts its name in a box with the focus, typed text and Enter name
/// it and give the focus back to the tab; F2 again and Escape leave the
/// name as it was. The tab's tooltip says its name and both ways to
/// rename it.
#[test]
fn a_searchs_tab_is_reached_shown_and_named_by_the_keys() {
    let (_scratch, desk, mut page) = opened("tabkeys", &harness::PC_STANDARD, 1000, 600);
    page.cdp.click(ADDS);
    shown(&mut page, &desk, "2");
    page.cdp.click(ADDS);
    shown(&mut page, &desk, "3");
    page.cdp.click(&tab("1"));
    shown(&mut page, &desk, "1");
    page.cdp.eval("document.activeElement.blur(); true");
    let on = |page: &mut Page, key: &str| {
        page.cdp
            .eval(&format!("document.activeElement === {}", tab(key)))
            == json!(true)
    };

    let mut presses = 0;
    while !on(&mut page, "2") {
        assert!(presses < 8, "the Tab key never reaches the second tab");
        page.cdp.press("Tab");
        presses += 1;
    }
    page.cdp.keys("\r");
    shown(&mut page, &desk, "2");
    assert!(on(&mut page, "2"), "the tab keeps the focus");
    page.cdp.press("Tab");
    page.cdp.press("Tab");
    assert!(on(&mut page, "3"), "past the second tab's close, the third");
    page.cdp.keys(" ");
    shown(&mut page, &desk, "3");

    let title = page.cdp.eval(&format!("{}.title", tab("3")));
    let title = title.as_str().expect("a tooltip");
    assert!(
        title.starts_with("Search 3") && title.contains("Double-click") && title.contains("F2"),
        "{title}"
    );

    let box_of = format!("{}.querySelector('.naming')", tab("3"));
    let name_of = format!("{}.querySelector('.name')", tab("3"));
    page.cdp.press("F2");
    page.cdp.until(&format!(
        "{box_of} !== null && document.activeElement === {box_of}"
    ));
    page.cdp.keys("Keyed\r");
    page.cdp.until(&format!(
        "{box_of} === null && {name_of}.textContent === 'Keyed'"
    ));
    assert!(on(&mut page, "3"), "Enter gives the focus back to the tab");
    shown(&mut page, &desk, "3");
    let before = address(&mut page);
    page.cdp.press("F2");
    page.cdp.until(&format!("{box_of} !== null"));
    page.cdp.keys("Gone");
    page.cdp.press("Escape");
    page.cdp.until(&format!(
        "{box_of} === null && {name_of}.textContent === 'Keyed'"
    ));
    assert!(on(&mut page, "3"), "Escape gives the focus back to the tab");
    shown(&mut page, &desk, "3");
    assert_eq!(address(&mut page), before, "Escape names nothing");
}

/// A cell its column cuts short shows its whole text as its tooltip,
/// every column's, so no cut text is beyond reading. The long item's name is wider than
/// its column at 800 x 600, and its tooltip is the whole name; every
/// cell drawn that holds a text has it as its tooltip, and a blank cell
/// none.
#[test]
fn a_cell_cut_short_shows_its_whole_text_as_its_tooltip() {
    let (_scratch, _desk, mut page) = opened_as(
        "cut",
        &[long_item()],
        &harness::PC_STANDARD,
        800,
        600,
        Page::blank,
    );
    let cards = head(harness::CARDS_TAB);
    page.cdp.until(&format!("{cards} !== null"));
    page.cdp.click(&cards);
    page.cdp.until(&format!("{} !== null", item("k-long")));
    let name = format!("{}.querySelector('.cell')", item("k-long"));
    assert_eq!(
        page.cdp.eval(&format!(
            "[{name}.scrollWidth > {name}.clientWidth, {name}.title === {name}.textContent, \
              {name}.textContent.startsWith('Wailing Hymn')]"
        )),
        json!([true, true, true]),
        "the name is cut short and its tooltip is its whole text"
    );
    let cells = page.cdp.eval(
        "(() => { const cells = Array.from(document.querySelectorAll('#body .row.item .cell')); \
           return { cells: cells.length, \
             off: cells.filter((c) => c.textContent === '' ? c.hasAttribute('title') : c.title !== c.textContent).length }; })()",
    );
    assert!(cells["cells"].as_u64().unwrap() > 2, "{cells}");
    assert_eq!(
        cells["off"],
        json!(0),
        "a cell's tooltip is not its text: {cells}"
    );
}

// ---- the refresh (C232, a click is a command typed at the terminal) -----

/// The button that is Update, or Stop while a round is open.
const UPDATE: &str = "document.getElementById('update')";

/// Where the list's first row stands in the window.
const FIRST_ROW: &str =
    "document.querySelector('#body .row[data-row=\"0\"]').getBoundingClientRect().top";

/// The control beside a failure's words that asks again, and whether it
/// stands on the page.
const AGAIN: &str = "document.getElementById('again')";
const AGAIN_SHOWN: &str = "document.getElementById('again').getClientRects().length > 0";

/// Whether the heads' controls are off, each way any of them is once.
const CONTROLS_OFF: &str = "Array.from(new Set(Array.from(document.querySelectorAll('#body .control'), (b) => b.disabled)))";

/// The refresh's lines as the page draws them: each line's text and the
/// key of the document it draws, in the page's order.
const REFRESH_DRAWN: &str = "Array.from(document.querySelectorAll('#refresh > div'), (l) => [l.dataset.key, l.textContent])";

/// The texts of what the program says of the refresh ([`reading`]) with
/// their keys, in the document's
/// order (the verbs' golden, `fixtures/round.txt`, holds which and in
/// what order): what the page draws of it.
fn refresh_lines(document: &Value) -> Value {
    Value::Array(
        document
            .as_object()
            .expect("a document")
            .iter()
            .filter(|(_, value)| value.is_string())
            .map(|(key, text)| json!([key, text]))
            .collect(),
    )
}

/// The page, once it has drawn `document`: its lines are the document's
/// texts in its order and nothing else, shown only where there are any,
/// and its button reads Stop exactly while the document says the round is
/// open, Update otherwise.
fn draws(page: &mut Page, document: &Value) {
    let lines = refresh_lines(document);
    let deadline = std::time::Instant::now() + harness::HANG;
    while page.cdp.eval(REFRESH_DRAWN) != lines {
        assert!(
            std::time::Instant::now() < deadline,
            "the page drew {} for {document}",
            page.cdp.eval(REFRESH_DRAWN)
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let label = if document["open"] == true {
        "Stop"
    } else {
        "Update"
    };
    assert_eq!(
        page.cdp.eval(&format!(
            "[{UPDATE}.textContent, {UPDATE}.disabled, document.getElementById('refresh').hidden]"
        )),
        json!([label, false, lines.as_array().is_some_and(Vec::is_empty)]),
        "{document}"
    );
}

/// How many of the page's asks of the round have been answered.
fn rounds_asked(page: &mut Page) -> Value {
    page.cdp.eval(
        "performance.getEntriesByType('resource').filter((e) => /\\/update(\\/(stop|dismiss))?$/.test(e.name)).length",
    )
}

/// The page's next ask of the round that is held, the method and route
/// it names checked: what it sent.
fn held_round(page: &mut Page, desk: &Desktop, method: &str, route: &str) -> Value {
    let held = page.cdp.held();
    assert_eq!(
        (
            &held["params"]["request"]["method"],
            &held["params"]["request"]["url"]
        ),
        (&json!(method), &json!(format!("{}{route}", desk.root()))),
        "{held}"
    );
    held
}

/// What a held ask sent.
fn sent(held: &Value) -> Value {
    serde_json::from_str(
        held["params"]["request"]["postData"]
            .as_str()
            .expect("a body"),
    )
    .expect("JSON")
}

/// The program's own reading of the refresh, for the test: what a page
/// draws of it, the round's document (`{}` with none) and under it the
/// words the last click was refused in, as `refused`; and the whole answer
/// a page is handed.
fn reading(desk: &Desktop) -> (Value, String) {
    let reply = desk.get("update");
    assert_eq!(reply.status, 200, "{}", reply.body);
    let said: Value = serde_json::from_str(&reply.body).expect("JSON");
    let mut drawn = said.get("round").cloned().unwrap_or(json!({}));
    if let Some(refused) = said.get("refused") {
        drawn["refused"] = refused["error"].clone();
    }
    (drawn, reply.body)
}

/// The page keeps to the idle pace after a round that is over: two and a
/// half seconds on, it has started at most one ask of the round more than
/// `before`, a reading, where an open round is read each second; and it
/// reads on, another reading following those.
fn reads_at_the_idle_pace(page: &mut Page, before: &Value) {
    // the browser read all the while: a page opened to hold has each of
    // its requests let on by the test's own reading, so under a plain sleep
    // its first reading is never answered, and no second follows at any pace
    let until = std::time::Instant::now() + std::time::Duration::from_millis(2500);
    while std::time::Instant::now() < until {
        started(page);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let (now, before) = (started(page), before.as_array().expect("a list").len());
    let since = &now.as_array().expect("a list")[before..];
    assert!(
        since.len() <= 1 && since.iter().all(|ask| ask == "GET update"),
        "the page kept an open round's pace after it was over: {since:?}"
    );
    let next = before + since.len();
    page.cdp.until(&format!("window.started.length > {next}"));
    assert_eq!(started(page)[next], "GET update");
}

/// C232 and C187: a click on Update sends the address the page stands
/// at, and the page's button is Stop as the round it answers is open; a
/// reading the page asks for, held and answered with the program's own
/// reading for the test (`GET /update`), as the list's checks compare
/// with `POST /ask`, is drawn as that document's lines, the button Stop
/// while it says the round is open; a click on Stop sends the job the
/// page drew, and the round's end is drawn as the program then reads it,
/// its report and what changed, the button Update. Once the round is over
/// the page reads on at the idle pace alone, and a reload draws the same
/// lines. Before the click the round is read once, drawing nothing, and
/// the button is Update. The heads' controls are off while the round is
/// open and on before and after. The round is held open by a daemon that sends no
/// more after the setup (C25), and is read once before the Stop, so no
/// second reading finds it stranded.
#[test]
fn the_refresh_draws_the_rounds_lines_and_its_button_is_stop_while_the_round_is_open() {
    let scratch = harness::scratch("refresh");
    let base = scratch.0.clone();
    // the setup's sends: the login's three and the listing
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp
        .until("document.getElementById('league').options.length > 0");
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    draws(&mut page, &json!({}));
    assert_eq!(page.cdp.eval(CONTROLS_OFF), json!([false]));
    page.cdp.eval(COUNT_STARTS);

    page.cdp.hold("*/update*");
    page.cdp.click(UPDATE);
    let held = held_round(&mut page, &desk, "POST", "update");
    assert_eq!(sent(&held), json!({ "address": address(&mut page) }));
    page.cdp.let_go(&held);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Stop' && !{UPDATE}.disabled"
    ));
    assert_eq!(page.cdp.eval(CONTROLS_OFF), json!([true]), "a refresh open");

    let held = held_round(&mut page, &desk, "GET", "update");
    let (open, body) = reading(&desk);
    assert_eq!(open["open"], true, "{open}");
    assert!(open["progress"].is_string(), "{open}");
    page.cdp.fulfil(&held, "application/json", body.as_bytes());
    draws(&mut page, &open);

    page.cdp.click(UPDATE);
    let held = held_click(&mut page);
    assert_eq!(
        held["params"]["request"]["url"],
        json!(format!("{}update/stop", desk.root()))
    );
    assert_eq!(sent(&held), json!({ "job_id": open["job_id"] }));
    // every ask the page starts from here is one after Stop
    let asked = started(&mut page);
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.cdp
        .until(&format!("{UPDATE}.textContent === 'Update'"));
    let (end, _) = reading(&desk);
    assert_eq!(
        (&end["job_id"], &end["open"]),
        (&open["job_id"], &json!(false)),
        "{end}"
    );
    assert!(
        end["report"].is_string() && end["landed"].is_string(),
        "{end}"
    );
    draws(&mut page, &end);
    assert_eq!(page.cdp.eval(CONTROLS_OFF), json!([false]));
    reads_at_the_idle_pace(&mut page, &asked);

    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    assert_eq!(reading(&desk).0, end);
    draws(&mut page, &end);
}

/// The page's click on Update or Stop, once it is held: an ask of the list
/// held before it is let go, and a reading, which the click has retired,
/// is left unanswered.
fn held_click(page: &mut Page) -> Value {
    loop {
        let held = page.cdp.held();
        let request = &held["params"]["request"];
        if request["url"]
            .as_str()
            .is_some_and(|url| url.ends_with("/ask"))
        {
            page.cdp.let_go(&held);
        } else if request["method"] == "POST" {
            return held;
        }
    }
}

/// A click on Update, taken, with every reading after it held until the
/// test lets one go. A daemon that sends no more (C25) holds the refresh
/// open for one reading alone: a second, half a second on, finds it
/// stranded and ends it, so a page left to read by itself gives a test a
/// second or two to reach Stop, which a slow machine takes.
fn update_with_readings_held(page: &mut Page) {
    page.cdp.hold("*/update");
    page.cdp.click(UPDATE);
    let click = held_click(page);
    page.cdp.let_go(&click);
}

/// From here on, the page keeps each ask of the round it starts, held or
/// not, as its method and route (`started`), and counts each `POST /ask`
/// it starts (`asks_started`).
const COUNT_STARTS: &str = "(() => { window.started = []; window.asks = 0; const sent = window.fetch; \
    window.fetch = (route, made) => { if (/^update(\\/(stop|dismiss))?$/.test(String(route))) \
    window.started.push(`${(made && made.method) || 'GET'} ${route}`); \
    if (String(route) === 'ask') window.asks += 1; return sent(route, made); }; })()";

/// The asks of the round the page has started since [`COUNT_STARTS`].
fn started(page: &mut Page) -> Value {
    page.cdp.eval("window.started")
}

/// How many `POST /ask` the page has started since [`COUNT_STARTS`].
fn asks_started(page: &mut Page) -> u64 {
    page.cdp.eval("window.asks").as_u64().expect("a count")
}

/// Where Try again stands: inside the window, with the failure's words,
/// and the element a click at its centre hits.
const AGAIN_IN_REACH: &str = "(() => { const b = document.getElementById('again').getBoundingClientRect(); \
    const f = document.getElementById('failed').getBoundingClientRect(); \
    const inside = (r) => r.width > 0 && r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight; \
    return [inside(f), inside(b), document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2) \
    === document.getElementById('again')]; })()";

/// The league `letter` begins, chosen at the league select by a key, as a
/// person chooses it: the select focused afresh, so its type-ahead starts
/// again, and the letter typed.
fn choose_league(page: &mut Page, letter: char) {
    page.cdp.eval(
        "(() => { const s = document.getElementById('league'); s.blur(); s.focus(); return true; })()",
    );
    page.cdp.type_ahead(letter);
}

/// The league the page's address holds.
fn league_held(page: &mut Page) -> Value {
    let held: Value = serde_json::from_str(&address(page)).expect("an address");
    held["league"]["name"].clone()
}

/// The page once the answer to its ask of the round has landed and had
/// time to be drawn: its button's label and whether it is disabled.
fn after_answer(page: &mut Page, asked: Value) -> Value {
    let landed = asked.as_u64().expect("a count") + 1;
    page.cdp.until(&format!(
        "performance.getEntriesByType('resource').filter((e) => /\\/update(\\/(stop|dismiss))?$/.test(e.name)).length >= {landed}"
    ));
    std::thread::sleep(std::time::Duration::from_millis(300));
    page.cdp
        .eval(&format!("[{UPDATE}.textContent, {UPDATE}.disabled]"))
}

/// What is one league's stands in it alone, named: a refresh that is over,
/// an offer and a refusal of a click each go as another league is chosen
/// and are back in their own, by the page alone, no reading answered
/// meanwhile. A refresh that is open stands in both with its Stop. On the
/// leagues to choose from Update is not clickable, and what a click was
/// refused for there, that it wants a league, goes once one is chosen.
#[test]
fn a_leagues_lines_stand_in_their_league_and_an_open_refresh_everywhere() {
    let scratch = harness::scratch("leaguelines");
    let base = scratch.0.clone();
    // the setup's sends: the login's three and a listing of each league
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "5")]);
    harness::logged_in(&base, "alice");
    harness::acq(
        &base,
        &["stashes", "--account", "alice", "--league", "Hardcore"],
    );
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    let standing = address(&mut page);
    const LINES: &str = "[Array.from(document.querySelectorAll('#refresh > div'), (l) => l.dataset.key), \
         document.querySelector('#offer:not([hidden]) .says')?.textContent ?? '']";
    let to = |page: &mut Page, letter: char, league: &str| {
        choose_league(page, letter);
        page.cdp.until(&format!(
            "Asker.current() && Asker.league()?.name === '{league}'"
        ));
    };
    let headed = "document.querySelector('#refresh > div:first-child').textContent";

    update_with_readings_held(&mut page);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Stop' && !{UPDATE}.disabled"
    ));
    let named = json!(["Standard (Path of Exile 1)", "Stop", false]);
    let open = format!("[{headed}, {UPDATE}.textContent, {UPDATE}.disabled]");
    assert_eq!(page.cdp.eval(&open), named);
    to(&mut page, 'h', "Hardcore");
    assert_eq!(page.cdp.eval(&open), named, "open, it stands in another");

    // over, it is gone there and back in its own; the reading held is let
    // go once Stop has retired it
    let retired = held_round(&mut page, &desk, "GET", "update");
    page.cdp.hold_no_more();
    page.cdp.click(UPDATE);
    page.cdp.let_go(&retired);
    page.cdp
        .until(&format!("{UPDATE}.textContent === 'Update'"));
    assert_eq!(page.cdp.eval(LINES), json!([[], ""]));
    // each thing said next is read once, and no reading is answered as the
    // league changes
    let gone_and_back = |page: &mut Page, what: &str| {
        page.cdp.hold("*/update");
        let held = held_round(page, &desk, "GET", "update");
        let there = page.cdp.eval(LINES);
        to(page, 'h', "Hardcore");
        assert_eq!(page.cdp.eval(LINES), json!([[], ""]), "{what}, elsewhere");
        to(page, 's', "Standard");
        assert_eq!(page.cdp.eval(LINES), there, "{what}, back");
        page.cdp.hold_no_more();
        page.cdp.let_go(&held);
        there
    };
    to(&mut page, 's', "Standard");
    let over = gone_and_back(&mut page, "a refresh that is over");
    assert!(
        over[0].as_array().unwrap().contains(&json!("report")),
        "{over}"
    );

    desk.post(
        "update",
        &json!({ "address": standing, "place": "maps", "fetch": "pages" }).to_string(),
    );
    page.cdp.until(&format!("{LINES}[1] !== ''"));
    let offered = gone_and_back(&mut page, "an offer");
    let says = offered[1].as_str().unwrap();
    assert!(says.contains("Standard (Path of Exile 1)"), "{offered}");

    refuse(&mut page, &desk);
    page.cdp.until(&format!(
        "{LINES}[0].includes('refused') && {LINES}[1] === ''"
    ));
    gone_and_back(&mut page, "a refusal");

    // in no league: that refusal is not said, Update is off, and a click
    // made all the same is refused for want of a league until one is chosen
    page.navigate(&desk.root());
    let hardcore = "document.querySelector('#choose [data-name=\"Hardcore\"]')";
    page.cdp
        .until(&format!("{hardcore} !== null && !{SIGN_IN}.disabled"));
    let chooser = format!("[{UPDATE}.textContent, {UPDATE}.disabled, {LINES}]");
    assert_eq!(
        page.cdp.eval(&chooser),
        json!(["Update", true, [[], ""]]),
        "on the leagues to choose from"
    );
    desk.post("update", r#"{"address": ""}"#);
    page.cdp.until(&format!("{LINES}[0].includes('refused')"));
    page.cdp.click(hardcore);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    assert_eq!(page.cdp.eval(LINES), json!([[], ""]));
}

/// No row moves as what comes and goes by itself does: the list's first row
/// stands where it stood once a login's lines, a refresh's, an offer's and
/// those of one started elsewhere have come, each in view under the panes
/// and over the status line, and once each has gone. The notice's own is
/// its test's ([`FIRST_ROW`]).
#[test]
fn no_row_moves_as_the_windows_lines_come_and_go() {
    let scratch = harness::scratch("unmoved");
    let base = scratch.0.clone();
    // the setup's sends: a daemon that sends no more holds each refresh open
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp
        .until(&format!("!{UPDATE}.disabled && Drawer.shows()"));
    let stood = page.cdp.eval(FIRST_ROW);
    let lines = |page: &mut Page, id: &str, shown: bool| {
        page.cdp.until(&format!(
            "document.getElementById('{id}').hidden === {}",
            !shown
        ));
        let seen = page.cdp.eval(&format!(
            "(() => {{ const box = (el) => el.getBoundingClientRect(); \
               const at = box(document.getElementById('{id}')); \
               return [{FIRST_ROW}, !{shown} || (at.height > 0 \
                 && at.top >= box(document.querySelector('main')).bottom \
                 && at.bottom <= box(document.getElementById('status')).top)]; }})()"
        ));
        assert_eq!(seen, json!([stood, true]), "{id}, shown: {shown}");
    };
    let offer = json!({ "address": address(&mut page), "place": "maps", "fetch": "pages" });

    page.cdp.click(SIGN_IN);
    lines(&mut page, "login", true);
    let link = reading(&desk).1;
    let link: Value = serde_json::from_str(&link).expect("JSON");
    let link = link["login"]["link"].as_str().expect("a link");
    harness::deny(link.strip_prefix("To log in, open: ").expect("its words"));
    page.cdp
        .until("document.querySelector('#login > [data-key=\"ended\"]') !== null");
    desk.post("update", &offer.to_string());
    lines(&mut page, "offer", true);
    lines(&mut page, "login", false);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    update_with_readings_held(&mut page);
    lines(&mut page, "refresh", true);
    lines(&mut page, "offer", false);
    // the one reading of the open refresh looks, and finds it
    let read = held_round(&mut page, &desk, "GET", "update");
    harness::elsewhere(&base, "alice");
    page.cdp.let_go(&read);
    lines(&mut page, "others", true);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Stop' && !{UPDATE}.disabled"
    ));
    page.cdp.click(UPDATE);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Update' && !{OTHER}.disabled"
    ));
    page.cdp.click(OTHER);
    page.cdp.until(&format!(
        "{OTHER}.textContent === 'Dismiss' && !{OTHER}.disabled"
    ));
    // both are over: the page reads by itself after this click
    page.cdp.hold_no_more();
    page.cdp.click(OTHER);
    lines(&mut page, "others", false);
    // an offer takes the place of the refresh that is over
    desk.post("update", &offer.to_string());
    lines(&mut page, "refresh", false);
}

/// The bar's controls and the list's first row stand where they stood once
/// the program first says which account stands, though Sign in then reads
/// Sign in again: a click aimed at one as the window opens lands on it.
#[test]
fn no_control_moves_as_the_window_learns_its_account() {
    let (_scratch, desk, mut page) = opened_holding("learns", &harness::PC_STANDARD, 1000, 600);
    // held from a page that sends nothing, so the first held is the window's
    // own; the load is not waited for, as the page asks before it ends and
    // that wait passes over a request held meanwhile
    leave(&mut page);
    page.cdp.hold("*/update");
    page.cdp.call("Page.navigate", json!({ "url": desk.url }));
    let held = held_round(&mut page, &desk, "GET", "update");
    page.cdp
        .until("document.querySelector('#body .row[data-row=\"0\"]') !== null");
    let places = format!(
        "[{FIRST_ROW}, ...['adds', 'update', 'signin'].map((id) => \
           document.getElementById(id).getBoundingClientRect().left)]"
    );
    let label = format!("{SIGN_IN}.textContent");
    assert_eq!(page.cdp.eval(&label), "Sign in");
    let stood = page.cdp.eval(&places);
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.cdp.until(&format!("{label} === 'Sign in again'"));
    assert_eq!(page.cdp.eval(&places), stood);
}

/// C232 and C187: a click on Update refreshes the league the page shows,
/// so Update is clickable only while the page shows what its address
/// holds. A league chosen, its ask unanswered: the button is not
/// clickable, and a click sends nothing. That ask failed: the failure is
/// said with a Try again beside it, which no page without a failure
/// shows; the league chosen still shows, the address is the old
/// league's, and the button is still not clickable and a click sends
/// nothing; and nothing asks again by itself while no reading is
/// answered. At a narrow window, the
/// failure's words and Try again stand inside it, and a click at the
/// button's centre hits it. Try again clicked sends the choice again, one
/// ask; failed again, the line stands as it was and a click on Update
/// still sends nothing. A reading answered, the store as it was, the page
/// sends the choice again by itself, one ask, which fails too. Try again
/// reached from the list by the Tab key
/// and pressed with Enter sends the choice once more, one ask; answered, the line and Try again are gone, the address is
/// Hardcore's, and a click on Update sends it. An answer
/// of the round asked before a click is never drawn, in either order: a
/// reading the page sent before Stop, answered open while Stop is
/// unanswered, leaves the button as the click left it; one answered open
/// after Stop's answer leaves the round's end drawn, and the page reads on
/// at the idle pace alone. Two leagues are listed, and the
/// round is held open by a daemon that sends no more after the setup
/// (C25), each round read once before its Stop.
#[test]
fn a_click_refreshes_the_league_shown_and_no_older_answer_of_the_round_is_drawn() {
    let scratch = harness::scratch("refreshorder");
    let base = scratch.0.clone();
    // the setup's sends: the login's three and a listing of each league
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "5")]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    harness::acq(&base, &["leagues", "--stored", "--account", "alice"]);
    harness::acq(
        &base,
        &[
            "stashes",
            "--account",
            "alice",
            "--realm",
            "pc",
            "--league",
            "Standard",
        ],
    );
    harness::acq(
        &base,
        &["stashes", "--account", "alice", "--league", "Hardcore"],
    );
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp
        .until("document.getElementById('league').options.length > 2");
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    let standing = address(&mut page);
    // the page's next reading, unanswered until the test lets it go, and
    // so its last
    page.cdp.hold("*/update");
    let idle = held_round(&mut page, &desk, "GET", "update");
    page.cdp.eval(COUNT_STARTS);
    let not_clickable = format!("[{UPDATE}.textContent, {UPDATE}.disabled]");
    let said = format!("[document.getElementById('failed').textContent, {AGAIN_SHOWN}]");
    assert_eq!(
        page.cdp.eval(&said),
        json!(["", false]),
        "no failure, no Try again"
    );

    // the league chosen, its ask unanswered: a click sends nothing
    page.cdp.hold("*/ask");
    choose_league(&mut page, 'h');
    let (chosen, acts) = held_ask(&mut page);
    let hardcore = json!([{ "league": { "realm": "pc", "name": "Hardcore" } }]);
    assert_eq!(acts, hardcore);
    assert_eq!(page.cdp.eval(&not_clickable), json!(["Update", true]));
    page.cdp.click(UPDATE);

    // that ask failed: the failure is said with Try again beside it, the
    // league chosen shows, the address does not hold it, and a click
    // sends nothing
    page.expects_wrong("ERR_CONNECTION_RESET");
    page.cdp.fail(&chosen, "ConnectionReset");
    page.cdp.until(AGAIN_SHOWN);
    let failure = page.cdp.eval(&said);
    assert_ne!(failure[0], json!(""), "{failure}");
    assert_eq!(
        page.cdp.eval(&format!("{AGAIN}.textContent")),
        json!("Try again")
    );
    let shows_not_holds = |page: &mut Page| {
        page.cdp.click(UPDATE);
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert_eq!(
            page.cdp.eval(&format!(
                "[{UPDATE}.disabled, document.getElementById('league').selectedOptions[0].dataset.name]"
            )),
            json!([true, "Hardcore"])
        );
        assert_eq!(address(page), standing);
        assert_eq!(
            started(page),
            json!([]),
            "a click left while the page showed a league its address does not hold"
        );
    };
    let asks = asks_started(&mut page);
    shows_not_holds(&mut page);
    assert_eq!(
        asks_started(&mut page),
        asks,
        "the page asked again by itself"
    );

    // at a narrow window, Try again stands in reach; clicked, it sends
    // the choice again, one ask; failed again, the line stands as it was,
    // and a click sends nothing
    size(&mut page, 480, 600);
    page.cdp
        .until("document.documentElement.clientWidth === 480");
    assert_eq!(
        page.cdp.eval(AGAIN_IN_REACH),
        json!([true, true, true]),
        "at a narrow window, the failure's words and Try again stand in reach"
    );
    page.cdp.click(AGAIN);
    let (again, acts) = held_ask(&mut page);
    assert_eq!(acts, hardcore, "Try again sends the choice that waits");
    assert_eq!(asks_started(&mut page), asks + 1, "a click, one ask");
    page.cdp.fail(&again, "ConnectionReset");
    size(&mut page, 1000, 600);
    shows_not_holds(&mut page);
    assert_eq!(
        page.cdp.eval(&said),
        failure,
        "failed again, the line stands"
    );
    assert_eq!(
        asks_started(&mut page),
        asks + 1,
        "the page asked again by itself"
    );

    // a reading answered: what the program did not answer is sent again,
    // though the store stands where it stood
    page.cdp.let_go(&idle);
    let (again, acts) = held_ask(&mut page);
    assert_eq!(acts, hardcore, "the page sends the choice that waits");
    assert_eq!(asks_started(&mut page), asks + 2, "a reading, one ask");
    page.cdp.fail(&again, "ConnectionReset");
    page.cdp
        .until(&format!("{AGAIN_SHOWN} && !Asker.current()"));

    // Try again reached by the Tab key and pressed with Enter sends the
    // choice once more; answered, the failure and Try again are gone and
    // the address holds the league shown
    page.cdp
        .eval("document.getElementById('list').focus(); true");
    let mut presses = 0;
    while page
        .cdp
        .eval(&format!("document.activeElement === {AGAIN}"))
        != json!(true)
    {
        assert!(presses < 12, "the Tab key never reaches Try again");
        page.cdp.press("Tab");
        presses += 1;
    }
    assert_eq!(
        asks_started(&mut page),
        asks + 2,
        "the Tab key asks nothing"
    );
    page.cdp.keys("\r");
    let (again, acts) = held_ask(&mut page);
    assert_eq!(acts, hardcore, "Try again sends the choice that waits");
    assert_eq!(asks_started(&mut page), asks + 3, "Enter, one ask");
    page.cdp.hold_no_more();
    page.cdp.let_go(&again);
    page.cdp.until(&format!(
        "!{UPDATE}.disabled && decodeURIComponent(location.hash.slice(1)).includes('\"name\":\"Hardcore\"')"
    ));
    assert_eq!(
        page.cdp.eval(&said),
        json!(["", false]),
        "answered, the failure is gone"
    );
    page.cdp.hold("*/update*");
    page.cdp.click(UPDATE);
    let held = held_click(&mut page);
    let shown = address(&mut page);
    assert_eq!(league_held(&mut page), "Hardcore");
    assert_eq!(
        (&held["params"]["request"]["url"], sent(&held)),
        (
            &json!(format!("{}update", desk.root())),
            json!({ "address": shown })
        ),
        "the click sent the league shown"
    );
    page.cdp.let_go(&held);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Stop' && !{UPDATE}.disabled"
    ));

    // a reading sent before Stop, answered open while Stop is unanswered
    let reading_held = held_round(&mut page, &desk, "GET", "update");
    let (open, body) = reading(&desk);
    assert_eq!(open["open"], true, "{open}");
    page.cdp.click(UPDATE);
    let stopping = held_click(&mut page);
    assert_eq!(
        stopping["params"]["request"]["url"],
        json!(format!("{}update/stop", desk.root()))
    );
    let asked = rounds_asked(&mut page);
    page.cdp
        .fulfil(&reading_held, "application/json", body.as_bytes());
    assert_eq!(
        after_answer(&mut page, asked),
        json!(["Stop", true]),
        "a reading sent before Stop was drawn while Stop was unanswered"
    );
    page.cdp.let_go(&stopping);
    page.cdp
        .until(&format!("{UPDATE}.textContent === 'Update'"));
    let (end, _) = reading(&desk);
    assert_eq!(
        (&end["job_id"], &end["open"]),
        (&open["job_id"], &json!(false)),
        "{end}"
    );
    draws(&mut page, &end);

    // another round; a reading sent before Stop, answered open after it
    page.cdp.click(UPDATE);
    let held = held_click(&mut page);
    assert_eq!(sent(&held), json!({ "address": shown }));
    page.cdp.let_go(&held);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Stop' && !{UPDATE}.disabled"
    ));
    let reading_held = held_round(&mut page, &desk, "GET", "update");
    let (open, body) = reading(&desk);
    assert_eq!(open["open"], true, "{open}");
    page.cdp.click(UPDATE);
    let stopping = held_click(&mut page);
    // every ask the page starts from here is one after Stop
    let after_stop = started(&mut page);
    page.cdp.hold_no_more();
    page.cdp.let_go(&stopping);
    page.cdp
        .until(&format!("{UPDATE}.textContent === 'Update'"));
    let (end, _) = reading(&desk);
    assert_eq!(
        (&end["job_id"], &end["open"]),
        (&open["job_id"], &json!(false)),
        "{end}"
    );
    draws(&mut page, &end);
    let asked = rounds_asked(&mut page);
    page.cdp
        .fulfil(&reading_held, "application/json", body.as_bytes());
    assert_eq!(
        after_answer(&mut page, asked),
        json!(["Update", false]),
        "a reading sent before Stop was drawn after Stop's answer"
    );
    draws(&mut page, &end);
    reads_at_the_idle_pace(&mut page, &after_stop);
}

/// The next ask of the page that is held, which carries no act: what it
/// sent.
fn held_by_itself(page: &mut Page) -> (Value, Value) {
    let (held, acts) = held_ask(page);
    assert_eq!(acts, json!([]), "the page's own ask carries no act");
    let rows = sent(&held)["rows"].clone();
    (held, rows)
}

/// The list redraws by itself as another program's fetch lands (C16, the
/// page is told that a basis moved and asks again), and what the fetch
/// did not change is not touched. The long tab scrolled to its middle, an
/// item in view picked and Update focused, the tab lands with another
/// item in view renamed: the page asks with no act, for the rows around
/// its view; while that ask is held Update stays clickable and focused;
/// answered, the renamed row is drawn, and the scroll offset, the
/// address, the pick, the focus, and the very nodes of the card, a head
/// of the list and a row the fetch did not change are what they were, so
/// a press before the answer and its release after it are one click. While
/// the store stands still the page reads on and asks for no list.
#[test]
fn a_landing_redraws_the_list_by_itself_and_touches_nothing_it_did_not_change() {
    let (scratch, desk, mut page) = opened_holding("landing", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    page.cdp
        .eval(&format!("{LIST}.scrollTop = {LIST}.scrollHeight / 2; true"));
    let view = shows_the_answer(&mut page, &desk, "the middle");
    let ids: Vec<&str> = view["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect();
    let (picked, renamed, unchanged) = (ids[4], ids[6], ids[8]);
    page.cdp.click(&item(picked));
    page.cdp.until(&format!(
        "{}.classList.contains('picked') && !{UPDATE}.disabled",
        item(picked)
    ));
    page.cdp.eval(&format!("{UPDATE}.focus(); true"));
    let view = page.cdp.eval("Drawer.view()");
    page.cdp.eval(&format!(
        "window.nodes = () => [document.querySelector('#card .name'),            document.querySelector('#heads .head'), {}, {}]; window.before = window.nodes(); true",
        item(unchanged),
        item(picked)
    ));
    let stands = format!(
        "[{LIST}.scrollTop, location.hash, document.activeElement === {UPDATE}, {UPDATE}.disabled,            {}.classList.contains('picked'), window.nodes().map((node, at) => node === window.before[at])]",
        item(picked)
    );
    let before = page.cdp.eval(&stands);
    assert_eq!(before[2], json!(true), "{before}");

    page.cdp.hold("*/ask");
    harness::land_bulk(&scratch.0, renamed, "Landed");
    let (held, rows) = held_by_itself(&mut page);
    let (first, shown) = (
        view["first"].as_u64().unwrap(),
        view["shown"].as_u64().unwrap(),
    );
    assert_eq!(rows["at"], json!({ "row": first - shown - 1 }), "{rows}");
    assert_eq!(page.cdp.eval(&stands), before, "while the ask is held");
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.cdp
        .until(&format!("{}.textContent.includes('Landed')", item(renamed)));
    assert_eq!(page.cdp.eval(&stands), before, "once the answer is drawn");
    shows_the_answer(&mut page, &desk, "the landing drawn");

    // the store stands still: two readings more, and no ask of the list
    page.cdp.eval(COUNT_STARTS);
    page.cdp.until("window.started.length >= 2");
    assert_eq!(asks_started(&mut page), 0, "the store did not move");
}

/// A person who scrolls and types while the list redraws by itself is
/// not disturbed. Scrolled far while the page's own ask is held, the view
/// is filled once that ask's answer, whose rows are the old view's, is
/// drawn. A name typed while the next is held stands as typed, rides the
/// ask after it, and is what the list then draws. The page's own ask that
/// failed says so and is made again by itself, the failure gone once it
/// is answered.
#[test]
fn a_person_scrolls_and_types_as_the_list_redraws_and_a_failed_redraw_is_made_again() {
    let (scratch, desk, mut page) = opened_holding("landings", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    shows_the_answer(&mut page, &desk, "the top");

    page.cdp.hold("*/ask");
    harness::land_bulk(&scratch.0, "b1199", "Landed once");
    let (held, _) = held_by_itself(&mut page);
    page.cdp
        .eval(&format!("{LIST}.scrollTop = {LIST}.scrollHeight; true"));
    page.cdp.let_go(&held);
    let (held, rows) = held_by_itself(&mut page);
    assert!(rows["at"]["row"].as_u64().unwrap() > 1000, "{rows}");
    page.cdp.let_go(&held);
    page.cdp.until(&format!(
        "{} !== null && {}.textContent.includes('Landed once')",
        item("b1199"),
        item("b1199")
    ));
    shows_the_answer(&mut page, &desk, "scrolled as the list redrew");

    harness::land_bulk(&scratch.0, "b1199", "Landed twice");
    let (held, _) = held_by_itself(&mut page);
    page.cdp.click(NAME);
    page.cdp.keys("twice");
    page.cdp.let_go(&held);
    let (held, acts) = held_ask(&mut page);
    assert_eq!(
        acts,
        json!([on(json!({ "edit": { "input": "name", "text": "twice" } }))])
    );
    let typed = format!("[{NAME}.value, document.activeElement === {NAME}]");
    assert_eq!(page.cdp.eval(&typed), json!(["twice", true]));
    page.cdp.let_go(&held);
    page.cdp
        .until("document.getElementById('counted').textContent === '1 item'");
    assert_eq!(page.cdp.eval(&typed), json!(["twice", true]));

    page.expects_wrong("ERR_CONNECTION_RESET");
    harness::land_bulk(&scratch.0, "b0007", "Landed twice over");
    let (held, _) = held_by_itself(&mut page);
    page.cdp.fail(&held, "ConnectionReset");
    page.cdp.until(AGAIN_SHOWN);
    let (held, _) = held_by_itself(&mut page);
    page.cdp.hold_no_more();
    page.cdp.let_go(&held);
    page.cdp.until(&format!(
        "!({AGAIN_SHOWN}) && document.getElementById('failed').textContent === ''"
    ));
    shows_the_answer(&mut page, &desk, "asked again by itself");
}

/// C187: a list whose store cannot be read says so with no act, in the
/// words the program refuses its ask in, Try again beside them; the words
/// go by themselves once the store reads, though nothing in it changed,
/// and the list follows the store again.
#[test]
fn a_list_whose_store_cannot_be_read_says_so_and_follows_it_once_it_reads() {
    let (scratch, desk, mut page) = opened_holding("unread", &harness::PC_STANDARD, 1000, 600);
    open_bulk(&mut page);
    shows_the_answer(&mut page, &desk, "the top");
    page.expects_wrong("500");
    let said = "document.getElementById('failed').textContent";

    harness::facts_readable(&scratch.0, false);
    page.cdp.until(AGAIN_SHOWN);
    let asked = desk.post_ask(&json!({ "address": address(&mut page) }).to_string());
    assert_eq!(asked.status, 500, "{}", asked.body);
    let refusal: Value = serde_json::from_str(&asked.body).expect("JSON");
    assert_eq!(page.cdp.eval(said), refusal["words"]);

    harness::facts_readable(&scratch.0, true);
    page.cdp
        .until(&format!("!({AGAIN_SHOWN}) && {said} === ''"));
    harness::land_bulk(&scratch.0, "b0000", "Landed after");
    page.cdp.until(&format!(
        "{} !== null && {}.textContent.includes('Landed after')",
        item("b0000"),
        item("b0000")
    ));
    shows_the_answer(&mut page, &desk, "following again");
}

/// A finder's ask that fails is said in its list, in place of the entries
/// for the words before: in the program's words where it refused the ask
/// (one spoiled on its way to it), in the page's one sentence where it did
/// not answer. Enter then picks nothing. The next ask answered takes the
/// words away, its entries in their place.
#[test]
fn a_finders_ask_that_fails_says_so_in_place_of_the_entries_before_it() {
    let (_scratch, desk, mut page) = opened_holding("unfound", &harness::PC_STANDARD, 1000, 700);
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    page.cdp
        .click(&format!("{LONE_FINDER}.querySelector('input')"));
    page.cdp.keys("li");
    let li = json!(found(&desk, "stat", "li"));
    page.cdp.until(&format!(
        "{LONE_FINDER}.querySelectorAll('[role=option]').length > 0"
    ));
    assert_eq!(listed(&mut page, LONE_FINDER).0, li);
    let list = format!("{LONE_FINDER}.querySelector('[role=listbox]')");
    let says = |page: &mut Page, words: &str| {
        page.cdp.until(&format!("{list}.textContent === {words}"));
        assert_eq!(
            page.cdp.eval(&format!(
                "[{list}.querySelectorAll('[role=option]').length, {list}.getAttribute('aria-busy')]"
            )),
            json!([0, null])
        );
    };

    page.expects_wrong("ERR_CONNECTION_RESET");
    page.cdp.hold("*/find");
    page.cdp.keys("f");
    let held = page.cdp.held();
    page.cdp.fail(&held, "ConnectionReset");
    says(&mut page, "Asker.NOT_ANSWERING");
    page.cdp.hold_no_more();
    page.cdp.keys("\r");
    page.cdp.keys("e");
    page.cdp.until(&format!(
        "{LONE_FINDER}.querySelectorAll('[role=option]').length > 0"
    ));
    assert_eq!(
        listed(&mut page, LONE_FINDER).0,
        json!(found(&desk, "stat", "life"))
    );

    page.expects_wrong("400");
    page.cdp.eval(
        "(() => { const sent = window.fetch; window.fetch = (route, made) => { \
           if (String(route) !== 'find') return sent(route, made); \
           window.fetch = sent; return sent(route, { ...made, body: 'spoiled' }); }; })()",
    );
    page.cdp.keys(" ");
    let refusal: Value = serde_json::from_str(&desk.post("find", "spoiled").body).expect("JSON");
    says(&mut page, &refusal["words"].to_string());
}

/// A click on Update is the only act a refresh needs: over a logged-in
/// mock world whose tabs were never fetched, the list holds no item, and
/// as the round lands its items are drawn, the list
/// being what the program answers at the round's end.
#[test]
fn a_click_on_update_fills_the_list_with_no_other_act() {
    let scratch = harness::scratch("fills");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    let counted = "document.getElementById('counted').textContent";
    page.cdp
        .until(&format!("{counted} === '0 items' && !{UPDATE}.disabled"));
    let standing = address(&mut page);
    page.cdp.click(UPDATE);
    page.cdp.until(&format!(
        "{UPDATE}.textContent === 'Update' && document.querySelector('#refresh [data-key=\"report\"]') !== null"
    ));
    let document = desk.ask(&json!({ "address": standing }));
    let items = document["body"]["drawn"]["items"]
        .as_u64()
        .expect("a count");
    assert!(items > 1, "the round fetched items: {document}");
    page.cdp.until(&format!("{counted} === '{items} items'"));
    assert_eq!(address(&mut page), standing, "no act was made");
    shows_the_answer(&mut page, &desk, "the round's end");
}

/// C232: a head's control refreshes its place alone and toggles nothing. A
/// tab's click fetches it, every other head left as it was; a map tab's
/// draws the offer in the program's words, and the offer's button starts it
/// and takes the offer off the page, the tab's pages under it at the end.
#[test]
fn a_heads_control_refreshes_its_place_and_a_map_tabs_offers_its_pages_first() {
    let scratch = harness::scratch("control");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    let standing = "decodeURIComponent(location.hash.slice(1))";
    let head = |id: &str| format!("document.querySelector('#body .row[data-place=\"{id}\"]')");
    let control = |id: &str| format!("{}.querySelector('.control')", head(id));
    let never = "Array.from(document.querySelectorAll('#body .row.never'), (r) => r.dataset.place)";
    let over = format!(
        "{UPDATE}.textContent === 'Update' && !{UPDATE}.disabled \
         && document.querySelector('#refresh [data-key=\"report\"]') !== null"
    );
    page.cdp.until(&format!(
        "{} !== null && !{}.disabled",
        head("dump"),
        control("dump")
    ));
    let before = page.cdp.eval(never);
    let (address, labels) = (
        page.cdp.eval(standing),
        [control("dump"), control("maps")].map(|c| page.cdp.eval(&format!("{c}.textContent"))),
    );
    assert_eq!(json!(labels), json!(["Refresh", "Refresh with pages…"]));

    page.cdp.click(&control("dump"));
    page.cdp.until(&over);
    page.cdp
        .until(&format!("!{}.classList.contains('never')", head("dump")));
    let left: Vec<&Value> = before.as_array().expect("the heads").iter().collect();
    let left: Vec<&Value> = left.into_iter().filter(|id| **id != "dump").collect();
    assert_eq!(page.cdp.eval(never), json!(left), "the others as they were");
    assert_eq!(page.cdp.eval(standing), address, "nothing toggled");

    page.cdp.until(&format!("!{}.disabled", control("maps")));
    page.cdp.click(&control("maps"));
    let offer = "document.getElementById('offer')";
    page.cdp.until(&format!(
        "!{offer}.hidden && !{offer}.querySelector('button').disabled"
    ));
    let said: Value = serde_json::from_str(&desk.get("update").body).expect("JSON");
    assert!(said.get("round").is_none(), "nothing started: {said}");
    assert_eq!(
        page.cdp.eval(&format!(
            "[{offer}.querySelector('.says').textContent, {offer}.querySelector('button').textContent]"
        )),
        json!([said["offer"]["says"], said["offer"]["button"]])
    );
    page.cdp.click(&format!("{offer}.querySelector('button')"));
    page.cdp.until(&over);
    assert_eq!(page.cdp.eval(&format!("{offer}.hidden")), true);
    page.cdp
        .until(&format!("!{}.classList.contains('never')", head("maps")));
    assert_eq!(page.cdp.eval(standing), address, "nothing toggled");
    let pages = "Array.from(document.querySelectorAll('#body .row[data-kind=\"page\"]'), \
                 (r) => [r.classList.contains('never'), r.querySelector('.control').textContent])";
    page.cdp
        .click(&format!("{}.querySelector('.name')", head("maps")));
    page.cdp.until(&format!("{pages}.length > 0"));
    let pages = page.cdp.eval(pages);
    let pages = pages.as_array().expect("the pages");
    assert!(
        pages.iter().all(|page| *page == json!([false, "Refresh"])),
        "{pages:?}"
    );
}

/// The refreshes started elsewhere as the page draws them, in its order:
/// each one's job, its lines with their keys, and its button's label and
/// whether it is disabled.
const OTHERS_DRAWN: &str = "Array.from(document.querySelectorAll('#others > .refresh'), (r) => \
    [r.dataset.job, Array.from(r.querySelectorAll('.lines > div'), (l) => [l.dataset.key, l.textContent]), \
    r.querySelector('button').textContent, r.querySelector('button').disabled])";

/// The button of the first refresh started elsewhere.
const OTHER: &str = "document.querySelector('#others button')";

/// The page, once it has drawn the refreshes started elsewhere that the
/// program's answer `body` names: each one's lines its document's texts,
/// its button Stop while it is open and Dismiss after, and the pane shown
/// only where there are any. Their documents.
fn draws_others(page: &mut Page, body: &str) -> Vec<Value> {
    let said: Value = serde_json::from_str(body).expect("JSON");
    let others = said["others"].as_array().cloned().unwrap_or_default();
    let drawn: Vec<Value> = others
        .iter()
        .map(|one| {
            let label = if one["open"] == true {
                "Stop"
            } else {
                "Dismiss"
            };
            json!([one["job_id"].to_string(), refresh_lines(one), label, false])
        })
        .collect();
    page.cdp.until(&format!(
        "JSON.stringify({OTHERS_DRAWN}) === JSON.stringify({})",
        json!(drawn)
    ));
    assert_eq!(
        page.cdp.eval("document.getElementById('others').hidden"),
        json!(others.is_empty())
    );
    others
}

/// C233 and C187: a refresh started at a terminal is drawn once the
/// program finds it, its lines the program's and its own button Stop,
/// while the bar's button is Update and can be clicked. A reading that
/// changes its lines leaves its button the node it was, focused, so a
/// press before an answer and its release after it are one click, and the
/// next is asked in the second the program says. Stop sends its job;
/// over, its button is Dismiss, the page keeps to the idle pace, and
/// Dismiss sends its job and it is gone. It is held open by a daemon that
/// sends no more after the setup (C25), and is read once before the Stop.
#[test]
fn a_refresh_started_elsewhere_is_drawn_with_a_button_of_its_own() {
    let scratch = harness::scratch("others");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    page.cdp.hold("*/update");
    // started once the readings are held, and found as a landing moves the
    // facts: read twice by the page, it would be over on the halt
    let job = harness::elsewhere(&base, "alice");
    harness::land_bulk_of(&base.join("store"), "alice", "b0000", "Landed");
    let (none, body) = answers(&mut page, &desk);
    assert_eq!(none, json!({}));
    let found = draws_others(&mut page, &body);
    assert_eq!(found.len(), 1, "{body}");
    assert_eq!(found[0]["job_id"], job, "{body}");
    page.cdp
        .eval(&format!("window.act = {OTHER}; window.act.focus(); true"));
    page.cdp.eval(COUNT_STARTS);
    page.cdp.eval(
        "(() => { window.waits = []; const wait = window.setTimeout; \
         window.setTimeout = (then, ms) => { window.waits.push(ms); return wait(then, ms); }; })()",
    );

    let (_, body) = answers(&mut page, &desk);
    let read = draws_others(&mut page, &body);
    assert!(read[0]["progress"].is_string(), "{body}");
    // the next reading in the second the program says, not at the idle pace
    page.cdp
        .until("window.waits.some((ms) => ms === 1000 || ms === 5000)");
    assert_eq!(
        page.cdp.eval("window.waits.includes(1000)"),
        json!(true),
        "an open refresh started elsewhere is read as the program says"
    );
    let same = format!("[window.act === {OTHER}, document.activeElement === window.act]");
    assert_eq!(page.cdp.eval(&same), json!([true, true]));

    page.cdp.hold("*/update/stop");
    page.cdp.hold("*/update/dismiss");
    page.cdp.click(OTHER);
    let click = held_click(&mut page);
    assert_eq!(
        (&click["params"]["request"]["url"], sent(&click)),
        (
            &json!(format!("{}update/stop", desk.root())),
            json!({ "job_id": job })
        )
    );
    assert_eq!(
        page.cdp
            .eval(&format!("[{OTHER}.disabled, {UPDATE}.disabled]")),
        json!([true, true]),
        "the buttons wait on the click's answer"
    );
    let asked = started(&mut page);
    page.cdp.hold_no_more();
    page.cdp.let_go(&click);
    page.cdp
        .until(&format!("{OTHER}.textContent === 'Dismiss'"));
    let (none, body) = reading(&desk);
    draws(&mut page, &none);
    let over = draws_others(&mut page, &body);
    assert!(over[0]["report"].is_string(), "{body}");
    reads_at_the_idle_pace(&mut page, &asked);

    page.cdp.click(OTHER);
    page.cdp.until(&format!("{OTHER} === null"));
    let (_, body) = reading(&desk);
    assert!(draws_others(&mut page, &body).is_empty(), "{body}");
}

/// What a click was refused for stands under the panes until the next click
/// through every reading that completes no login: through one that is
/// answered, one that fails and the one after it, it is the very node it
/// was, a selection in it kept. It is the program's to keep, so a page loaded again draws it.
#[test]
fn a_clicks_refusal_stands_through_readings_that_complete_no_login() {
    let (_scratch, desk, mut page) = opened_holding("refusal", &harness::PC_STANDARD, 1000, 600);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    page.cdp.hold("*/update");
    page.expects_wrong("ERR_CONNECTION_RESET");
    page.cdp.click(UPDATE);
    let click = held_round(&mut page, &desk, "POST", "update");
    page.cdp.let_go(&click);
    page.cdp.until(&format!("{REFRESH_DRAWN}.length === 1"));
    let refused = page.cdp.eval(REFRESH_DRAWN);
    assert_eq!(refused[0][0], "refused", "{refused}");
    page.cdp.eval(
        "window.line = document.querySelector('#refresh > div'); \
         getSelection().selectAllChildren(window.line); true",
    );
    for fails in [false, true, false] {
        let asked = rounds_asked(&mut page);
        let reading = held_round(&mut page, &desk, "GET", "update");
        if fails {
            page.cdp.fail(&reading, "ConnectionReset");
        } else {
            page.cdp.let_go(&reading);
        }
        after_answer(&mut page, asked);
        assert_eq!(
            page.cdp.eval(&format!(
                "[{REFRESH_DRAWN}, window.line === document.querySelector('#refresh > div'), \
                  getSelection().toString()]"
            )),
            json!([refused, true, refused[0][1]]),
            "a reading touched the refusal (it failed: {fails})"
        );
    }
    page.cdp.hold_no_more();
    page.cdp.call("Page.reload", json!({}));
    page.loaded_again();
    page.cdp.until(&format!("{REFRESH_DRAWN}.length === 1"));
    assert_eq!(page.cdp.eval(REFRESH_DRAWN), refused);
}

/// A click refused in the league the page shows: on an offer that does not
/// stand.
fn refuse(page: &mut Page, desk: &Desktop) {
    let click = json!({ "address": address(page), "offer": 0 });
    desk.post("update", &click.to_string());
}

/// The bar is the program's last answer whatever request is lost: that
/// one went unanswered is said under the lines only while the button
/// waits on an answer or a round is open, and the next reading, which the
/// page makes by itself, leaves what the program says and nothing else.
/// A lost click is never sent again. What landed while the first was lost
/// is asked for once a reading is answered, with no click. In turn are lost: the first reading
/// as the page loads; a reading with no round; a click the program never
/// got; one it refused; one it took; a reading of the open round; a
/// Stop it took; of a refresh started elsewhere, a Stop and a Dismiss it
/// took; of a login, a click the program never got, one it took and a
/// reading as it waits; an Update refused while a login waits, and the
/// reading that finds that login succeeded, after which the refusal is
/// gone; and a finder's ask, which is no request of the bar's. Each
/// refresh is held open by a daemon that sends no more after the setup
/// (C25), and is read once before its Stop; the login that succeeds is
/// another daemon's, which sends.
#[test]
fn the_bar_is_the_programs_last_answer_whichever_request_is_lost() {
    let scratch = harness::scratch("lost");
    let base = scratch.0.clone();
    let mut daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank_holding(&harness::profile_of(&scratch));
    size(&mut page, 1000, 600);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{UPDATE}.disabled"));
    page.expects_wrong("ERR_CONNECTION_RESET");
    // not `*/update*`: the reload asks for the script `update.js` too
    page.cdp.hold("*/update");
    page.cdp.hold("*/update/stop");
    page.cdp.hold("*/update/dismiss");
    let none = json!({});

    page.cdp.call("Page.reload", json!({}));
    let first = held_round(&mut page, &desk, "GET", "update");
    page.cdp.fail(&first, "ConnectionReset");
    unanswered(&mut page, &none, ["Update", "disabled"]);
    // what lands before the reading that recovers is asked for with it
    page.cdp.until("Asker.current()");
    page.cdp.eval(COUNT_STARTS);
    harness::land_bulk_of(&base.join("store"), "alice", "b0000", "Landed");
    assert_eq!(asks_started(&mut page), 0, "no reading said it yet");
    assert_eq!(answers(&mut page, &desk).0, none);
    page.cdp.until("window.asks === 1");

    let idle = held_round(&mut page, &desk, "GET", "update");
    let asked = rounds_asked(&mut page);
    page.cdp.fail(&idle, "ConnectionReset");
    after_answer(&mut page, asked);
    draws(&mut page, &none);
    assert_eq!(answers(&mut page, &desk).0, none);

    page.cdp.eval("window.started = []; true");
    page.cdp.click(UPDATE);
    let click = held_click(&mut page);
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &none, ["Update", "disabled"]);
    assert_eq!(
        started(&mut page),
        json!(["POST update", "GET update"]),
        "a lost click is followed by a reading, at once"
    );
    assert_eq!(answers(&mut page, &desk).0, none);

    page.cdp.click(UPDATE);
    let click = held_click(&mut page);
    refuse(&mut page, &desk);
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &none, ["Update", "disabled"]);
    let (refused, _) = answers(&mut page, &desk);
    assert!(refused["refused"].is_string(), "{refused}");

    page.cdp.click(UPDATE);
    let click = held_click(&mut page);
    desk.post("update", &sent(&click).to_string());
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &refused, ["Update", "disabled"]);
    let (open, body) = answers(&mut page, &desk);
    assert_eq!(open["open"], true, "{open}");

    let read = held_round(&mut page, &desk, "GET", "update");
    page.cdp.fail(&read, "ConnectionReset");
    unanswered(&mut page, &open, ["Stop", "enabled"]);
    let read = held_round(&mut page, &desk, "GET", "update");
    page.cdp.fulfil(&read, "application/json", body.as_bytes());
    draws(&mut page, &open);

    page.cdp.click(UPDATE);
    let click = held_click(&mut page);
    desk.post("update/stop", &sent(&click).to_string());
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &open, ["Stop", "disabled"]);
    let (end, _) = answers(&mut page, &desk);
    assert_eq!(
        (&end["job_id"], &end["open"]),
        (&open["job_id"], &json!(false)),
        "{end}"
    );

    // a refresh started elsewhere, found as a landing moves the facts
    harness::elsewhere(&base, "alice");
    harness::land_bulk_of(&base.join("store"), "alice", "b0000", "Landed again");
    let (_, body) = answers(&mut page, &desk);
    assert_eq!(draws_others(&mut page, &body).len(), 1, "{body}");
    let read = held_round(&mut page, &desk, "GET", "update");
    page.cdp.fail(&read, "ConnectionReset");
    unanswered(&mut page, &end, ["Update", "enabled"]);
    let (_, body) = answers(&mut page, &desk);
    draws_others(&mut page, &body);
    for (label, over) in [("Stop", 1), ("Dismiss", 0)] {
        page.cdp.click(OTHER);
        let click = held_click(&mut page);
        let route = click["params"]["request"]["url"].as_str().expect("a url");
        let route = route.strip_prefix(&desk.root()).expect("under the root");
        desk.post(route, &sent(&click).to_string());
        page.cdp.fail(&click, "ConnectionReset");
        unanswered(&mut page, &end, ["Update", "disabled"]);
        assert_eq!(
            page.cdp
                .eval(&format!("[{OTHER}.textContent, {OTHER}.disabled]")),
            json!([label, true])
        );
        let (_, body) = answers(&mut page, &desk);
        assert_eq!(draws_others(&mut page, &body).len(), over, "{body}");
    }

    // a login: a click the program never got, one it took, and a reading as
    // it waits
    page.cdp.hold("*/login");
    page.cdp.click(SIGN_IN);
    let click = held_click(&mut page);
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &end, ["Update", "disabled"]);
    let (_, body) = answers(&mut page, &desk);
    assert_eq!(draws_login(&mut page, &body), Value::Null);
    page.cdp.click(SIGN_IN);
    let click = held_click(&mut page);
    desk.post("login", &sent(&click).to_string());
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &end, ["Update", "disabled"]);
    let (_, body) = answers(&mut page, &desk);
    assert_eq!(draws_login(&mut page, &body)["pending"], true, "{body}");
    let read = held_round(&mut page, &desk, "GET", "update");
    page.cdp.fail(&read, "ConnectionReset");
    unanswered(&mut page, &end, ["Update", "enabled"]);
    draws_login(&mut page, &body);
    // an answer with no login in it, as after an Update accepted: gone
    let read = held_round(&mut page, &desk, "GET", "update");
    let mut cleared: Value = serde_json::from_str(&body).expect("JSON");
    let login = cleared.as_object_mut().expect("an object");
    login.shift_remove("login").expect("the login");
    let cleared = cleared.to_string();
    page.cdp
        .fulfil(&read, "application/json", cleared.as_bytes());
    draws_login(&mut page, &cleared);
    let (_, body) = answers(&mut page, &desk);
    draws_login(&mut page, &body);
    let login = draws_login(&mut page, &body);
    let link = login["link"].as_str().expect("a link");
    harness::deny(link.strip_prefix("To log in, open: ").expect("its words"));
    let deadline = std::time::Instant::now() + harness::HANG;
    loop {
        let (_, body) = answers(&mut page, &desk);
        if draws_login(&mut page, &body)["pending"] == false {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{body}");
    }

    // an Update refused while a login waits, and the reading that finds
    // the login succeeded: a later answer, which takes the refusal away
    harness::acq(&base, &["daemon", "stop"]);
    daemon.wait_exit(harness::HANG);
    let _sends = harness::daemon(&base, &[]);
    page.cdp.click(SIGN_IN);
    let click = held_click(&mut page);
    let body = desk.post("login", &sent(&click).to_string()).body;
    page.cdp.fulfil(&click, "application/json", body.as_bytes());
    let login = draws_login(&mut page, &body);
    page.cdp.click(UPDATE);
    let click = held_click(&mut page);
    refuse(&mut page, &desk);
    page.cdp.fail(&click, "ConnectionReset");
    unanswered(&mut page, &end, ["Update", "disabled"]);
    let (refused, body) = answers(&mut page, &desk);
    assert!(refused["refused"].is_string(), "{refused}");
    assert_eq!(draws_login(&mut page, &body)["pending"], true, "{body}");
    let link = login["link"].as_str().expect("a link");
    let link = link.strip_prefix("To log in, open: ").expect("its words");
    harness::approve(link, Some("alice"));
    let read = held_round(&mut page, &desk, "GET", "update");
    let deadline = std::time::Instant::now() + harness::HANG;
    while serde_json::from_str::<Value>(&reading(&desk).1).expect("JSON")["login"]["pending"]
        == true
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the login did not end"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    page.cdp.fail(&read, "ConnectionReset");
    unanswered(&mut page, &refused, ["Update", "enabled"]);
    let (said, body) = answers(&mut page, &desk);
    assert!(said.get("refused").is_none(), "{said}");
    let login = draws_login(&mut page, &body);
    assert_eq!(login["pending"], false, "{login}");
    let ended = login["ended"].as_str().expect("its end");
    assert!(
        ended.contains("alice"),
        "a login that fails names no one: {ended}"
    );

    // a finder's ask, said where its entries would be and nowhere else
    page.cdp.click(STATS);
    page.cdp
        .until(&format!("{LONE_FINDER} !== null && !{LONE_FINDER}.hidden"));
    page.cdp.hold("*/find");
    page.cdp
        .click(&format!("{LONE_FINDER}.querySelector('input')"));
    page.cdp.keys("li");
    let find = page.cdp.held();
    assert_eq!(
        find["params"]["request"]["url"],
        json!(format!("{}find", desk.root()))
    );
    page.cdp.fail(&find, "ConnectionReset");
    page.cdp.until(&format!(
        "{LONE_FINDER}.querySelector('[role=listbox]').textContent === Asker.NOT_ANSWERING"
    ));
    draws(&mut page, &end);
}

/// Whose items the bar says these are, as a person sees it.
const NAMED: &str = "document.getElementById('account').innerText";

/// The bar's last button.
const SIGN_IN: &str = "document.getElementById('signin')";

/// The page, once it has drawn the login the program's answer `body`
/// says: the account the window stands in named in the bar, nothing with
/// none; its lines the login's texts in their order, then that no account
/// stands, where the answer says so; its button Sign in, or Sign in
/// again once an account stands, off exactly while the login waits. The login's document, null where there is none.
fn draws_login(page: &mut Page, body: &str) -> Value {
    let said: Value = serde_json::from_str(body).expect("JSON");
    let login = said["login"].clone();
    let mut lines = match login.is_null() {
        true => json!([]),
        false => refresh_lines(&login),
    };
    if let Some(nobody) = said.get("nobody") {
        lines
            .as_array_mut()
            .expect("the lines")
            .push(json!(["nobody", nobody]));
    }
    let waits = login["pending"] == true;
    let signs = match said["account"].is_null() {
        true => "Sign in",
        false => "Sign in again",
    };
    let hidden = lines.as_array().is_some_and(Vec::is_empty);
    page.cdp.until(&format!(
        "JSON.stringify([Array.from(document.querySelectorAll('#login > div'), \
         (l) => [l.dataset.key, l.textContent]), {SIGN_IN}.textContent, {SIGN_IN}.disabled, \
         document.getElementById('login').hidden]) === JSON.stringify({})",
        json!([lines, signs, waits, hidden])
    ));
    let named = said["account"].as_str().unwrap_or_default();
    assert_eq!(page.cdp.eval(NAMED), named, "{body}");
    login
}

/// C187, and C13's login in the window: with no account on disk the page
/// shows Sign in, why, and nothing else to click. A click draws the
/// login's lines, the link among them as text, a control of no kind, and
/// the button is off while the login waits; once it is approved, the page
/// draws the account's first run with no other act and says who signed in.
/// The page of the login is never opened in this one, which stands at its own
/// address. A window over the account with its file of prices gone shows the
/// same, and says that; and so does one over two accounts with none named,
/// which says it of the one whose file is gone, and whose bar then names the
/// one that signed in, and still does once the other has signed in too.
#[test]
fn sign_in_is_all_a_window_with_no_account_shows_until_an_account_signs_in() {
    let scratch = harness::scratch("signpage");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    size(&mut page, 700, 600);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{SIGN_IN}.disabled"));
    let (_, body) = reading(&desk);
    draws_login(&mut page, &body);
    // under the bar, since there are no panes to stand under
    const UNDER_THE_BAR: &str = "(() => { const at = document.getElementById('login').getBoundingClientRect(); \
         return at.height > 0 && at.bottom <= innerHeight \
           && at.top === document.getElementById('bar').getBoundingClientRect().bottom; })()";
    assert_eq!(page.cdp.eval(UNDER_THE_BAR), true);
    const REACHED: &str = "Array.from(document.querySelectorAll('button, select, input, a, [tabindex]'))\
        .filter((n) => n.getClientRects().length > 0).map((n) => n.id)";
    assert_eq!(page.cdp.eval(REACHED), json!(["signin"]));
    assert_eq!(
        page.cdp
            .eval("document.getElementById('failed').textContent"),
        "",
        "an ask with no account to ask over is no failure"
    );
    let fits = "document.documentElement.scrollWidth <= innerWidth \
        && document.getElementById('login').scrollWidth <= document.getElementById('login').clientWidth";
    assert_eq!(page.cdp.eval(fits), true);

    page.cdp.click(SIGN_IN);
    page.cdp
        .until("document.querySelectorAll('#login > [data-key=link]').length === 1");
    let (_, body) = reading(&desk);
    let login = draws_login(&mut page, &body);
    assert_eq!(login["pending"], true, "{login}");
    assert_eq!(
        page.cdp.eval(REACHED),
        json!(["signin"]),
        "the link is text"
    );
    assert_eq!(page.cdp.eval(fits), true, "the link wraps");
    assert_eq!(page.cdp.eval(UNDER_THE_BAR), true);
    let link = login["link"].as_str().expect("a link");
    let link = link.strip_prefix("To log in, open: ").expect("its words");
    harness::approve(link, Some(NEWCOMER));
    // its first run, drawn alone (`first.rs`)
    page.cdp
        .until("document.getElementById('first').getClientRects().length > 0");
    let (_, body) = reading(&desk);
    let login = draws_login(&mut page, &body);
    let ended = login["ended"].as_str().expect("its end");
    assert!(ended.contains(NEWCOMER), "{ended}");
    assert_eq!(page.cdp.eval(NAMED), NEWCOMER);
    assert_eq!(page.cdp.eval("location.href.split('#')[0]"), desk.root());

    leave(&mut page);
    drop(desk);
    let world = base.join("store").join("mock");
    let index = acquisition_store::Index::load(&world).expect("the accounts");
    let uuid = index.entries()[0].uuid.clone().expect("an id");
    let file = acquisition_store::annotations_path(&world, &uuid);
    for left in acquisition_store::backup::standing(&file) {
        std::fs::remove_file(left).expect("removing the file");
    }
    let desk = harness::start_with(harness::exe(), &base, &[]);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{SIGN_IN}.disabled"));
    let (_, body) = reading(&desk);
    assert!(body.contains("were not found in this store"), "{body}");
    draws_login(&mut page, &body);
    assert_eq!(page.cdp.eval(REACHED), json!(["signin"]));
    assert_eq!(page.cdp.eval(fits), true);

    leave(&mut page);
    drop(desk);
    harness::login(&harness::acq_exe(), &base, Some("bob"), &[]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    page.navigate(&desk.url);
    page.cdp.until(&format!("!{SIGN_IN}.disabled"));
    let (_, body) = reading(&desk);
    draws_login(&mut page, &body);
    let why = "document.querySelector('#login > [data-key=nobody]').innerText";
    let why = page.cdp.eval(why);
    let lost = format!("of {NEWCOMER} were not found in this store");
    assert!(why.as_str().is_some_and(|why| why.contains(&lost)), "{why}");
    assert_eq!(page.cdp.eval(NAMED), "");
    assert_eq!(page.cdp.eval(REACHED), json!(["signin"]));
    for user in ["bob", NEWCOMER] {
        page.cdp.click(SIGN_IN);
        page.cdp
            .until("document.querySelectorAll('#login > [data-key=link]').length === 1");
        let (_, body) = reading(&desk);
        let login = draws_login(&mut page, &body);
        let link = login["link"].as_str().expect("a link");
        let link = link.strip_prefix("To log in, open: ").expect("its words");
        harness::approve(link, Some(user));
        page.cdp
            .until("document.querySelectorAll('#login > [data-key=ended]').length === 1");
        let (_, body) = reading(&desk);
        let login = draws_login(&mut page, &body);
        let ended = login["ended"].as_str().expect("its end");
        assert!(ended.contains(user), "{ended}");
        assert_eq!(page.cdp.eval(NAMED), "bob", "{user} signed in");
    }
    drop(page);
}

/// The page, once it says a request went unanswered: that sentence alone
/// under the lines of `document`, the last answer, and its button.
fn unanswered(page: &mut Page, document: &Value, button: [&str; 2]) {
    let mut lines = refresh_lines(document);
    lines.as_array_mut().expect("the lines").push(json!([
        "unanswered",
        "The window's program is not answering: it may have been stopped."
    ]));
    page.cdp.until(&format!(
        "JSON.stringify({REFRESH_DRAWN}) === JSON.stringify({lines})"
    ));
    assert_eq!(
        page.cdp.eval(&format!(
            "[{UPDATE}.textContent, {UPDATE}.disabled ? 'disabled' : 'enabled']"
        )),
        json!(button)
    );
}

/// The page's next ask of the refresh, a reading, answered with the
/// program's own ([`reading`]), which the page then draws.
fn answers(page: &mut Page, desk: &Desktop) -> (Value, String) {
    let held = held_round(page, desk, "GET", "update");
    let (said, body) = reading(desk);
    page.cdp.fulfil(&held, "application/json", body.as_bytes());
    draws(page, &said);
    (said, body)
}
