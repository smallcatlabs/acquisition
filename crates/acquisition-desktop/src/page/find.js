// The finder: a box a person types words in and the list of what holds
// them, wherever the drawer builds one (`page.rs`, each script owns one
// thing). Two letters or more ask the program through the asker, and a
// newer ask or an emptying retires the older, so no late reply fills a
// list. A failure is said in the list. Which entries hold the words, their
// order and which can be picked are the program's.
//
// A pick is an act on the search drawn. It empties the finder and gives up
// the focus, which the line it adds takes as the drawer builds it. The
// drawer empties every finder as the page lets go of a search (`empty`):
// their words were typed under the search before.
'use strict';

const Finder = (() => {
  const { make } = Drawer;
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

  // the list of a finder in the form brought into view as it opens under
  // its box; the columns' own lies over the rows, in view already
  function bring(finder) {
    if (!finder.closest('#heads')) finder.scrollIntoView({ block: 'nearest' });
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
    const option = make('div');
    option.setAttribute('role', 'option');
    option.dataset.id = found.id;
    option.append(make('span', 'label', found.label), make('span', 'category', found.category));
    if (found.why !== undefined) {
      option.setAttribute('aria-disabled', 'true');
      option.append(make('span', 'why', found.why));
    }
    return option;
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
        list.replaceChildren(make('p', 'failed', found.failed));
        bring(finder);
        return;
      }
      const drawn = found.entries.map(entry);
      if (found.more > 0) drawn.push(make('p', 'more', `${found.more} more: type more of its words`));
      list.replaceChildren(...drawn);
      bring(finder);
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
document.documentElement.classList.add('has-find');
