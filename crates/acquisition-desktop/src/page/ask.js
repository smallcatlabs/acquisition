// The asker: the one script that speaks to the program and writes the
// address into the URL (`page.rs`, each script owns one thing).
//
// It holds the address, the acts not yet sent and the one ask in
// flight. An act made while an ask is in flight waits, and every act
// waiting rides the next ask, sent as the answer lands: so no answer
// arrives out of order, none is discarded, and each is drawn. An edit of
// the input the last act waiting edits takes that act's place: edits of
// one input waiting side by side are one. A failed ask's acts wait again,
// before any made since, and ride the next ask the page makes. An answer
// that cannot be drawn stops nothing: its address is held, the failure is
// said, and what waits is sent as after any answer. A finder's ask
// (`find`) goes beside all this and moves no address: the newest ask of
// one finder is the only one answered, an older one and one let go
// (`unfind`) being retired, their replies read by nobody. As its
// script starts, the page says it is there (`here`), and as it leaves,
// that it leaves (`bye`), and decides nothing from either: what they mean
// is the program's.
'use strict';

const Asker = (() => {
  // the address the URL's fragment holds as the page opens, sent unread
  let address = '';
  try {
    address = decodeURIComponent(location.hash.slice(1));
  } catch (e) {
    address = '';
  }
  let waiting = [];
  let flying = false;
  let rowsAsked = false;
  // the next ask wants the rows around the pick: the first, one
  // carrying a move, and one that adds, shows or closes a search, whose
  // list is another
  let atPick = true;
  let wanted = null;

  function queue(acts) {
    for (const act of acts) {
      const last = waiting[waiting.length - 1];
      if (act.edit && last && last.edit && last.edit.input === act.edit.input) {
        waiting[waiting.length - 1] = act;
      } else {
        waiting.push(act);
      }
      if (act.move !== undefined || act === 'add_search' || act.show_search || act.close_search) {
        atPick = true;
      }
    }
  }

  // the inputs an act waiting edits, which the drawer leaves as typed
  function editing() {
    return new Set(waiting.filter((act) => act.edit).map((act) => act.edit.input));
  }

  function send() {
    if (flying || wanted === null) return;
    const acts = waiting;
    const pick = atPick;
    waiting = [];
    atPick = false;
    rowsAsked = false;
    flying = true;
    const ask = { address, acts, rows: wanted(pick) };
    const failed = (words) => {
      const later = waiting;
      waiting = [];
      queue(acts);
      queue(later);
      atPick = atPick || pick;
      Drawer.failed(words);
    };
    fetch('ask', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(ask),
    })
      .then((reply) => reply.json().then((body) => ({ ok: reply.ok, body })))
      .then(({ ok, body }) => {
        flying = false;
        if (!ok) {
          failed(body.words);
          return;
        }
        address = body.address;
        try {
          history.replaceState(null, '', '#' + encodeURIComponent(address));
          Drawer.failed(null);
          Drawer.draw(body, editing());
        } catch (e) {
          console.error(e);
          Drawer.failed(`The page could not draw the last answer (${e.message}).`);
        }
        if (waiting.length > 0 || rowsAsked) send();
      }, () => {
        flying = false;
        failed('The window\'s program is not answering: it may have been stopped.');
      });
  }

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
    act(act) {
      queue([act]);
      send();
    },
    rows() {
      rowsAsked = true;
      send();
    },
    // a finder's ask: a promise of its answer, of null where the ask
    // failed, and of nothing where it was retired meanwhile
    find(finder, ask) {
      unfind(finder);
      const mine = new AbortController();
      finding.set(finder, mine);
      return fetch('find', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(ask),
        signal: mine.signal,
      })
        .then((reply) => (reply.ok ? reply.json() : null))
        .catch(() => null)
        .then((found) => {
          if (finding.get(finder) !== mine) return undefined;
          finding.delete(finder);
          return found;
        });
    },
    unfind,
  };
})();
