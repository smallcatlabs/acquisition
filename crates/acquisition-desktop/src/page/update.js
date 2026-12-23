// The account's name, the login and the refreshes: their lines, their
// buttons and the page's one timer (`page.rs`, each script owns one thing). Sign in is
// the program's `acq auth`, whose link the program opens in the
// person's own browser, never this page. Update is its `acq refresh
// --apply --to-end` for the league the window stands in, each later
// round begun by a reading of this page's, and Stop its cancel; the program
// answers each, and each reading, with all there is to draw: the account the
// window stands in (`account`), null with none, and then that there is none
// (`nobody`); the login (`login`), where there is one; the window's own round
// (`round`) and the refreshes started elsewhere (`others`), documents whose
// texts are the terminal's sentences; when to read again (`again`); what the
// last click was refused for (`refused`), until one is accepted or a login
// succeeds; that a league picked was set up before and stands as it was
// (`stands`); the account's first run (`first`) while it has one, drawn alone
// but for these lines; and the basis the store stands at (`basis`). A click on
// a league of the first run sends it with the revision its button was drawn at,
// each drawn again where that moved, and stands the window in the league its
// answer names (`league`).
//
// It decides nothing: it draws the program's last answer, which takes
// the place of the one before it whole, and keeps nothing else. The
// lines of each are its document's texts, every key whose value is a
// text, in the document's order, so a text it gains is drawn with no
// change here; the refusal stands under the round's. The bar's button
// reads Stop while the round is `open` and Update otherwise, and Sign
// in is offered while no login is `pending`; the bar names the account
// the window stands in, and with none it names nothing and the panes and
// every other control are away; each refresh started elsewhere has
// a button of its own, Stop while it is `open` and Dismiss after. The
// basis is handed to the asker, which asks again where the store moved
// past what the page shows. Lines equal to those drawn are left as
// they stand, so a selection in them stays, and a refresh's button is
// one node for as long as the program names its job, so a press before
// an answer and its release after it are one click.
//
// It reads as it starts, so a reload draws what the program holds, and
// again after each answer: when the program says (`again`) while a
// login waits or a refresh is open, else at the idle pace. What the
// program did not answer changes nothing drawn. It is said under the
// round's lines only while a person waits, a button on an answer or
// the lines on what is open, and an answer takes the words away. A
// reading that got no answer is made again at the same pace. A click
// that got none is never sent again: the page reads at once, the
// buttons waiting, and that reading says what the program recorded:
// whether the click took, but where the connection fell between the
// daemon's taking the job and the program's recording it.
//
// Its asks go through the asker, which alone speaks to the program.
//
// Update is clickable, and a click on it is sent, only while what the
// page shows is what its address holds (`Asker.current`).
//
// An answer is drawn only where it was asked after the answer last
// drawn was asked and no click was made since it was asked.
'use strict';

(() => {
  // the seconds to the next reading while nothing is open: how late a
  // window nobody touches draws what another program's refresh landed
  const IDLE = 5;
  const $ = (id) => document.getElementById(id);
  const button = $('update');
  const signin = $('signin');
  const account = $('account');
  const login = $('login');
  const lines = $('refresh');
  const others = $('others');
  const first = $('first');
  // the program's last answer, and the lines each node was drawn with, as
  // text
  let said = {};
  const written = new WeakMap([[lines, '[]'], [login, '[]']]);
  let timer = null;
  // the buttons wait on an answer: the first reading's, or a click's
  let unanswered = true;
  // the number of the last ask sent, and the number an answer's ask must
  // pass to be drawn
  let sent = 0;
  let passed = 0;

  // the last answer drawn, and, where the last ask got none (`lost`) and
  // a person waits, that
  function draw(lost) {
    const texts = textsOf(said.round ?? {});
    if (said.stands) texts.push(['stands', said.stands]);
    if (said.refused) texts.push(['refused', said.refused.error]);
    if (lost && (unanswered || said.again !== undefined)) texts.push(['unanswered', Asker.NOT_ANSWERING]);
    write(lines, texts);
    lines.hidden = texts.length === 0;
    button.textContent = said.round?.open ? 'Stop' : 'Update';
    const signing = textsOf(said.login ?? {});
    if (said.nobody) signing.push(['nobody', said.nobody]);
    write(login, signing);
    login.hidden = signing.length === 0;
    const name = said.account ?? '';
    if (account.textContent !== name) account.textContent = name;
    document.body.classList.toggle('nobody', said.account === null);
    elsewhere(said.others ?? []);
    pickable(said.first);
    clickable();
  }

  // the first run: its words, the leagues to pick from, the others folded,
  // and its look-up's button; left as it stands where none of it changed
  function pickable(run) {
    document.body.classList.toggle('first', run !== undefined);
    first.hidden = run === undefined;
    const { says, faults = [], leagues = [], more, more_says: folded, look_up: look, revision } = run ?? {};
    const text = JSON.stringify([says, faults, leagues, more, folded, look, revision]);
    if (written.get(first) === text) return;
    written.set(first, text);
    const make = (tag, name, words) => {
      const el = document.createElement(tag);
      if (name) el.className = name;
      if (words !== undefined) el.textContent = words;
      if (tag === 'button') el.type = 'button';
      return el;
    };
    const offered = (offer) => {
      const el = make('button', 'league');
      el.dataset.realm = offer.realm;
      el.dataset.league = offer.league;
      el.dataset.revision = revision;
      el.append(make('span', 'name', offer.name), make('span', 'has', offer.has));
      if (offer.keeps) el.append(make('span', 'has', offer.keeps));
      return el;
    };
    const drawn = faults.map((words) => make('p', 'fault', words));
    if (says) drawn.unshift(make('p', 'says', says));
    drawn.push(...leagues.map(offered));
    if (more) {
      const rest = make('details');
      rest.append(make('summary', null, folded), ...more.map(offered));
      drawn.push(rest);
    }
    if (look) drawn.push(make('button', 'look', look));
    first.replaceChildren(...drawn);
  }

  // a login's or a refresh's document's texts, with their keys
  const textsOf = (document) => Object.entries(document).filter(([, text]) => typeof text === 'string');

  // `texts` as the lines of `into`, left as they stand where they are
  // those it was drawn with
  function write(into, texts) {
    const text = JSON.stringify(texts);
    if (written.get(into) === text) return;
    written.set(into, text);
    into.replaceChildren(...texts.map(([key, words]) => {
      const line = document.createElement('div');
      line.dataset.key = key;
      line.textContent = words;
      return line;
    }));
  }

  // the refreshes started elsewhere, each in a node found by its job
  function elsewhere(refreshes) {
    const standing = new Map(Array.from(others.children, (node) => [node.dataset.job, node]));
    for (const refresh of refreshes) {
      const job = String(refresh.job_id);
      const node = standing.get(job) ?? built(job);
      standing.delete(job);
      write(node.firstChild, textsOf(refresh));
      node.lastChild.textContent = refresh.open ? 'Stop' : 'Dismiss';
    }
    for (const gone of standing.values()) gone.remove();
    others.hidden = refreshes.length === 0;
  }

  function built(job) {
    const node = document.createElement('div');
    node.className = 'refresh';
    node.dataset.job = job;
    const texts = document.createElement('div');
    texts.className = 'lines';
    const act = document.createElement('button');
    act.type = 'button';
    node.append(texts, act);
    others.append(node);
    return node;
  }

  // an ask of the bar's, `click` where a person made it, and the next
  // reading after it
  function ask(asked, click) {
    if (click) passed = sent;
    sent += 1;
    const mine = sent;
    asked.then((answer) => {
      if (mine <= passed) return;
      passed = mine;
      if (answer) {
        said = answer;
        unanswered = false;
      }
      draw(!answer);
      if (click && !answer) read();
      else timer = setTimeout(read, (said.again ?? IDLE) * 1000);
      if (click && answer?.league) Asker.act({ league: answer.league });
      if (answer?.basis !== undefined) Asker.stands(answer.basis);
    });
  }

  // every button whenever they wait on no answer; Sign in while no login
  // waits; Update only where the page shows what its address holds
  function clickable() {
    button.disabled = unanswered || (!said.round?.open && !Asker.current());
    signin.disabled = unanswered || said.login?.pending === true;
    for (const at of [others, first]) {
      for (const act of at.querySelectorAll('button')) act.disabled = unanswered;
    }
  }

  function read() {
    ask(Asker.update('update'), false);
  }

  // a person's click, sent to `route`
  function click(route, body) {
    unanswered = true;
    clickable();
    clearTimeout(timer);
    ask(Asker.update(route, body), true);
  }

  button.addEventListener('click', () => {
    if (unanswered || (!said.round?.open && !Asker.current())) return;
    if (said.round?.open) click('update/stop', { job_id: said.round.job_id });
    else click('update', { address: Asker.address() });
  });

  signin.addEventListener('click', () => {
    if (!signin.disabled) click('login', {});
  });

  others.addEventListener('click', (event) => {
    const act = event.target.closest('button');
    if (!act || unanswered) return;
    const job = act.parentElement.dataset.job;
    const refresh = said.others.find((one) => String(one.job_id) === job);
    click(refresh.open ? 'update/stop' : 'update/dismiss', { job_id: refresh.job_id });
  });

  first.addEventListener('click', (event) => {
    const act = event.target.closest('button');
    if (!act || unanswered) return;
    const { realm, league, revision } = act.dataset;
    if (league === undefined) click('first', {});
    else click('keep', { realm, league, revision: Number(revision) });
  });

  Asker.watch(clickable);
  read();
})();
