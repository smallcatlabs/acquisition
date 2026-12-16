// The refresh: its lines, its one button and the page's one timer
// (`page.rs`, each script owns one thing). Update is the program's
// `acq refresh --apply` for the league the window stands in (one round a
// click), and Stop its cancel; the program answers each with the round's
// document, whose texts are the terminal's sentences.
//
// It decides nothing: it draws the document's texts, every key whose
// value is a text, in the document's order, so a text the round gains is
// drawn with no change here; its button reads Stop while the document
// says the round is `open` and Update otherwise; and it reads the round
// again when the document's `again` says, and never else. It reads the
// round once as it starts, so a reload draws the round the program
// holds; before any click the program answers `{}`, and nothing is read
// again. A refusal's words stand under the lines until the next answer.
// Its asks go through the asker, which alone speaks to the program.
//
// A click on Update is sent once no ask of the window is unanswered,
// with the address the last answer gave, so it refreshes the league the
// page shows.
//
// An answer of the round is drawn only where it was asked after the
// answer last drawn was asked and no click was made since it was asked.
'use strict';

(() => {
  const $ = (id) => document.getElementById(id);
  const button = $('update');
  const lines = $('refresh');
  let drawn = {};
  let timer = null;
  // the number of the last ask of the round sent, and the number an
  // answer's ask must pass to be drawn
  let sent = 0;
  let passed = 0;

  function draw(doc, refused) {
    drawn = doc;
    lines.replaceChildren();
    for (const [key, text] of Object.entries(doc)) {
      if (typeof text !== 'string') continue;
      const line = document.createElement('div');
      line.dataset.key = key;
      line.textContent = text;
      lines.append(line);
    }
    if (refused) {
      const line = document.createElement('div');
      line.dataset.key = 'refused';
      line.textContent = refused;
      lines.append(line);
    }
    lines.hidden = lines.childElementCount === 0;
    button.textContent = doc.open ? 'Stop' : 'Update';
    button.disabled = false;
    clearTimeout(timer);
    timer = doc.again === undefined ? null : setTimeout(read, doc.again * 1000);
  }

  // an ask of the round, `click` where a person made it: its answer, the
  // document or the words of a refusal under the lines drawn before,
  // drawn where it passes every answer drawn and every click since
  function ask(answer, click) {
    if (click) passed = sent;
    sent += 1;
    const mine = sent;
    answer.then(({ ok, body }) => {
      if (mine <= passed) return;
      passed = mine;
      if (ok) draw(body, null);
      else draw(drawn, body.words);
    });
  }

  function read() {
    timer = null;
    ask(Asker.update('update'), false);
  }

  button.addEventListener('click', () => {
    button.disabled = true;
    clearTimeout(timer);
    timer = null;
    ask(drawn.open
      ? Asker.update('update/stop', { job_id: drawn.job_id })
      : Asker.settled().then((address) => Asker.update('update', { address })), true);
  });

  read();
})();
