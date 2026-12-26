(() => {
  document.addEventListener("dragover", (e) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = "copy";
    document.body.classList.add("drag");
  });
  document.addEventListener("dragleave", (e) => {
    if (!e.relatedTarget) document.body.classList.remove("drag");
  });
  document.addEventListener("drop", (e) => {
    e.preventDefault();
    document.body.classList.remove("drag");
    const files = Array.from(e.dataTransfer.files);
    if (files.length)
      window.chrome.webview.postMessageWithAdditionalObjects("files", files);
  });
})();
