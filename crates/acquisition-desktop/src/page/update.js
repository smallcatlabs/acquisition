// The refresh: its lines, its one button and the page's one timer
// (`page.rs`, each script owns one thing). Update is the program's
// `acq refresh --apply` for the league the window stands in (one round a
// click), and Stop its cancel; the program answers each with the round's
// document (`round`), whose texts are the terminal's sentences; the basis
// the store stands at (`basis`); and when to read them again (`again`).
//
// It decides nothing: it draws the document's texts, every key whose
// value is a text, in the document's order, so a text the round gains is
// drawn with no change here; its button reads Stop while the document
// says the round is `open` and Update otherwise; it hands the basis to
// the asker, which asks again where the store moved past what the page
// shows; and it reads again when `again` says, and never else. It reads
// once as it starts, so a reload draws the round the program holds;
// before any click there is no round, and nothing is drawn. Lines equal
// to those drawn are left as they stand, so a selection in them stays.
//
// A click's refusal stands under the lines until the next click's answer;
// that the program does not answer, until it does.
// Its asks go through the asker, which alone speaks to the program.
//
// Update is clickable, and a click on it is sent, only while what the
// page shows is what its address holds (`Asker.current`).
//
// An answer of the round is drawn only where it was asked after the
// answer last drawn was asked and no click was made since it was asked.
'use strict';

(() => {
  const $ = (id) => document.getElementById(id);
  const button = $('update');
  const lines = $('refresh');
  // the round's document, and the lines drawn, as text
  let round = {};
  let written = '[]';
  // the program's last refusal, or that it does not answer
  let refusal = null;
  let again = null;
  let timer = null;
  // the round is not read yet, or a click on the button is unanswered
  let unanswered = true;
  // the number of the last ask of the round sent, and the number an
  // answer's ask must pass to be drawn
  let sent = 0;
  let passed = 0;

  function draw() {
    const texts = Object.entries(round).filter(([, text]) => typeof text === 'string');
    if (refusal) texts.push(['refused', refusal.words]);
    if (JSON.stringify(texts) !== written) {
      written = JSON.stringify(texts);
      lines.replaceChildren(...texts.map(([key, text]) => {
        const line = document.createElement('div');
        line.dataset.key = key;
        line.textContent = text;
        return line;
      }));
      lines.hidden = texts.length === 0;
    }
    button.textContent = round.open ? 'Stop' : 'Update';
    unanswered = false;
    clickable();
    clearTimeout(timer);
    timer = again === null ? null : setTimeout(read, again * 1000);
  }

  // an ask of the round, `click` where a person made it: its answer, or
  // the words of a refusal under the lines drawn before, drawn where it
  // passes every answer drawn and every click since. A refusal the program
  // made has a kind; where the program does not answer there is none
  function ask(answer, click) {
    if (click) passed = sent;
    sent += 1;
    const mine = sent;
    answer.then(({ ok, body }) => {
      if (mine <= passed) return;
      passed = mine;
      if (!ok) {
        refusal = body;
      } else {
        round = body.round ?? {};
        again = body.again;
        if (click || refusal?.kind === undefined) refusal = null;
      }
      draw();
      if (ok && body.basis !== undefined) Asker.stands(body.basis);
    });
  }

  // Stop whenever the button waits on no answer; Update only where the page
  // shows what its address holds
  function clickable() {
    button.disabled = unanswered || (!round.open && !Asker.current());
  }

  function read() {
    timer = null;
    ask(Asker.update('update'), false);
  }

  button.addEventListener('click', () => {
    if (unanswered || (!round.open && !Asker.current())) return;
    unanswered = true;
    button.disabled = true;
    clearTimeout(timer);
    timer = null;
    ask(round.open
      ? Asker.update('update/stop', { job_id: round.job_id })
      : Asker.update('update', { address: Asker.address() }), true);
  });

  Asker.watch(clickable);
  read();
})();
