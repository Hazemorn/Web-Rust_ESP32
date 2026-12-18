// TODO: опрашивать /api/data каждые 500 мс и обновлять DOM.
// TODO: рисовать живой график на canvas.
// TODO: POST /api/cmd с телом {"led": true|false} по кнопкам.

const $ = (id) => document.getElementById(id);

async function refresh() {
  // const data = await fetch('/api/data').then((r) => r.json());
  // $('adc').textContent = data.adc;
  // ...
}

async function sendLed(on) {
  // await fetch('/api/cmd', {
  //   method: 'POST',
  //   headers: { 'Content-Type': 'application/json' },
  //   body: JSON.stringify({ led: on }),
  // });
}

$('led-on').addEventListener('click', () => sendLed(true));
$('led-off').addEventListener('click', () => sendLed(false));

// setInterval(refresh, 500);
// refresh();
