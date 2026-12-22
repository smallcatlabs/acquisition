// The refresh: its lines, its one button and the page's one timer
// (`page.rs`, each script owns one thing). Update is the program's
// `acq refresh --apply` for the league the window stands in (one round a
// click), and Stop its cancel; the program answers each, and each
// reading, with all there is to draw: the round's document (`round`),
// whose texts are the terminal's sentences; what the last click was
// refused for (`refused`), until one is accepted; and the basis the store
// stands at (`basis`).
//
// It decides nothing: it draws the program's last answer, which takes the
// place of the one before it whole, and keeps nothing else of the
// refresh. Its lines are the document's texts, every key whose value is a
// text, in the document's order, so a text the round gains is drawn with
// no change here, and the refusal under them; its button reads Stop while
// the document says the round is `open` and Update otherwise; and it
// hands the basis to the asker, which asks again where the store moved
// past what the page shows. Lines equal to those drawn are left as they
// stand, so a selection in them stays.
//
// It reads as it starts, so a reload draws what the program holds, and
// again after each answer: when the round says (`again`) while it is
// open, else at the idle pace. What the program did not answer changes
// nothing drawn. It is said under the lines only while a person waits,
// the button on an answer or the lines on an open round, and an answer
// takes the words away. A reading that got no answer is made again at the
// same pace. A click that got none is never sent again: the page reads at
// once, the button waiting, and that reading says what the program
// recorded: whether the click took, but where the connection fell between
// the daemon's taking the job and the program's recording it.
//
// Its asks go through the asker, which alone speaks to the program.
//
// Update is clickable, and a click on it is sent, only while what the
// page shows is what its address holds (`Asker.current`).
//
// An answer of the refresh is drawn only where it was asked after the
// answer last drawn was asked and no click was made since it was asked.
'use strict';

(() => {
  // the seconds to the next reading while no round is open: how late a
  // window nobody touches draws what another program's refresh landed
  const IDLE = 5;
  const $ = (id) => document.getElementById(id);
  const button = $('update');
  const lines = $('refresh');
  // the program's last answer, and the lines drawn, as text
  let said = {};
  let written = '[]';
  let timer = null;
  // the button waits on an answer: the first reading's, or a click's
  let unanswered = true;
  // the number of the last ask sent, and the number an answer's ask must
  // pass to be drawn
  let sent = 0;
  let passed = 0;

  // the last answer drawn, and, where the last ask got none (`lost`) and
  // a person waits, that
  function draw(lost) {
    const texts = Object.entries(said.round ?? {}).filter(([, text]) => typeof text === 'string');
    if (said.refused) texts.push(['refused', said.refused.words]);
    if (lost && (unanswered || said.round?.open)) texts.push(['unanswered', Asker.NOT_ANSWERING]);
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
    button.textContent = said.round?.open ? 'Stop' : 'Update';
    clickable();
  }

  // an ask of the refresh, `click` where a person made it, and the next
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
      else timer = setTimeout(read, (said.round?.again ?? IDLE) * 1000);
      if (answer?.basis !== undefined) Asker.stands(answer.basis);
    });
  }

  // Stop whenever the button waits on no answer; Update only where the page
  // shows what its address holds
  function clickable() {
    button.disabled = unanswered || (!said.round?.open && !Asker.current());
  }

  function read() {
    ask(Asker.update('update'), false);
  }

  button.addEventListener('click', () => {
    if (unanswered || (!said.round?.open && !Asker.current())) return;
    unanswered = true;
    button.disabled = true;
    clearTimeout(timer);
    ask(said.round?.open
      ? Asker.update('update/stop', { job_id: said.round.job_id })
      : Asker.update('update', { address: Asker.address() }), true);
  });

  Asker.watch(clickable);
  read();
})();
