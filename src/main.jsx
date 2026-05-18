import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { EngineProvider } from "./context/EngineProvider";

ReactDOM.createRoot(document.getElementById("root")).render(
  <React.StrictMode>
    <EngineProvider>
      <App />
    </EngineProvider>
  </React.StrictMode>,
);

