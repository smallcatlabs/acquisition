// The finder: a box a person types words in and the list of what holds
// them, wherever the drawer builds one (`page.rs`, each script owns one
// thing). It behaves as `acq web`'s does. Words typed ask the program
// through the asker, two letters at least; a newer ask retires an older
// and so does an emptying, so no late reply fills a list. The list is
// busy from an ask until it is answered, fails or is retired. An ask that
// fails is said in the list, in place of the entries for the words before
// it, until the next is answered or the box is emptied. The first
// entry is marked, the arrows move the mark, Enter or a click picks the
// marked entry, and Escape empties the box and its list. An entry the
// program says cannot be picked is listed with why and picks nothing. A
// pick empties the finder and gives up the focus, which the line it
// adds takes as the drawer builds it.
//
// A pick is an act on the search drawn, sent through the asker: what it
// names is in `PICKS`, by the finder's kind (a stat finder's adds a stat
// line, the value finder's a column), and where the picked entry goes is
// read off the finder's own element as the drawer built it.
// Which entries hold the words, their order and which can be picked are
// the program's. The drawer empties every finder as the page lets go of
// a search (`empty`): their words were typed under the search before.
'use strict';

const Finder = (() => {
  // what a pick of each kind of finder sends: the entry's id, and the
  // stat group the finder stands in, where it stands in one
  const PICKS = {
    stat(finder, id) {
      const stat = { id };
      if (finder.dataset.group !== undefined) stat.group = finder.dataset.group;
      return { stat };
    },
    value(finder, id) {
      return { add_column: { id } };
    },
  };

  const finderOf = (target) => (target.closest ? target.closest('[data-finder]') : null);
  const boxOf = (finder) => finder.querySelector('input');
  const listOf = (finder) => finder.querySelector('[role=listbox]');
  const marked = (finder) => finder.querySelector('[role=option][aria-selected=true]');

  function mark(finder, option) {
    const old = marked(finder);
    if (old) old.removeAttribute('aria-selected');
    if (option) {
      option.setAttribute('aria-selected', 'true');
      option.scrollIntoView({ block: 'nearest' });
    }
  }

  // a finder's list emptied and its ask in flight retired
  function clear(finder) {
    Asker.unfind(finder);
    const list = listOf(finder);
    list.removeAttribute('aria-busy');
    list.replaceChildren();
  }

  function empty(finder) {
    clear(finder);
    boxOf(finder).value = '';
  }

  function entry(found) {
    const option = document.createElement('div');
    option.setAttribute('role', 'option');
    option.dataset.id = found.id;
    const label = document.createElement('span');
    label.className = 'label';
    label.textContent = found.label;
    const category = document.createElement('span');
    category.className = 'category';
    category.textContent = found.category;
    option.append(label, category);
    if (found.why !== undefined) {
      option.setAttribute('aria-disabled', 'true');
      const why = document.createElement('span');
      why.className = 'why';
      why.textContent = found.why;
      option.append(why);
    }
    return option;
  }

  // a line of a finder's list that is no entry
  function line(kind, words) {
    const said = document.createElement('p');
    said.className = kind;
    said.textContent = words;
    return said;
  }

  function ask(finder) {
    const words = boxOf(finder).value.trim();
    if (words.length < 2) {
      clear(finder);
      return;
    }
    const list = listOf(finder);
    list.setAttribute('aria-busy', 'true');
    Asker.find(finder, { finder: finder.dataset.finder, words }).then((found) => {
      // retired by a newer ask or an emptying: the list is theirs
      if (found === undefined) return;
      list.removeAttribute('aria-busy');
      if (found.failed !== undefined) {
        list.replaceChildren(line('failed', found.failed));
        return;
      }
      const drawn = found.entries.map(entry);
      if (found.more > 0) drawn.push(line('more', `${found.more} more: type more of its words`));
      list.replaceChildren(...drawn);
      mark(finder, list.querySelector('[role=option]'));
    });
  }

  function pick(finder, option) {
    if (!option || option.getAttribute('aria-disabled') === 'true') return;
    Drawer.expectPick(finder);
    Asker.on(PICKS[finder.dataset.finder](finder, option.dataset.id));
    empty(finder);
    // the keys typed until the pick is answered are not this box's
    boxOf(finder).blur();
  }

  document.addEventListener('input', (event) => {
    const finder = finderOf(event.target);
    if (finder) ask(finder);
  });
  document.addEventListener('click', (event) => {
    const option = event.target.closest ? event.target.closest('[role=option]') : null;
    const finder = option && finderOf(option);
    if (finder) pick(finder, option);
  });
  document.addEventListener('keydown', (event) => {
    const finder = finderOf(event.target);
    if (!finder) return;
    const options = Array.from(finder.querySelectorAll('[role=option]'));
    const at = options.indexOf(marked(finder));
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      if (options.length === 0) return;
      const step = event.key === 'ArrowDown' ? 1 : -1;
      mark(finder, options[(at + step + options.length) % options.length]);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      pick(finder, options[at]);
    } else if (event.key === 'Escape') {
      empty(finder);
    }
  });

  return { empty };
})();
