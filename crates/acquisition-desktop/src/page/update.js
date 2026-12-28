// The account's name, the login and the refreshes: their lines, their
// buttons and the page's one timer (`page.rs`, each script owns one
// thing). Sign in is the program's `acq auth`, whose link the program
// opens in the person's own browser, never this page. The button beside it
// opens again an account that did not open, while the program names one.
// Update, the control
// on a place's head, a league of the first run and an offer's button are
// each its `acq refresh`, which one the program's to say, each later round
// begun by a reading of this page's; and Stop, a button of its own that
// never moves, is its cancel.
//
// It decides nothing: it draws the program's last answer whole and keeps
// nothing else. The lines are a document's texts, every key whose value is
// a text, in the document's order, so a text it gains is drawn with no
// change here, but that a refresh's four texts of the terminal's stand
// folded under its plain ones. Lines equal to those drawn are left as they stand, so a
// selection in them stays, and a refresh's button is one node for as long
// as the program names its job, so a press before an answer and its
// release after it are one click.
//
// It reads as it starts, so a reload draws what the program holds, and
// after each answer: when the program says (`again`), else at the idle
// pace. A reading that got no answer is made again at the same pace, and
// is said only while a person waits. A click that got none is never sent
// again: the page reads at once, the buttons waiting, and that reading
// says what the program recorded, which misses a job the daemon took as
// the connection fell.
//
// What is one league's is shown in it alone: the last document says the
// league shown (`Asker.league`), the answer the league each thing is of, and
// the page compares the two, so a change of league waits for no reading. A
// refresh that is open stands everywhere, since Stop is its button. What
// is not shown is held by the program, and shown again back in its league.
//
// Update and the heads' controls are clickable, and a click on one is sent,
// only while what the page shows is what its address holds
// (`Asker.current`) and that is a league, and the controls only while no
// refresh of the window's own is open. An answer is drawn
// only where it was asked after the answer last drawn was asked and no
// click was made since it was asked.
'use strict';

(() => {
  const { make } = Drawer;
  // the seconds to the next reading while nothing is open: how late a
  // window nobody touches draws what another program's refresh landed
  const IDLE = 5;
  const $ = (id) => document.getElementById(id);
  const button = $('update');
  const stop = $('stop');
  const signin = $('signin');
  const retry = $('retry');
  const account = $('account');
  const login = $('login');
  const lines = $('refresh');
  const offer = $('offer');
  const others = $('others');
  const heads = $('body');
  const first = $('first');
  // the program's last answer, and the lines each node was drawn with, as
  // text
  let said = {};
  const written = new WeakMap([[login, '[]']]);
  let timer = null;
  // the buttons wait on an answer: the first reading's, or a click's
  let unanswered = true;
  // the number of the last ask sent, and the number an answer's ask must
  // pass to be drawn
  let sent = 0;
  let passed = 0;

  // whether what is `of` a league is shown: in that league, or where it is
  // null in none; undefined is of no league, and shown everywhere
  const here = (of) => {
    if (of === undefined) return true;
    const league = Asker.league();
    if (of === null || !league) return of === league;
    return of.realm === league.realm && of.name === league.name;
  };

  // the last ask got no answer
  let lost = false;

  // the last answer drawn, and, where the last ask got none and a person
  // waits, that
  function draw() {
    const over = [said.round, ...(said.ended ?? [])].filter((one) => one && here(one.league));
    const round = said.round?.open ? said.round : over[0] ?? {};
    const texts = textsOf(round);
    if (said.refused && here(said.refused.league)) texts.push(['refused', said.refused.error]);
    if (lost && (unanswered || said.again !== undefined)) texts.push(['unanswered', Asker.NOT_ANSWERING]);
    refreshed(lines, texts);
    lines.hidden = texts.length === 0;
    const signing = textsOf(said.login ?? {});
    if (said.nobody) signing.push(['nobody', said.nobody]);
    write(login, signing);
    login.hidden = signing.length === 0;
    const name = said.account ?? '';
    if (account.textContent !== name) account.textContent = name;
    const signs = said.account ? 'Sign in again' : 'Sign in';
    if (signin.textContent !== signs) signin.textContent = signs;
    retry.hidden = said.retry === undefined;
    retry.textContent = said.retry ?? '';
    document.body.classList.toggle('nobody', said.account === null);
    offered((said.offers ?? []).filter((one) => here({ realm: one.realm, name: one.league })));
    elsewhere(said.others ?? []);
    pickable(said.first);
    clickable();
  }

  // the refreshes offered, each with its button; left as they stand while
  // they are those drawn
  function offered(standing) {
    offer.hidden = standing.length === 0;
    const text = JSON.stringify(standing);
    if (written.get(offer) === text) return;
    written.set(offer, text);
    offer.replaceChildren(...standing.map((one) => {
      const row = make('div', 'one');
      const act = make('button', null, one.button);
      act.dataset.offer = one.number;
      row.append(make('div', 'says', one.says), act);
      return row;
    }));
  }

  // the first run: its words, the leagues to pick from, the others folded,
  // and its look-up's button; left as it stands where none of it changed
  function pickable(run) {
    document.body.classList.toggle('first', run !== undefined);
    first.hidden = run === undefined;
    const { says, faults = [], leagues = [], more, more_says: folded, look_up: look } = run ?? {};
    const text = JSON.stringify([says, faults, leagues, more, folded, look]);
    if (written.get(first) === text) return;
    written.set(first, text);
    const picks = (one) => {
      const el = make('button', 'league');
      el.dataset.realm = one.realm;
      el.dataset.league = one.league;
      el.append(make('span', 'name', one.name), make('span', 'has', one.has));
      return el;
    };
    const drawn = faults.map((words) => make('p', 'fault', words));
    if (says) drawn.unshift(make('p', 'says', says));
    drawn.push(...leagues.map(picks));
    if (more) {
      const rest = make('details');
      rest.append(make('summary', null, folded), ...more.map(picks));
      drawn.push(rest);
    }
    if (look) drawn.push(make('button', 'look', look));
    first.replaceChildren(...drawn);
  }

  // a login's or a refresh's document's texts, with their keys
  const textsOf = (document) => Object.entries(document).filter(([, text]) => typeof text === 'string');

  // a login's link, opened beside the window and never in its place; the
  // window's address, which holds its token, is not told to where it leads
  function away(address) {
    const link = make('a', null, address);
    link.href = address;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    return link;
  }

  // a refresh's texts of the terminal's, for who wants the whole of it
  const TERMINAL = ['applied', 'progress', 'report', 'landed'];

  // a refresh's `texts` as the lines of `into`, the terminal's folded under
  // the others in one node for as long as `into` stands, so a fold a person
  // opened stays open, and focused, as its lines change
  function refreshed(into, texts) {
    if (!into.firstChild) {
      const fold = make('details');
      fold.append(make('summary', null, 'Details'), make('div', 'terminal'));
      into.append(make('div', 'plain'), fold);
    }
    const [plain, fold] = into.children;
    const folded = texts.filter(([key]) => TERMINAL.includes(key));
    write(plain, texts.filter((text) => !folded.includes(text)));
    write(fold.lastChild, folded);
    fold.hidden = folded.length === 0;
  }

  // `texts` as the lines of `into`, left as they stand where they are
  // those it was drawn with
  function write(into, texts) {
    const text = JSON.stringify(texts);
    if (written.get(into) === text) return;
    written.set(into, text);
    into.replaceChildren(...texts.map(([key, words]) => {
      const line = make('div', null, key === 'link' ? null : words);
      line.dataset.key = key;
      if (key === 'link') line.append(away(words));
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
      refreshed(node.firstChild, textsOf(refresh));
      node.lastChild.textContent = refresh.open ? 'Stop' : 'Dismiss';
    }
    for (const gone of standing.values()) gone.remove();
    others.hidden = refreshes.length === 0;
  }

  function built(job) {
    const node = make('div', 'refresh');
    node.dataset.job = job;
    node.append(make('div', 'lines'), make('button'));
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
      lost = !answer;
      draw();
      if (click && !answer) read();
      else timer = setTimeout(read, (said.again ?? IDLE) * 1000);
      if (click && answer?.league) Asker.act({ league: answer.league });
      if (answer?.basis !== undefined) Asker.stands(answer.basis);
    });
  }

  // every button whenever they wait on no answer; Sign in while no login
  // waits; Stop only while a refresh of the window's own is open, and Update
  // and a head's control only while none is, in a league the page shows as
  // its address holds it
  const fetchable = () => !unanswered && !said.round?.open && Asker.current() && !!Asker.league();
  function clickable() {
    button.disabled = !fetchable();
    stop.disabled = unanswered || !said.round?.open;
    signin.disabled = unanswered || said.login?.pending === true;
    retry.disabled = unanswered;
    for (const at of [offer, others, first]) {
      for (const act of at.querySelectorAll('button')) act.disabled = unanswered;
    }
    const inert = !fetchable();
    for (const act of heads.querySelectorAll('.control')) act.disabled = inert;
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
    if (!button.disabled) click('update', { address: Asker.address() });
  });

  stop.addEventListener('click', () => {
    if (!stop.disabled) click('update/stop', { job_id: said.round.job_id });
  });

  signin.addEventListener('click', () => {
    if (!signin.disabled) click('login', {});
  });

  retry.addEventListener('click', () => {
    if (!retry.disabled) click('retry', {});
  });

  heads.addEventListener('click', (event) => {
    const act = event.target.closest('.control');
    if (!act || !fetchable()) return;
    const { place } = act.closest('.row').dataset;
    click('update', { address: Asker.address(), place, fetch: act.dataset.fetch });
  });

  offer.addEventListener('click', (event) => {
    const act = event.target.closest('button');
    if (act && !unanswered) click('update', { address: Asker.address(), offer: Number(act.dataset.offer) });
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
    const { realm, league } = act.dataset;
    if (league === undefined) click('first', {});
    else click('update', { realm, name: league });
  });

  Asker.watch(draw);
  read();
})();
document.documentElement.classList.add('has-update');
