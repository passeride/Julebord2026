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

const mapContainer = document.querySelector('#street-map');
if (mapContainer) {
  const observer = new IntersectionObserver(entries => {
    if (!entries.some(entry => entry.isIntersecting)) return;
    observer.disconnect();
    showStreetMap(mapContainer);
  }, {rootMargin: '300px'});
  observer.observe(mapContainer.parentElement);
}

async function showStreetMap(container) {
  const query = new URL('https://api.kartverket.no/adresser/v1/sok');
  query.search = new URLSearchParams({
    sok: container.dataset.address.replace(/[,\s]+/g, ' ').trim(),
    treffPerSide: '2',
    utkoordsys: '4258'
  });
  try {
    const response = await fetch(query, {referrerPolicy: 'no-referrer', credentials: 'omit'});
    if (!response.ok) return;
    const {adresser} = await response.json();
    if (!Array.isArray(adresser) || adresser.length !== 1) return;
    const {lat, lon} = adresser[0].representasjonspunkt;
    if (!Number.isFinite(lat) || !Number.isFinite(lon) || Math.abs(lat) >= 85 || Math.abs(lon) > 180) return;

    const width = .005 / Math.cos(lat * Math.PI / 180);
    const params = new URLSearchParams({
      bbox: [lon - width, lat - .003, lon + width, lat + .003].join(','),
      layer: 'mapnik', marker: [lat, lon].join(',')
    });
    const frame = document.createElement('iframe');
    frame.title = 'Gatekart over ' + container.dataset.address;
    frame.referrerPolicy = 'origin';
    frame.src = 'https://www.openstreetmap.org/export/embed.html?' + params;
    container.append(frame);
    container.hidden = false;
    const link = container.parentElement.querySelector('.map-link');
    link.href = 'https://www.openstreetmap.org/?mlat=' + lat + '&mlon=' + lon + '#map=17/' + lat + '/' + lon;
  } catch {
    // The server-rendered address and search link remain available.
  }
}
