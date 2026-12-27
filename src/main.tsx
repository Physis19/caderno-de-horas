import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/newsreader/index.css";
import "./temas/temas.css";
import { Principal } from "./telas/Principal";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Principal />
  </React.StrictMode>,
);
