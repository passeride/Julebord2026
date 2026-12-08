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
const satellite = document.querySelector('.satellite');
if (satellite) {
  satellite.addEventListener('error', () => { satellite.hidden = true; });
  if (satellite.complete && !satellite.naturalWidth) satellite.hidden = true;
}
