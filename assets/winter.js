(() => {
  const cover = document.querySelector('.cover');
  const snow = document.querySelector('#snow');
  const paint = snow.getContext('2d');
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const tiltButton = cover.querySelector('.motion-toggle');
  const flakes = Array.from({length: 85}, () => ({
    x: Math.random(), y: Math.random(), size: 0.7 + Math.random() * 2.8, phase: Math.random() * 6.28
  }));
  let coverVisible = false;
  let animation = 0;
  let last = 0;
  let width, height, density;

  function tilt(x, y) {
    if (reduced.matches) return;
    cover.style.setProperty('--tilt-x', Math.max(-5, Math.min(5, x)) + 'deg');
    cover.style.setProperty('--tilt-y', Math.max(-5, Math.min(5, y)) + 'deg');
  }
  cover.addEventListener('pointermove', event => {
    if (event.pointerType === 'mouse') tilt((event.clientY / innerHeight - .5) * -8, (event.clientX / innerWidth - .5) * 8);
  });
  cover.addEventListener('pointerleave', () => tilt(0, 0));
  if ('DeviceOrientationEvent' in window && matchMedia('(pointer: coarse)').matches && !reduced.matches) {
    tiltButton.hidden = false;
    tiltButton.onclick = async () => {
      try {
        if (DeviceOrientationEvent.requestPermission && await DeviceOrientationEvent.requestPermission() !== 'granted') throw Error();
        window.addEventListener('deviceorientation', event => {
          if (event.gamma !== null && event.beta !== null && coverVisible) tilt((event.beta - 45) / 9, event.gamma / 6);
        }, {passive:true});
        tiltButton.hidden = true;
      } catch { tiltButton.textContent = 'Tilt er ikke tilgjengelig'; tiltButton.disabled = true; }
    };
  }
  new IntersectionObserver(([entry]) => { coverVisible = entry.isIntersecting; }).observe(cover);
  if (paint) {
    function size() {
      width = snow.clientWidth;
      height = snow.clientHeight;
      density = Math.min(2, devicePixelRatio);
      snow.width = width * density;
      snow.height = height * density;
      paint.setTransform(density,0,0,density,0,0);
    }
    function frame(now) {
      animation = 0;
      if (document.hidden || reduced.matches) return;
      const delta = Math.min(40, now - last);
      paint.clearRect(0,0,width,height);
      for (const flake of flakes) {
        flake.y = (flake.y + delta * (.012 + flake.size * .014) / height) % 1;
        paint.fillStyle = flake.size > 2.3 ? '#fff6d69c' : '#ffffff67';
        paint.beginPath();
        paint.arc(flake.x * width + Math.sin(now / 2000 + flake.phase) * 17, flake.y * height, flake.size, 0, Math.PI * 2);
        paint.fill();
      }
      last = now;
      animation = requestAnimationFrame(frame);
    }
    function wake() {
      if (animation || document.hidden || reduced.matches) return;
      last = performance.now();
      animation = requestAnimationFrame(frame);
    }
    size();
    new ResizeObserver(size).observe(snow);
    wake();
    document.addEventListener('visibilitychange', wake);
    reduced.addEventListener('change', wake);
  }
})();
