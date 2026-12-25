import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

// Disable browser right-click menu ("Save image as", "Inspect", etc.) for a native desktop feel,
// while preserving native copy/paste inside text inputs.
window.addEventListener("contextmenu", (e) => {
  const target = e.target as HTMLElement | null;
  if (
    target &&
    (target.tagName === "INPUT" ||
      target.tagName === "TEXTAREA" ||
      target.isContentEditable)
  ) {
    return;
  }
  e.preventDefault();
});

// Prevent browser-only shortcuts (print, view-source, reload) in production builds.
if (import.meta.env.PROD) {
  window.addEventListener("keydown", (e) => {
    const key = e.key.toLowerCase();
    if (
      e.key === "F5" ||
      ((e.ctrlKey || e.metaKey) && (key === "r" || key === "p" || key === "u"))
    ) {
      e.preventDefault();
    }
  });
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
