(() => {
  // Orthographic globe. The same projection places the coastline and the dart tip.
  const form = document.querySelector('#response');
  const button = document.querySelector('#draw');
  const redraw = document.querySelector('#redraw');
  const customMeal = document.querySelector('#custom-meal');
  const customToggle = document.querySelector('#custom-meal-toggle');
  const customLabel = document.querySelector('#custom-meal-label');
  const customDish = document.querySelector('#custom-dish');
  const canvas = button.querySelector('canvas');
  const ctx = canvas.getContext('2d');
  const result = document.querySelector('#landingssted');
  const reduceMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const rad = Math.PI / 180;
  const tilt = 27 * rad;
  let targetLon = 0, targetLat = 0;
  const size = canvas.width, center = size / 2, radius = center - 12;
  let longitude = -0.35;
  let landed = false;
  let selected;
  let start = null, startLon = 0, travel = 0;
  let visible = false, frame = 0, last = 0;
  let texture;
  const surface = [];

  function prepareSurface() {
    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const east = (x - center) / radius, north = (center - y) / radius;
        const z2 = 1 - east * east - north * north;
        if (z2 < 0) continue;
        const z = Math.sqrt(z2);
        const lat = Math.asin(north * Math.cos(tilt) + z * Math.sin(tilt));
        const lon = Math.atan2(east, z * Math.cos(tilt) - north * Math.sin(tilt));
        surface.push([4 * (y * size + x), Math.floor((lon / (2 * Math.PI) + .5) * 720),
          Math.min(359, Math.floor((.5 - lat / Math.PI) * 360)) * 720,
          .58 + .42 * Math.max(0, .78 * z - .45 * east + .35 * north)]);
      }
    }
  }

  async function loadTexture() {
    const response = await fetch('/land.json');
    if (!response.ok) throw new Error('Kartdata utilgjengelig');
    const polygons = await response.json();
    const map = document.createElement('canvas');
    map.width = 720; map.height = 360;
    const paint = map.getContext('2d');
    paint.fillStyle = '#154d5a';
    paint.fillRect(0, 0, 720, 360);
    paint.fillStyle = '#dacc92';
    for (const polygon of polygons) {
      paint.beginPath();
      for (const ring of polygon) {
        ring.forEach(([lon, lat], i) => {
          const x = (lon + 180) * 2, y = (90 - lat) * 2;
          if (!i) paint.moveTo(x, y); else paint.lineTo(x, y);
        });
        paint.closePath();
      }
      paint.fill('evenodd');
    }
    texture = paint.getImageData(0, 0, 720, 360).data;
  }

  function dart(progress) {
    const dx = targetLon - longitude;
    const x = center + radius * Math.cos(targetLat) * Math.sin(dx);
    const y = center - radius * (Math.sin(targetLat) * Math.cos(tilt)
      - Math.cos(targetLat) * Math.cos(dx) * Math.sin(tilt));
    const px = x + (1 - progress) * (size - x), py = y - (1 - progress) * y;
    ctx.save();
    ctx.translate(px, py); ctx.rotate(-.72);
    ctx.strokeStyle = '#fff8df'; ctx.lineWidth = 3;
    ctx.beginPath(); ctx.moveTo(0, 0); ctx.lineTo(35, 0); ctx.stroke();
    ctx.fillStyle = '#dc655a';
    ctx.beginPath(); ctx.moveTo(0, 0); ctx.lineTo(10, -5); ctx.lineTo(10, 5); ctx.fill();
    ctx.beginPath(); ctx.moveTo(24, 0); ctx.lineTo(31, -7); ctx.lineTo(40, -7);
    ctx.lineTo(35, 0); ctx.lineTo(40, 7); ctx.lineTo(31, 7); ctx.fill();
    ctx.restore();
  }

  let pixels;
  function paintGlobe(arrow) {
    if (!texture || !ctx) return;
    const offset = Math.floor(longitude / (2 * Math.PI) * 720);
    for (const [i, u, row, light] of surface) {
      const src = 4 * (row + ((u + offset) % 720 + 720) % 720);
      pixels.data[i] = texture[src] * light;
      pixels.data[i + 1] = texture[src + 1] * light;
      pixels.data[i + 2] = texture[src + 2] * light;
      pixels.data[i + 3] = 255;
    }
    ctx.putImageData(pixels, 0, 0);
    if (arrow >= 0) dart(arrow);
  }

  function updateCustomMeal() {
    customMeal.hidden = !landed;
    const writing = landed && customToggle.checked;
    customLabel.hidden = !writing;
    customDish.disabled = !writing;
    customDish.required = writing;
  }
  customToggle.addEventListener('change', () => {
    updateCustomMeal();
    if (!customDish.disabled) customDish.focus();
  });

  function reveal() {
    landed = true; start = null; longitude = targetLon;
    button.querySelector('span').textContent = 'Pilen har landet';
    selected.hidden = false;
    updateCustomMeal();
    selected.dataset.revealed = 'ja';
    redraw.hidden = cardsFor(selected.dataset.category).length < 2;
    document.querySelector('#after-draw').hidden = false;
    document.querySelector('#globus').classList.add('has-landed');
    paintGlobe(1);
  }

  function tick(now) {
    frame = 0;
    if (start !== null) {
      const progress = Math.min(1, (now - start) / 1750);
      longitude = startLon + travel * (1 - Math.pow(1 - Math.min(1, progress / .78), 3));
      if (progress === 1 || reduceMotion.matches) { reveal(); return; }
      paintGlobe(progress < .76 ? -1 : (progress - .76) / .24);
    } else if (visible && !landed && !reduceMotion.matches) {
      longitude = (longitude + Math.min(now - last, 80) * .00028) % (2 * Math.PI);
      paintGlobe(-1);
    } else { paintGlobe(landed ? 1 : -1); return; }
    last = now;
    if (visible || start !== null) frame = requestAnimationFrame(tick);
  }
  function wake() { if (!frame) { last = performance.now(); frame = requestAnimationFrame(tick); } }

  let loading;
  const observer = new IntersectionObserver(entries => {
    visible = entries[0].isIntersecting;
    if (visible) { ensureTexture(); wake(); }
  });
  observer.observe(button);
  reduceMotion.addEventListener('change', wake);
  function ensureTexture() {
    if (!ctx) { canvas.hidden = true; return; }
    if (!loading) loading = loadTexture().then(() => {
      prepareSurface(); pixels = ctx.createImageData(size, size);
      button.classList.add("globe-ready");
      wake();
    }).catch(() => { loading = undefined; });
  }

  async function shoot() {
    if (!selected || landed || start !== null) return;
    const drawing = selected;
    ensureTexture();
    await loading;
    if (drawing !== selected || landed || start !== null) return;
    if (reduceMotion.matches || !texture) { reveal(); return; }
    start = performance.now(); startLon = longitude;
    travel = ((targetLon - longitude) % (2 * Math.PI) + 2 * Math.PI) % (2 * Math.PI) + 2 * Math.PI;
    wake();
  }
  button.onclick = shoot;
  redraw.onclick = () => {
    if (!selected || !landed) return;
    const category = selected.dataset.category;
    const cards = cardsFor(category);
    if (cards.length < 2) return;
    const next = cards[(cards.indexOf(selected) + 1) % cards.length];
    form.elements.namedItem(`draw_${category}`).value = next.dataset.dish;
    selectCard(next, false);
    button.focus({preventScroll:true});
    shoot();
  };

  function go(id) {
    const section = document.getElementById(id);
    section.tabIndex = -1;
    section.focus({preventScroll:true});
    section.scrollIntoView({behavior:reduceMotion.matches ? 'instant' : 'smooth', block:'start'});
  }
  function choice(name) {
    return form.querySelector(`input[name="${name}"]:checked`)?.value;
  }
  function cardsFor(category) {
    return [...result.children].filter(item => item.dataset.category === category);
  }
  function selectCard(card, remember) {
    if (selected) selected.hidden = true;
    selected = card;
    landed = false;
    start = null;
    redraw.hidden = true;
    updateCustomMeal();
    button.querySelector('span').textContent = 'Trykk på globusen';
    document.querySelector('#after-draw').hidden = true;
    document.querySelector('#globus').classList.remove('has-landed');
    if (!selected) return;

    targetLat = Number(selected.dataset.lat) * rad;
    targetLon = Number(selected.dataset.lon) * rad;
    if (remember && (selected.dataset.saved === 'ja' || selected.dataset.revealed === 'ja')) reveal();
    else wake();
  }
  function sync() {
    const attending = choice('availability') === 'Ja';
    document.getElementById('bidrag').hidden = !attending;
    const bringing = attending && choice('bring') === 'ja';
    document.getElementById('rett').hidden = !bringing;
    for (const input of form.querySelectorAll('[name="category"]')) {
      input.disabled = !bringing;
      input.required = bringing;
    }
    const category = choice('category');
    const current = form.elements.namedItem(`draw_${category}`)?.value;
    const card = bringing && cardsFor(category).find(item => item.dataset.dish === current);
    if (card !== selected) selectCard(card, true);
    document.getElementById('globus').hidden = !selected;
    for (const input of form.querySelectorAll('[name="bring"]')) {
      input.disabled = !attending;
      input.required = attending;
    }
    return bringing;
  }
  const actions = document.querySelectorAll('[data-next], [data-previous]');
  for (const action of actions) {
    action.hidden = false;
    action.onclick = () => {
      const attending = choice('availability') === 'Ja';
      const bringing = sync();
      const input = action.dataset.next && form.querySelector(`input[name="${action.dataset.next}"]`);
      if (action.dataset.next) {
        if (!input || !input.reportValidity()) return;
        go(action.dataset.next === 'availability'
          ? (attending ? 'bidrag' : 'detaljer')
          : action.dataset.next === 'bring' ? (bringing ? 'rett' : 'detaljer') : 'globus');
      } else {
        go(bringing ? (selected ? 'globus' : 'rett') : attending ? 'bidrag' : 'oppmote');
      }
    };
  }
  form.addEventListener('change', sync);
  form.addEventListener('submit', event => {
    if (sync() && !landed) { event.preventDefault(); go('globus'); button.focus({preventScroll:true}); }
  });
  sync();
})();
