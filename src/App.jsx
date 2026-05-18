import { useState } from "react";
import MenuBar from "./components/MenuBar";
import AboutModal from "./components/AboutModal";
import DevConsole from "./components/DevConsole";
import "./App.css";

function App() {
  const [interacted, setInteracted] = useState(false);
  const [isAboutOpen, setIsAboutOpen] = useState(false);
  const [isDevConsoleOpen, setIsDevConsoleOpen] = useState(false);

  return (
    <>
      <MenuBar 
        onOpenAbout={() => setIsAboutOpen(true)} 
        isDevConsoleOpen={isDevConsoleOpen}
        onToggleDevConsole={() => setIsDevConsoleOpen(prev => !prev)}
      />
      <AboutModal isOpen={isAboutOpen} onClose={() => setIsAboutOpen(false)} />
      <DevConsole isOpen={isDevConsoleOpen} onClose={() => setIsDevConsoleOpen(false)} />

      <main className="app-container">
        {/* Background glowing decorative orbs */}
        <div className="orb orb-1"></div>
        <div className="orb orb-2"></div>

        {/* Glassmorphism Card */}
        <div className="glass-card">
          <div className="brand-badge">TAURI + REACT</div>
          <h1 className="title">Hello World</h1>
          <p className="subtitle">
            Welcome to the initial setup of Nezumi Engine. Crafted with rich aesthetics, sleek glassmorphism, and seamless desktop performance.
          </p>

          <div className="action-group">
            <button 
              id="explore-btn"
              className="btn-primary" 
              onClick={() => setInteracted(!interacted)}
            >
              {interacted ? "✨ System Initialized" : "🚀 Initialize Engine"}
            </button>
          </div>

          <div className="status-badge">
            <div className="status-dot"></div>
            <span>Tauri v2 Core Online</span>
          </div>
        </div>
      </main>
    </>
  );
}

export default App;

