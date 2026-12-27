// Shared by the video information WebView and the main controls.
function makeBackdrop(root) {
  const [base, layer] = root.querySelectorAll(":scope > canvas");
  let previous = "";
  return (rgb) => {
    if (previous === rgb) return;
    const ctx = layer.getContext("2d");
    if (!rgb) {
      base.getContext("2d").clearRect(0, 0, 32, 40);
      ctx.clearRect(0, 0, 32, 40);
      previous = "";
      return;
    }
    if (previous) base.getContext("2d").drawImage(layer, 0, 0);
    const data = atob(rgb);
    const image = ctx.createImageData(32, 40);
    for (let i = 0, j = 0; i < data.length;) {
      image.data[j++] = data.charCodeAt(i++);
      image.data[j++] = data.charCodeAt(i++);
      image.data[j++] = data.charCodeAt(i++);
      image.data[j++] = 255;
    }
    ctx.putImageData(image, 0, 0);
    if (previous) layer.animate({ opacity: [0, 1] }, 110);
    previous = rgb;
  };
}

function addGrips(root, side, resize) {
  for (const direction of [side, "s", "s" + side]) {
    const grip = document.createElement("div");
    grip.className = "grip grip-" + direction;
    grip.title = "拖动调整大小，双击恢复默认尺寸";
    root.append(grip);
    grip.ondblclick = () => resize({ reset: true });
    grip.onpointerdown = (start) => {
      if (start.button !== 0 || !start.isPrimary) return;
      start.preventDefault();
      const { width, height } = root.getBoundingClientRect();
      const id = start.pointerId;
      grip.setPointerCapture(id);
      root.classList.add("resizing");
      let frame, pending, changed = false;
      const flush = () => {
        frame = 0;
        if (pending) {
          resize(pending);
          changed = true;
        }
        pending = null;
      };
      grip.onpointermove = (e) => {
        if (e.pointerId !== id) return;
        const dx = e.screenX - start.screenX, dy = e.screenY - start.screenY;
        pending = {};
        if (direction.includes(side)) pending.width = width + dx * (side === "w" ? -1 : 1);
        if (direction.includes("s")) pending.height = height + dy;
        if (!frame) frame = requestAnimationFrame(flush);
      };
      grip.onlostpointercapture = () => {
        cancelAnimationFrame(frame);
        flush();
        if (changed) resize({ done: true });
        root.classList.remove("resizing");
        grip.onpointermove = grip.onlostpointercapture = null;
      };
    };
  }
}
