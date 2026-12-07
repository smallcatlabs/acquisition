`55be5436` addresses all six findings from `d2d23e55` on static inspection. The fix round’s gate condition remains open.

- **P2 · Shape 10 · [desktop window test:719](./crates/acquisition-desktop/tests/window.rs#L719) and [window list test:561](./crates/acquisition-window/tests/list.rs#L561).** The tests pin the search crate’s exact price-order phrase again at two adapter layers. Rewording “smallest first” would fail both tests even if a client click on Price still selected ascending order and the tooltip displayed the document’s phrase verbatim. Have the window test compare against `OrderWord::said` for the expected direction. In the desktop test, require a populated document field and compare the tooltip to that field.
- **P3 · Shapes 1 and 3 · [fixture documentation:526](./crates/acquisition-search/tests/common/mod.rs#L526), [pagination test:218](./crates/acquisition-search/tests/next.rs#L218), and [place-order test:1961](./crates/acquisition-search/tests/rows.rs#L1961).** Three comments contradict the fixture and its expected answers. It contains thirteen items, `p6` and `p7` land on pages six and seven at two rows per page, and descending place order puts `maps / A` before the `Maps` pages. Describe the properties the tests hold: each unread marker follows its row, and each parent comparison settles before its children in either direction.
- **P3 · Shape 1 · `55be5436` commit message, opening paragraph.** “Each finding was reproduced by a failing test” includes the obsolete column documentation and the sitting reference, but the commit describes only prose edits for those two findings. Limit the reproduction claim to the behavioral findings for which the message identifies a failing test.

**Not verified:** The gate, test counts, generated-suite seeds, and runtime browser behavior. The requested review was read-only.

**Nitpicks:** The inaccurate test comments and the commit-message overclaim. The duplicated wording assertions affect routine maintenance.

**Brief, plan, and prompt:** No change needed for this fix-round review.
