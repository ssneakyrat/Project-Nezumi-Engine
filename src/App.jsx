import { useState } from "react";
import MenuBar from "./components/MenuBar";
import AboutModal from "./components/AboutModal";
import DevConsole from "./components/DevConsole";
import Viewport3D from "./components/Viewport3D";
import "./App.css";

function App() {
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

        {/* 3D Viewport Card */}
        <Viewport3D />
      </main>
    </>
  );
}

export default App;

