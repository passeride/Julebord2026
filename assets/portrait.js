const panel = document.querySelector('#portretter');
const byId = id => document.getElementById(id);
const video = byId('viewfinder');
const preview = byId('preview');
const review = byId('review');
const consent = byId('consent');
const publish = byId('publish');
const report = byId('photo-status');
let stream, objectUrl, jpeg;

function closeCamera() {
  stream?.getTracks().forEach(track => track.stop());
  stream = undefined;
  video.srcObject = null;
  video.hidden = byId('capture').hidden = byId('close-camera').hidden = true;
}
window.addEventListener('pagehide', closeCamera);
byId('close-camera').onclick = closeCamera;
byId('portrait-controls').hidden = false;
byId('camera').hidden = !navigator.mediaDevices?.getUserMedia;
byId('camera').onclick = async () => {
  const button = byId('camera');
  button.disabled = true;
  closeCamera();
  report.textContent = '';
  try {
    stream = await navigator.mediaDevices.getUserMedia({video:{facingMode:'user'}, audio:false});
    video.srcObject = stream;
    video.hidden = byId('capture').hidden = byId('close-camera').hidden = false;
  } catch { report.textContent = 'Kameraet kunne ikke åpnes. Du kan velge et bilde fra mobilen.'; }
  finally { button.disabled = false; }
};

function showImage(source, width, height) {
  if (!width || !height) return;
  const canvas = document.createElement('canvas');
  const edge = Math.min(width, height);
  canvas.width = canvas.height = 640;
  canvas.getContext('2d').drawImage(source, (width-edge)/2, (height-edge)/2, edge, edge, 0, 0, 640, 640);
  closeCamera();
  canvas.toBlob(blob => {
    if (!blob) return;
    if (objectUrl) URL.revokeObjectURL(objectUrl);
    objectUrl = URL.createObjectURL(blob);
    jpeg = canvas.toDataURL('image/jpeg', .82).split(',')[1];
    preview.src = objectUrl;
    consent.checked = false;
    publish.disabled = true;
    review.hidden = false;
  }, 'image/jpeg', .82);
}
byId('capture').onclick = () => showImage(video, video.videoWidth, video.videoHeight);
byId('picture').onchange = async event => {
  const file = event.target.files[0];
  if (!file) return;
  try {
    if (file.size > 20_000_000) throw Error();
    const image = await createImageBitmap(file);
    showImage(image, image.width, image.height);
    image.close();
    report.textContent = '';
  } catch { report.textContent = 'Bildet kunne ikke åpnes. Prøv et mindre JPEG- eller PNG-bilde.'; }
  event.target.value = '';
};
byId('discard').onclick = () => {
  URL.revokeObjectURL(objectUrl);
  preview.removeAttribute('src');
  objectUrl = jpeg = undefined;
  consent.checked = false;
  publish.disabled = review.hidden = true;
};
consent.onchange = () => { publish.disabled = !consent.checked; };
async function update(button, options) {
  button.disabled = true;
  try {
    const response = await fetch(panel.dataset.endpoint, options);
    if (!response.ok) throw Error();
    location.hash = 'portretter';
    location.reload();
  } catch {
    report.textContent = 'Endringen kunne ikke lagres. Prøv igjen.';
    button.disabled = false;
  }
}
publish.onclick = () => {
  if (consent.checked && jpeg) update(publish, {method:'POST', headers:{'Content-Type':'application/json'},
    body: JSON.stringify({consent:true, jpeg})});
};
const remove = byId('remove-portrait');
if (remove) remove.onclick = () => update(remove, {method:'DELETE'});
