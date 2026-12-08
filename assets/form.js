for (const button of document.querySelectorAll('.copy')) {
  const input = button.parentElement.querySelector('input[readonly]');
  button.hidden = false;
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(input.value);
      button.textContent = 'Kopiert';
    } catch {
      input.select();
      button.textContent = 'Marker lenken og kopier';
    }
  };
}
const next = document.querySelector('#next');
if (next) {
  const first = document.querySelector('#first');
  const last = document.querySelector('#last');
  const back = document.querySelector('#back');
  next.hidden = back.hidden = false;
  last.hidden = true;
  next.onclick = () => {
    if (!first.querySelector('input').reportValidity()) return;
    first.hidden = true;
    last.hidden = false;
    last.querySelector('textarea').focus();
  };
  back.onclick = () => {
    last.hidden = true;
    first.hidden = false;
    next.focus();
  };
}
const satellite = document.querySelector('.satellite');
if (satellite) {
  satellite.addEventListener('error', () => { satellite.hidden = true; });
  if (satellite.complete && !satellite.naturalWidth) satellite.hidden = true;
}
