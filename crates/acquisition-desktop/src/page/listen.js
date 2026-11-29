// The listener: an event in, an act or the rows wanted out (`page.rs`,
// each script owns one thing). What an act means is the window's rules';
// this names what a person did, in the words the rules read (`Act`), and
// which rows the list's view wants.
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

  function scrolled() {
    const { first, shown } = Drawer.view();
    if (!Drawer.holds(first, first + shown - 1)) Asker.rows();
  }

  const typed = (event) => {
    const input = event.target.dataset.input;
    if (input === undefined) return;
    const text = event.target.type === 'checkbox'
      ? (event.target.checked ? event.target.value : '')
      : event.target.value;
    Asker.act({ edit: { input, text } });
  };
  // a text as it is typed; a box or a choice as it is changed
  $('form').addEventListener('input', (event) => {
    if (event.target.type !== 'checkbox' && event.target.tagName !== 'SELECT') typed(event);
  });
  $('form').addEventListener('change', (event) => {
    if (event.target.type === 'checkbox' || event.target.tagName === 'SELECT') typed(event);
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
  $('by').addEventListener('change', (event) => Asker.act({ by: event.target.value }));

  $('heads').addEventListener('click', (event) => {
    const head = event.target.closest('.orders');
    if (head) Asker.act({ order: { column: head.dataset.column } });
  });
  $('body').addEventListener('click', (event) => {
    const row = event.target.closest('.row');
    if (!row) return;
    if (row.dataset.place !== undefined) Asker.act({ toggle: { place: row.dataset.place } });
    else if (row.dataset.id !== undefined) Asker.act({ pick: { item: row.dataset.id } });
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
    Asker.act({ move: moves[event.key] });
  });

  list.addEventListener('scroll', scrolled);
  window.addEventListener('resize', scrolled);

  Asker.start(wanted);
})();
