// The drawer: a document in, the DOM out (`page.rs`, each script owns
// one thing). Every text is set as text and every value as an attribute
// or a property, never as markup. It decides nothing a document does not
// say: what is drawn is the document's, and how it looks the stylesheet's.
//
// An answer may come with no act of the person's, as a refresh lands, so
// what it does not change is not touched: a press and its release fall on
// one node, and a selection, a focus or the art in one stays. What is
// drawn whole from a part of a document stands while that part is equal
// (`kept`). What a person types or clicks in (a group's heading, an input,
// a stat line, a finder, a search's tab) is built once, held by the key or
// the name the document gives it and never moved. An input's text is
// written only where it differs and no edit of it waits (the asker says
// which, `editing`), and a group is not built again while an edit in it
// waits.
//
// The one focus moved is to the first input of a stat line a pick added
// (`expectPick`), since the finder that held it may be gone with the
// answer; and the list is scrolled only to a row the answer reveals that
// is out of view.
//
// What the page holds between documents is one search's: a document for
// another lets go of it all (`letGo`). A form that makes no query says its
// refusal under the line of the input it names, and dims the rows the page
// keeps.
'use strict';

const Drawer = (() => {
  const $ = (id) => document.getElementById(id);
  // the most characters a box a person types or pastes in takes: far above
  // any query written by hand, and far below the 2 MiB past which the
  // listener refuses a request before the program reads it, whose answer
  // would then be none of the program's
  const TYPED = 20000;
  const make = (tag, className, text) => {
    const el = document.createElement(tag);
    if (tag === 'input' || tag === 'textarea') el.maxLength = TYPED;
    if (tag === 'button') el.type = 'button';
    if (className) el.className = className;
    if (text !== undefined && text !== null) el.textContent = text;
    return el;
  };

  // what each node drawn whole from a part of a document was drawn from,
  // as text
  let drawnFrom = new WeakMap();
  // the list's key, and the rows held under it, by their index
  let key = null;
  let rows = 0;
  const held = new Map();
  // the form's groups as built, by their names: a group's heading, the
  // lines under it and what they drew; and each input drawn, by its name
  const groups = new Map();
  const inputs = new Map();
  // the stat section as built: each stat group by its key, and whether
  // the next stat line built is a pick's
  const statGroups = new Map();
  let picked = false;
  // the finder after the list's heads, once built
  let columns = null;
  // the key of the search all the above is of; the searches' tabs as
  // built, by their keys
  let search = null;
  const tabs = new Map();

  // whether `el` was last drawn from a part equal to `part`, which it is
  // taken as drawn from now on
  function kept(el, part) {
    const text = JSON.stringify(part);
    if (drawnFrom.get(el) === text) return true;
    drawnFrom.set(el, text);
    return false;
  }

  function rowHeight() {
    return parseFloat(getComputedStyle($('list')).getPropertyValue('--row')) || 22;
  }

  // the view of the list: the first row in it, how many rows it shows a
  // part of, how many it shows whole (a page), and the row's height. A
  // list not laid out (the league's chooser stands in its place) has no
  // height of its own: its view is the height its pane will give it, less
  // a row for the heads, so the rows wanted as a league is chosen fill it
  function view() {
    const list = $('list');
    const h = rowHeight();
    const height = list.hidden
      ? Math.max(h, $('list-pane').clientHeight - h)
      : Math.max(h, list.clientHeight - $('heads').offsetHeight);
    const first = Math.floor(list.scrollTop / h);
    const shown = Math.ceil((list.scrollTop + height) / h) - first;
    return { first, shown, page: Math.max(1, Math.floor(height / h)), h, height };
  }

  function bar(doc) {
    const select = $('league');
    if (!kept(select, doc.leagues.map((league) => league.says))) {
      select.replaceChildren();
      const none = make('option', null, 'Choose a league');
      none.disabled = true;
      select.append(none);
      for (const league of doc.leagues) {
        const option = make('option');
        option.dataset.realm = league.realm;
        option.dataset.name = league.name;
        select.append(option);
      }
    }
    // the one shown is its name alone, which is all the bar has room for;
    // what it holds is said by a pointer resting on it
    doc.leagues.forEach((league, at) => {
      const words = league.shown ? league.says : `${league.says} · ${league.holds}`;
      const option = select.options[at + 1];
      if (option.textContent !== words) option.textContent = words;
    });
    const shown = doc.leagues.findIndex((league) => league.shown) + 1;
    if (select.selectedIndex !== shown) select.selectedIndex = shown;
    select.title = doc.leagues[shown - 1]?.holds ?? '';
    if ($('by').value !== doc.by) $('by').value = doc.by;
    searches(doc);
  }

  // how long ago `at` was, in seconds since 1970, by this computer's clock
  function ago(at) {
    const minutes = Math.floor((Date.now() / 1000 - at) / 60);
    if (minutes < 1) return 'just now';
    if (minutes < 60) return `${minutes} min ago`;
    if (minutes < 48 * 60) return `${Math.floor(minutes / 60)} h ago`;
    return `${Math.floor(minutes / (24 * 60))} days ago`;
  }

  // a node that says how long ago `at` was, after `says`, and goes on
  // saying it while it stands on the page
  function aged(says, at) {
    const el = make('span', 'aged', ago(at));
    if (says !== '') el.prepend(`${says} `);
    el.dataset.at = String(at);
    el.title = new Date(at * 1000).toLocaleString();
    return el;
  }

  setInterval(() => {
    for (const el of document.querySelectorAll('.aged')) {
      const words = ago(Number(el.dataset.at));
      if (el.lastChild.data !== words) el.lastChild.data = words;
    }
  }, 20000);

  // a search's tab as first built: its name, its count, and the control
  // that closes it. The tab is a control the Tab key reaches
  function tab(drawn) {
    const made = { el: make('span', 'search'), name: make('span', 'name'), count: make('span', 'count'),
      close: make('button', 'close', '×'), box: null };
    made.el.dataset.search = drawn.key;
    made.el.tabIndex = 0;
    made.el.setAttribute('role', 'tab');
    made.el.append(made.name, made.count, made.close);
    return made;
  }

  // the searches' tabs, as the document draws them (the control that
  // adds one is the page's own, after them): the count of matches
  // stands on the shown tab alone, where its search draws a list
  function searches(doc) {
    const drawn = doc.body.drawn;
    settle($('searches'), doc.searches.map((one) => {
      let made = tabs.get(one.key);
      if (!made) {
        made = tab(one);
        tabs.set(one.key, made);
      }
      made.el.classList.toggle('shown', one.shown);
      made.el.setAttribute('aria-selected', String(one.shown));
      made.name.textContent = one.name;
      made.el.title = `${one.name}\nDouble-click the name, or press F2, to rename this search.`;
      made.close.title = `Close ${one.name}`;
      made.close.setAttribute('aria-label', `Close ${one.name}`);
      made.count.textContent = one.shown && drawn ? `[${drawn.items}]` : '';
      made.count.hidden = made.count.textContent === '';
      return made.el;
    }));
    forget(tabs, doc.searches);
  }

  // all the page holds of the search it drew let go, as a document for
  // another is drawn
  function letGo() {
    for (const el of held.values()) el.remove();
    held.clear();
    key = null;
    rows = 0;
    $('spacer').style.height = '0px';
    $('list').scrollTop = 0;
    for (const old of $('heads').querySelectorAll(':scope > .head')) old.remove();
    drawnFrom.delete($('heads'));
    card(null);
    unlisted();
    delete $('card').dataset.frame;
    $('counted').textContent = '';
    $('query').textContent = '';
    says([]);
    for (const finder of document.querySelectorAll('[data-finder]')) Finder.empty(finder);
    for (const made of statGroups.values()) made.el.remove();
    statGroups.clear();
    for (const built of groups.values()) {
      if (!built.stats) continue;
      for (const name of built.stats.names) inputs.delete(name);
      built.stats.names = new Set();
    }
    picked = false;
  }

  // a group as first built: its heading, where it has one, and no line,
  // drawn neither open nor closed
  function build(group) {
    const section = make('section', 'group');
    const built = { heading: null, mark: null, lines: make('div', 'lines'), open: null, names: new Set() };
    if (group.title !== undefined) {
      built.heading = make('button', 'heading');
      built.heading.dataset.group = group.group;
      built.mark = make('span', 'mark');
      built.heading.append(built.mark, make('span', null, group.title));
      section.append(built.heading);
    }
    section.append(built.lines);
    $('form').append(section);
    return built;
  }

  // an input's control, as the document draws it, labelled for its line
  function control(input, label) {
    let el;
    if (input.control === 'choice') {
      el = choice(null, label, input.choices);
    } else if (input.control === 'query') {
      el = make('textarea');
      el.rows = 3;
      el.spellcheck = false;
    } else {
      el = make('input');
      el.type = 'text';
      if (input.control === 'number') {
        el.inputMode = 'decimal';
        el.className = 'number';
      }
    }
    if (input.part) el.placeholder = input.part;
    el.dataset.input = input.name;
    el.setAttribute('aria-label', input.part ? `${label} ${input.part}` : label);
    return el;
  }

  // a group's lines built again, for the inputs `fill` puts in them
  function lines(built, group) {
    for (const name of built.names) inputs.delete(name);
    built.names = new Set();
    built.lines.replaceChildren(...group.lines.map((line) => {
      const row = make('div', 'line');
      row.append(make('label', null, line.label), make('div', 'inputs'), make('p', 'told'));
      return row;
    }));
  }

  // the children of `into` made `nodes`, in order: one that is gone is
  // removed, a new one put at its place, and one that stays is not moved
  function settle(into, nodes) {
    const wanted = new Set(nodes);
    for (const child of Array.from(into.children)) {
      if (!wanted.has(child)) child.remove();
    }
    nodes.forEach((node, at) => {
      if (into.children[at] !== node) into.insertBefore(node, into.children[at] || null);
    });
  }

  // what was built under each key, kept for the keys the document still
  // draws and no other. It is the document that says what is held: a
  // node just built stands in no page yet, so where a node stands says
  // nothing of whether it is still drawn
  function forget(built, drawn) {
    const keys = new Set(drawn.map((one) => one.key));
    for (const key of Array.from(built.keys())) {
      if (!keys.has(key)) built.delete(key);
    }
  }

  // the line `line` drawn in `row`, its own inputs the first in it: each
  // held by its name, which `seen` gains, and its text set where no edit
  // of it waits; and what the line is told, which marks one that does not
  // run
  function fill(row, line, label, editing, seen) {
    const { inputs: drawn, told } = line;
    const off = told !== undefined && !told.runs;
    settle(row.querySelector('.inputs'), drawn.map((input) => {
      let el = inputs.get(input.name);
      if (!el) {
        el = control(input, label);
        inputs.set(input.name, el);
      }
      if (!editing.has(input.name) && el.value !== input.text) el.value = input.text;
      el.classList.toggle('fault', off);
      seen.add(input.name);
      return el;
    }));
    row.classList.toggle('off', off);
    row.querySelector('.told').textContent = told ? told.words.join(' ') : '';
  }

  // a control that removes what `data` names, by the act's own key
  const remover = (data, label) => {
    const button = make('button', 'remove', '×');
    Object.assign(button.dataset, data);
    button.title = `Remove ${label}`;
    button.setAttribute('aria-label', `Remove ${label}`);
    return button;
  };

  // a finder of `kind` as first built: a box and its list, which the
  // finder's own script fills (`find.js`); a stat finder's pick names the
  // stat group it stands in
  function finder(kind, words, group) {
    const el = make('div', 'finder');
    el.dataset.finder = kind;
    if (group !== undefined) el.dataset.group = group;
    const box = make('input');
    box.type = 'text';
    box.placeholder = `${words}…`;
    box.setAttribute('aria-label', words);
    const list = make('div', 'found');
    list.setAttribute('role', 'listbox');
    el.append(box, list);
    return el;
  }

  // a choice among `listed`, each a value and its words
  function choice(className, label, listed) {
    const select = make('select', className);
    select.setAttribute('aria-label', label);
    for (const [value, words] of listed) {
      const option = make('option', null, words);
      option.value = value;
      select.append(option);
    }
    return select;
  }

  // a stat group as first built
  function statGroup(group, section) {
    const made = {
      el: make('div', 'stat-group'), kind: choice('kind', 'Group type', section.kinds),
      lines: make('div', 'stat-lines'), rows: new Map(),
    };
    made.el.dataset.key = group.key;
    made.kind.dataset.group = group.key;
    const head = make('div', 'stat-head');
    head.append(made.kind, make('div', 'inputs'), remover({ line: group.key }, 'the group'));
    made.el.append(head, make('p', 'told'), made.lines, finder('stat', 'Add a stat', group.key));
    return made;
  }

  // a stat's line as first built
  function statLine(line) {
    const row = make('div', 'line stat');
    row.dataset.key = line.key;
    const label = make('label', null, line.label);
    label.title = line.label;
    if (line.category) label.append(make('span', 'category', line.category));
    row.append(label, make('div', 'inputs'), remover({ line: line.key }, line.label), make('p', 'told'));
    return row;
  }

  // the stat section, as the document draws it (the header): none where
  // its group stands closed
  function stats(built, section, editing) {
    if (!section) {
      if (built.stats) built.stats.el.hidden = true;
      return;
    }
    if (!built.stats) {
      const adder = choice('adder', 'Add a stat group', [['', 'Add a group…'], ...section.kinds]);
      built.stats = {
        el: make('div', 'stats'), list: make('div', 'stat-groups'), finder: finder('stat', 'Add a stat'),
        names: new Set(),
      };
      built.stats.el.append(built.stats.list, adder, built.stats.finder);
      built.lines.after(built.stats.el);
    }
    built.stats.el.hidden = false;
    built.stats.finder.hidden = !section.finder;
    const seen = new Set();
    const fresh = [];
    settle(built.stats.list, section.groups.map((group) => {
      let made = statGroups.get(group.key);
      if (!made) {
        made = statGroup(group, section);
        statGroups.set(group.key, made);
      }
      if (made.kind.value !== group.kind) made.kind.value = group.kind;
      fill(made.el, group, 'Group', editing, seen);
      settle(made.lines, group.lines.map((line) => {
        let row = made.rows.get(line.key);
        if (!row) {
          row = statLine(line);
          made.rows.set(line.key, row);
          fresh.push(row);
        }
        fill(row, line, line.label, editing, seen);
        return row;
      }));
      forget(made.rows, group.lines);
      return made.el;
    }));
    forget(statGroups, section.groups);
    // an input the section no longer draws is no input of the page
    for (const name of built.stats.names) {
      if (!seen.has(name)) inputs.delete(name);
    }
    built.stats.names = seen;
    // a line a pick added takes the focus in its first input
    if (picked && fresh.length > 0) {
      const first = fresh[0].querySelector('.inputs > *');
      if (first) first.focus();
      picked = false;
    }
  }

  function form(doc, editing) {
    for (const group of doc.form) {
      let built = groups.get(group.group);
      if (!built) {
        built = build(group);
        groups.set(group.group, built);
      }
      if (group.stats !== undefined || built.stats) stats(built, group.stats, editing);
      if (group.open !== built.open) {
        // an edit of one of its inputs waits: the group stands as it is
        // until that edit's answer
        if (Array.from(built.names).some((name) => editing.has(name))) continue;
        lines(built, group);
        built.open = group.open;
      }
      if (built.heading) {
        built.heading.setAttribute('aria-expanded', String(group.open));
        built.mark.textContent = group.open ? '▾' : '▸';
      }
      const rows = built.lines.querySelectorAll(':scope > .line');
      group.lines.forEach((line, at) => fill(rows[at], line, line.label, editing, built.names));
    }
    let refusal = $('form').querySelector('.refusal');
    if (!refusal) {
      refusal = make('div', 'refusal');
      $('form').append(refusal);
    }
    const refused = doc.body.refused;
    refusal.replaceChildren();
    if (refused) {
      refusal.append(make('p', null, refused.error.message));
      for (const reading of refused.error.readings || []) {
        refusal.append(make('code', null, reading));
      }
      // under the line that holds the input refused, or the head of the
      // stat group whose own bound it is
      const at = inputs.get(refused.input);
      if (at) at.closest('.line, .stat-head').after(refusal);
    }
    refusal.hidden = !refused;
  }

  // the list's columns: a document with no list keeps the heads of the
  // rows the page keeps. The heads before the finder are drawn anew; the
  // finder stays where it was built
  function heads(doc) {
    if (!doc.body.drawn) return;
    const drawn = doc.body.drawn.list.columns;
    const into = $('heads');
    if (!columns) {
      columns = finder('value', 'Add a column');
      into.append(columns);
    }
    if (kept(into, drawn)) return;
    $('list').style.setProperty('--rest', String(Math.max(0, drawn.length - 2)));
    for (const old of into.querySelectorAll(':scope > .head')) old.remove();
    columns.before(...drawn.map((column) => {
      const head = make('span', column.orders ? 'head orders' : 'head');
      head.append(make('span', 'words', column.head));
      // beside the words, so it stands however short they are cut
      if (column.ordered) head.append(make('span', 'arrow', column.ordered === 'asc' ? '▲' : '▼'));
      head.title = column.said;
      head.dataset.column = column.name;
      if (column.added !== undefined) {
        head.classList.add('added');
        head.append(remover({ column: column.added }, `the column ${column.head}`));
      }
      return head;
    }));
  }

  function row(drawn) {
    const { row: at, depth } = drawn.head ?? drawn.item;
    const el = make('div');
    el.dataset.row = String(at);
    el.style.top = `${at * rowHeight()}px`;
    el.style.setProperty('--depth', String(depth));
    if (drawn.head) {
      const head = drawn.head;
      el.className = 'row place';
      if (head.place !== '') el.dataset.place = head.place;
      if (head.kind) el.dataset.kind = head.kind;
      if (head.never_fetched) el.classList.add('never');
      const mark = head.open === true ? '▾' : head.open === false ? '▸' : '';
      const name = make('span', 'name', head.name);
      name.title = head.hint ?? head.name;
      el.append(make('span', 'mark', mark), name);
      if (head.beside !== undefined) el.append(make('span', 'beside', `(${head.beside})`));
      el.append(make('span', 'count', head.counted));
      if (head.fetched !== undefined) el.append(aged('', head.fetched));
      if (head.control) {
        // clickable once the bar says so (`update.js`)
        const control = make('button', 'control', head.control.label);
        control.disabled = true;
        control.dataset.fetch = head.control.fetch;
        const beside = head.beside === undefined ? '' : ` (${head.beside})`;
        control.setAttribute('aria-label', `${head.control.label}: ${head.name}${beside}`);
        el.append(control);
      }
    } else {
      const item = drawn.item;
      el.className = 'row item';
      el.dataset.id = item.id;
      if (item.rarity) el.dataset.rarity = item.rarity;
      // a cell its column cuts short shows its whole text as its tooltip
      el.append(...item.cells.map((text) => {
        const cell = make('span', 'cell', text);
        if (text !== '') cell.title = text;
        return cell;
      }));
    }
    return el;
  }

  // what the list says of itself, a sentence a paragraph: none hides it
  function says(sentences) {
    if (kept($('says'), sentences)) return;
    $('says').replaceChildren(...sentences.map((sentence) => make('p', null, sentence)));
    $('says').hidden = sentences.length === 0;
  }

  function list(doc) {
    const pane = $('list-pane');
    const body = doc.body;
    // what the store says of itself, whatever body stands: in the leagues'
    // place where they are chosen, else first in the list's notice
    const notice = doc.notice === undefined ? [] : [doc.notice];
    $('choose').hidden = body !== 'choose';
    $('list').hidden = body === 'choose';
    pane.classList.toggle('refused', body.refused !== undefined);
    if (body === 'choose') says([]);
    if (body.refused) says([...notice, body.refused.says]);
    if (body.drawn) says([...notice, ...body.drawn.says]);
    if (body === 'choose') {
      const head = doc.notice ?? 'Choose a league:';
      if (!kept($('choose'), [head, doc.leagues])) {
        $('choose').replaceChildren(make('p', null, head), ...doc.leagues.map((league) => {
          const button = make('button', null, league.says);
          button.append(make('span', 'holds', league.holds));
          if (league.oldest) button.append(aged(league.oldest.says, league.oldest.at));
          button.dataset.realm = league.realm;
          button.dataset.name = league.name;
          return button;
        }));
      }
      for (const el of held.values()) el.remove();
      held.clear();
      key = null;
      return;
    }
    if (!body.drawn) return;
    const drawn = body.drawn;
    const listed = drawn.list;
    const container = $('body');
    const another = listed.key !== key;
    key = listed.key;
    rows = listed.rows;
    $('spacer').style.height = `${listed.rows * rowHeight()}px`;
    const drawnNow = new Set();
    for (const one of listed.drawn) {
      const at = (one.head ?? one.item).row;
      drawnNow.add(at);
      const before = held.get(at);
      if (before && kept(before, one)) continue;
      const el = row(one);
      kept(el, one);
      if (before) before.replaceWith(el); else container.append(el);
      held.set(at, el);
    }
    if (another) {
      for (const [at, el] of held) {
        if (drawnNow.has(at)) continue;
        el.remove();
        held.delete(at);
      }
    }
    for (const el of held.values()) {
      el.classList.toggle('picked', drawn.pick !== undefined && el.dataset.id === drawn.pick);
    }
    if (listed.reveal !== undefined) reveal(listed.reveal);
    // the rows held stay near the view, whatever the list's length
    const { first, shown } = view();
    for (const [at, el] of held) {
      if (at < first - 4 * shown - 500 || at > first + 5 * shown + 500) {
        el.remove();
        held.delete(at);
      }
    }
  }

  // the row `at` brought wholly into view, where it is not
  function reveal(at) {
    const list = $('list');
    const { h, height } = view();
    if (at * h < list.scrollTop) {
      list.scrollTop = at * h;
    } else if ((at + 1) * h > list.scrollTop + height) {
      list.scrollTop = (at + 1) * h - height;
    }
  }

  // the card `card`, or none: the head coloured by the item's frame, its
  // art once it has loaded, the button that copies it or why there is none,
  // the button that finds more like it, its price's lines, then the panel's
  // blocks in the document's order, each line by its kind. A card the page
  // holds drawn is kept, so its art is not asked for again with each answer,
  // and what became of a copy stands.
  function card(card) {
    const into = $('card');
    if (kept(into, card)) return;
    if (!card) {
      into.replaceChildren();
      return;
    }
    const parts = card.name.map((line) => make('h2', 'name', line));
    if (card.frame) into.dataset.frame = card.frame; else delete into.dataset.frame;
    if (card.icon) {
      // shown once it has loaded: refused or slow, the card holds every
      // line and no mark of a missing image
      const art = make('img', 'art');
      art.alt = '';
      art.hidden = true;
      art.addEventListener('load', () => { art.hidden = false; });
      art.addEventListener('error', () => art.remove());
      art.src = card.icon;
      parts.unshift(art);
    }
    // the buttons stand under the name, in view however long the card is
    if (card.copies?.text !== undefined) {
      const copy = make('button', 'copy', 'Copy item');
      copy.type = 'button';
      copy.dataset.text = card.copies.text;
      parts.push(copy);
    }
    if (card.more) {
      const more = make('button', 'more', card.more.label);
      more.type = 'button';
      more.dataset.item = card.id;
      more.dataset.query = card.more.query;
      parts.push(more);
    }
    if (card.copies?.text !== undefined) {
      const says = make('p', 'copy-says');
      says.setAttribute('role', 'status');
      parts.push(says);
    }
    if (card.copies?.not) parts.push(make('p', 'copy-not', card.copies.not));
    if (card.more?.left_out) parts.push(make('p', 'left-out', card.more.left_out));
    parts.push(...card.priced.map((line) => make('p', 'priced', line)));
    for (const block of card.blocks) {
      const el = make('div', 'block');
      el.append(...block.lines.map((line) => {
        const p = make('p', null, line.text);
        p.dataset.kind = line.kind;
        return p;
      }));
      parts.push(el);
    }
    parts.push(make('p', 'lies', card.lies));
    into.replaceChildren(...parts);
  }

  // that the search leaves the card's item out, over the card, which is
  // kept as it stands
  function unlisted(words = '') {
    if ($('unlisted').textContent !== words) $('unlisted').textContent = words;
  }

  // what became of the copy a card's button asked for, under the button:
  // refused, the text itself stands there, selected, to copy by hand
  function copied(button, done) {
    const says = button.parentElement?.querySelector('.copy-says');
    if (!says) return; // another card is drawn
    if (done) {
      says.replaceChildren('Copied');
      return;
    }
    const text = make('textarea', 'copy-text');
    text.readOnly = true;
    text.rows = 8;
    text.setAttribute('aria-label', 'The item as the game writes it');
    text.value = button.dataset.text;
    says.replaceChildren('Your browser did not allow the copy. Copy the text from here:', text);
    text.focus();
    text.select();
  }

  function status(doc) {
    const drawn = doc.body.drawn;
    const updated = doc.updated ?? '';
    if ($('updated').textContent !== updated) {
      $('updated').textContent = updated;
      $('updated').title = updated;
    }
    const ages = doc.ages ?? [];
    if (!kept($('ages'), ages)) {
      $('ages').replaceChildren(...ages.map((one) => aged(one.says, one.at)));
    }
    if (doc.body === 'choose') {
      $('counted').textContent = '';
      $('query').textContent = '';
    } else if (drawn) {
      $('counted').textContent = `${drawn.items} item${drawn.items === 1 ? '' : 's'}`;
      if ($('query').textContent !== drawn.query) {
        $('query').textContent = drawn.query;
        $('query').title = drawn.query;
      }
    }
  }

  return {
    make,
    copied,
    draw(doc, editing) {
      if (doc.search !== search) {
        letGo();
        search = doc.search;
      }
      try {
        bar(doc);
        form(doc, editing);
        heads(doc);
        list(doc);
        // a refused form keeps the card, as it keeps the rows
        if (!doc.body.refused) {
          card(doc.body.drawn?.card ?? null);
          unlisted(doc.body.drawn?.unlisted);
        }
        status(doc);
      } catch (e) {
        // not drawn whole: no node is known to be what it was drawn from
        drawnFrom = new WeakMap();
        throw e;
      }
    },
    // what went wrong with the last ask, in its words, and beside them the
    // control that asks again (Try again); neither once one lands
    failed(words) {
      $('failed').textContent = words || '';
      $('again').hidden = !words;
    },
    // a finder's pick was sent: where it was a stat finder's, the stat
    // line it adds takes the focus as it is built
    expectPick(finder) {
      picked = finder.dataset.finder === 'stat';
    },
    // a box the name of the search `key` is typed in, put in its tab in
    // place of its name and focused, its text selected; none where the
    // tab is not drawn or holds one already
    naming(key) {
      const made = tabs.get(key);
      if (!made || made.box) return null;
      const box = make('input', 'naming');
      box.type = 'text';
      box.value = made.name.textContent;
      box.dataset.search = key;
      box.setAttribute('aria-label', 'Search name');
      made.box = box;
      made.name.hidden = true;
      made.name.before(box);
      box.focus();
      box.select();
      return box;
    },
    // the box a name was typed in let go, and the tab's name drawn again;
    // where the box held the focus (Enter or Escape), its tab takes it
    named(box) {
      const made = tabs.get(box.dataset.search);
      if (made && made.box === box) {
        made.box = null;
        made.name.hidden = false;
        if (document.activeElement === box) made.el.focus();
      }
      box.remove();
    },
    // whether every row the list has in the view is held
    shows() {
      if (key === null) return true;
      const { first, shown } = view();
      for (let at = Math.max(0, first); at <= Math.min(first + shown, rows) - 1; at += 1) {
        if (!held.has(at)) return false;
      }
      return true;
    },
    view,
  };
})();
document.documentElement.classList.add('has-draw');
