// The listener: an event in, an act or the rows wanted out (`page.rs`,
// each script owns one thing). What an act means is the window's rules';
// this names what a person did, in the words the rules read (`Act`), and
// which rows the list's view wants. An act on what a search holds goes by
// `Asker.on`, which names the search drawn; the window's own by
// `Asker.act`.
'use strict';

(() => {
  const $ = (id) => document.getElementById(id);
  const list = $('list');

  // the rows the view wants: those in view and a view's worth either
  // side, or as many around the pick
  function wanted(atPick) {
    const { first, shown } = Drawer.view();
    const count = Math.min(500, 3 * shown + 2);
    return atPick ? { at: 'pick', count } : { at: { row: Math.max(0, first - shown - 1) }, count };
  }

  const typed = (event) => {
    const input = event.target.dataset.input;
    if (input !== undefined) Asker.on({ edit: { input, text: event.target.value } });
  };
  // a text as it is typed; a choice as it is changed
  $('form').addEventListener('input', (event) => {
    if (event.target.tagName !== 'SELECT') typed(event);
  });
  $('form').addEventListener('change', (event) => {
    const chosen = event.target;
    if (chosen.tagName !== 'SELECT') return;
    if (chosen.classList.contains('kind')) {
      // a stat group's kind chosen
      Asker.on({ kind: { group: chosen.dataset.group, kind: chosen.value } });
    } else if (chosen.classList.contains('adder')) {
      // a stat group added, of the kind chosen: the choice is a
      // command, and shows its prompt again
      if (chosen.value !== '') Asker.on({ group: { kind: chosen.value } });
      chosen.selectedIndex = 0;
    } else {
      typed(event);
    }
  });
  $('form').addEventListener('click', (event) => {
    const heading = event.target.closest('.heading');
    if (heading) Asker.on({ heading: { group: heading.dataset.group } });
    const remove = event.target.closest('.remove');
    if (remove) Asker.on({ remove: { line: remove.dataset.line } });
  });
  $('form').addEventListener('submit', (event) => event.preventDefault());

  $('league').addEventListener('change', (event) => {
    const chosen = event.target.selectedOptions[0];
    if (chosen && chosen.dataset.realm !== undefined) {
      Asker.act({ league: { realm: chosen.dataset.realm, name: chosen.dataset.name } });
    }
  });
  $('choose').addEventListener('click', (event) => {
    const chosen = event.target.closest('button');
    if (chosen) Asker.act({ league: { realm: chosen.dataset.realm, name: chosen.dataset.name } });
  });
  $('by').addEventListener('change', (event) => Asker.on({ by: event.target.value }));
  // under a failure, Try again sends what waits
  $('again').addEventListener('click', () => Asker.again());

  // the searches' tabs: a click shows a search, its control closes it,
  // the control after the tabs adds one; a double click on its name
  // puts the name in a box, where Enter or leaving the box names the
  // search and Escape leaves the name as it was. A tab is a control the
  // Tab key reaches: Enter or Space shows its search, and F2 puts its
  // name in the box as a double click does
  $('adds').addEventListener('click', () => Asker.act('add_search'));
  $('searches').addEventListener('click', (event) => {
    if (event.target.closest('.naming')) return;
    const tab = event.target.closest('.search');
    if (!tab) return;
    const search = tab.dataset.search;
    if (event.target.closest('.close')) Asker.act({ close_search: { search } });
    else Asker.act({ show_search: { search } });
  });
  $('searches').addEventListener('dblclick', (event) => {
    const name = event.target.closest('.name');
    if (name) Drawer.naming(name.parentElement.dataset.search);
  });
  // a box is done with once: its removal may be heard as leaving it
  const done = new WeakSet();
  const named = (box, keep) => {
    if (done.has(box)) return;
    done.add(box);
    if (keep) Asker.act({ name_search: { search: box.dataset.search, name: box.value } });
    Drawer.named(box);
  };
  $('searches').addEventListener('keydown', (event) => {
    const box = event.target.closest('.naming');
    if (!box) {
      const tab = event.target;
      if (!tab.classList.contains('search') || event.altKey || event.ctrlKey || event.metaKey) return;
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        Asker.act({ show_search: { search: tab.dataset.search } });
      } else if (event.key === 'F2') {
        event.preventDefault();
        Drawer.naming(tab.dataset.search);
      }
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      named(box, true);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      named(box, false);
    }
  });
  $('searches').addEventListener('focusout', (event) => {
    if (event.target.classList.contains('naming')) named(event.target, true);
  });

  // a head's click orders by its column, and its control that removes a
  // column a person added removes it, ordering nothing
  $('heads').addEventListener('click', (event) => {
    const remove = event.target.closest('.remove');
    if (remove) {
      Asker.on({ remove_column: { id: remove.dataset.column } });
      return;
    }
    const head = event.target.closest('.orders');
    if (head) Asker.on({ order: { column: head.dataset.column } });
  });
  $('body').addEventListener('click', (event) => {
    const row = event.target.closest('.row');
    // a head's own control fetches its place (`update.js`), and toggles
    // nothing
    if (!row || event.target.closest('.control')) return;
    if (row.dataset.place !== undefined) Asker.on({ toggle: { place: row.dataset.place } });
    else if (row.dataset.id !== undefined) Asker.on({ pick: { item: row.dataset.id } });
  });

  // the card's buttons: one puts its item's text on the clipboard, which a
  // browser may refuse or lack; the other asks its item's query in a search
  // added for it
  $('card').addEventListener('click', async (event) => {
    const copy = event.target.closest('.copy');
    if (copy) {
      try {
        await navigator.clipboard.writeText(copy.dataset.text);
        Drawer.copied(copy, true);
      } catch {
        Drawer.copied(copy, false);
      }
      return;
    }
    const more = event.target.closest('.more');
    if (more) Asker.act({ more_like: { item: more.dataset.item, query: more.dataset.query } });
  });

  // in the list, the keys move the pick; in an input they are its own
  list.addEventListener('keydown', (event) => {
    if (event.target !== list || event.altKey || event.ctrlKey || event.metaKey) return;
    const { page } = Drawer.view();
    const moves = {
      ArrowDown: { by: 1 },
      ArrowUp: { by: -1 },
      PageDown: { by: page },
      PageUp: { by: -page },
      Home: 'first',
      End: 'last',
    };
    if (!(event.key in moves)) return;
    event.preventDefault();
    Asker.on({ move: moves[event.key] });
  });

  list.addEventListener('scroll', () => Asker.viewed());
  window.addEventListener('resize', () => Asker.viewed());

  Asker.start(wanted);
})();
document.documentElement.classList.add('has-listen');
