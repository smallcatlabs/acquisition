// The asker: the one script that speaks to the program and writes the
// address into the URL (`page.rs`, each script owns one thing).
//
// One ask is in flight at a time. An act made meanwhile waits and rides
// the next ask, sent as the answer lands, so no answer arrives out of
// order and each is drawn. An act on what a search holds (`on`) names the
// search drawn as the person made it, and the window does it only where
// that search is still shown; edits of one input of one search waiting
// side by side are one. A failed ask's acts wait again, before any made
// since, and ride the next ask: an act's, Try again's (`again`) or the one
// below.
//
// One ask is made with no act: told the basis the store stands at
// (`stands`), the page asks again where that is not the last answer's. A
// failed ask leaves none, so it is made again the next time the page is
// told. A store that cannot be read is told as null, the basis of no
// answer, so its ask is made and says why. An ask while no account stands
// is answered with nothing (204): a failed ask with no words, the bar
// saying why.
//
// The finders' asks (`find`) and the bar's (`update`) go beside all this
// and move no address. The newest ask of one finder alone is answered: an
// older one, and one let go (`unfind`), is retired. The page says that it
// is there as its script starts (`here`) and that it leaves (`bye`), and
// decides nothing from either: what they mean is the program's.
'use strict';

const Asker = (() => {
  // what a page says of an ask the program did not answer
  const NOT_ANSWERING = 'The window\'s program is not answering: it may have been stopped.';
  // the address the URL's fragment holds as the page opens, sent unread
  let address = '';
  try {
    address = decodeURIComponent(location.hash.slice(1));
  } catch (e) {
    address = '';
  }
  let waiting = [];
  // the acts of the ask in flight; null where none is
  let flying = null;
  // the basis of the last answer, as text; null before the first, and
  // once an ask failed
  let basis = null;
  // the last answer was drawn whole, so the controls show its address
  let whole = false;
  // those told when what the page shows may have changed
  const watching = [];
  // the view moved since the last ask was sent
  let moved = false;
  // the next ask wants the rows around the pick: the first, one
  // carrying a move, and one that adds, shows or closes a search, whose
  // list is another
  let atPick = true;
  let wanted = null;
  // the key of the search the last document drawn shows: what an act on
  // a search is made on
  let shown = null;

  // the league the last document drawn stands in, null for none; undefined
  // before the first
  let league;

  // an act's edit, where it is an edit made on a search
  const editOf = (act) => (act.on && act.on.act.edit ? act.on : null);

  function queue(acts) {
    for (const act of acts) {
      const last = waiting[waiting.length - 1];
      const edit = editOf(act);
      const before = last && editOf(last);
      if (edit && before && before.search === edit.search && before.act.edit.input === edit.act.edit.input) {
        waiting[waiting.length - 1] = act;
      } else {
        waiting.push(act);
      }
      if ((act.on && act.on.act.move !== undefined) || act === 'add_search' || act.more_like
        || act.show_search || act.close_search) {
        atPick = true;
      }
    }
  }

  // the inputs an act waiting edits on the search `search`, which the
  // drawer leaves as typed where it draws that search
  function editing(search) {
    return new Set(waiting.filter((act) => editOf(act) && act.on.search === search)
      .map((act) => act.on.act.edit.input));
  }

  // the address in the browser's own bar, written where it changed; a
  // browser that takes only so many in a while refuses the next, and the
  // last is written once it takes one
  let kept = null;
  let retry = 0;
  function keep() {
    clearTimeout(retry);
    if (kept === address) return;
    try {
      history.replaceState(null, '', '#' + encodeURIComponent(address));
      kept = address;
    } catch (e) {
      retry = setTimeout(keep, 1000);
    }
  }

  function send() {
    if (flying || wanted === null) return;
    const acts = waiting;
    const pick = atPick;
    waiting = [];
    atPick = false;
    moved = false;
    flying = acts;
    post('ask', { address, acts, rows: wanted(pick) })
      .then((reply) => (reply.status === 204
        ? { words: null }
        : reply.json().then((body) => (reply.ok ? { body } : { words: body.words }))))
      // before the drawing below, whose fault is no missing answer
      .catch(() => ({ words: NOT_ANSWERING }))
      .then(({ body, words }) => {
        flying = null;
        if (!body) {
          basis = null;
          const later = waiting;
          waiting = [];
          queue(acts);
          queue(later);
          atPick = atPick || pick;
          Drawer.failed(words);
          changed();
          return;
        }
        address = body.address;
        basis = JSON.stringify(body.basis);
        shown = body.search;
        league = body.league ?? null;
        keep();
        try {
          Drawer.failed(null);
          Drawer.draw(body, editing(shown));
          whole = true;
        } catch (e) {
          console.error(e);
          whole = false;
          Drawer.failed(`The page could not draw the last answer (${e.message}).`);
        }
        if (waiting.length > 0) send(); else lacking();
        changed();
      });
    changed();
  }

  // the rows the view lacks asked for, where it moved since the last ask
  // was sent, whose rows are those of the view as it stood then
  function lacking() {
    if (flying || !moved) return;
    moved = false;
    if (!Drawer.shows()) send();
  }

  // whether the page shows what its address holds: not before the first
  // answer, after one that could not be drawn, or while an act waits or is
  // in flight, when a control may show what the address does not hold. An
  // ask that carries no act changes no control
  const current = () => whole && waiting.length === 0 && (flying === null || flying.length === 0);

  function changed() {
    for (const told of watching) told();
  }

  // `body` sent to `route` as JSON
  const post = (route, body, signal) => fetch(route, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
    signal,
  });

  // each finder's ask in flight, by the finder
  const finding = new WeakMap();

  function unfind(finder) {
    const ask = finding.get(finder);
    if (ask) ask.abort();
    finding.delete(finder);
  }

  navigator.sendBeacon('here');
  addEventListener('pagehide', () => navigator.sendBeacon('bye'));

  return {
    // the first ask, with the rows a page wants as `rows(atPick)` says
    start(rows) {
      wanted = rows;
      send();
    },
    // an act of the window's own: the league, or adding, showing,
    // naming or closing a search
    act(act) {
      queue([act]);
      send();
      changed();
    },
    // an act made on what the search drawn holds
    on(act) {
      if (shown === null) return;
      queue([{ on: { search: shown, act } }]);
      send();
      changed();
    },
    // the view moved, by a scroll or a resize
    viewed() {
      moved = true;
      lacking();
    },
    // the basis the store stands at, as the program last said it
    stands(standing) {
      if (!flying && JSON.stringify(standing) !== basis) send();
    },
    // a person's Try again under a failure: what waits sent, as any ask
    again: send,
    // a finder's ask: a promise of its answer, of why as `failed` where
    // it has none, in the program's words where the program refused it, and
    // of nothing where it was retired meanwhile
    find(finder, ask) {
      unfind(finder);
      const mine = new AbortController();
      finding.set(finder, mine);
      return post('find', ask, mine.signal)
        .then((reply) => reply.json().then((body) => (reply.ok ? body : { failed: body.words })))
        .catch(() => ({ failed: NOT_ANSWERING }))
        .then((found) => {
          if (finding.get(finder) !== mine) return undefined;
          finding.delete(finder);
          return found;
        });
    },
    unfind,
    current,
    // the league the page shows, null in none and undefined before the
    // first answer
    league: () => league,
    // `told` is called each time what the page shows may have changed
    watch(told) {
      watching.push(told);
    },
    // the address the page holds, as the next ask sends it
    address() {
      return address;
    },
    // an ask of the bar's (`update.js`): `route` read with no
    // `body`, or sent `body`; a promise of its answer, and of nothing
    // where the program gave none
    update(route, body) {
      return (body === undefined ? fetch(route) : post(route, body))
        .then((reply) => (reply.ok ? reply.json() : undefined))
        .catch(() => undefined);
    },
    NOT_ANSWERING,
  };
})();
document.documentElement.classList.add('has-ask');
