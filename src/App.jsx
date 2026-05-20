import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SceneProvider } from "./context/SceneProvider";
import MenuBar from "./components/MenuBar";
import AboutModal from "./components/AboutModal";
import DevConsole from "./components/DevConsole";
import InfoHUD from "./components/InfoHUD";
import ToolDock from "./components/ToolDock";
import SceneTreePanel from "./components/SceneTreePanel";
import InspectorPanel from "./components/InspectorPanel";
import LoadingModal from "./components/ui/LoadingModal";
import AssetEditorPanel from "./components/AssetEditorPanel";
import TerrainEditorPanel from "./components/TerrainEditorPanel";
import { loadWorkspace, unloadWorkspace } from "./utils/workspaceLoader";
const hexToRgba = (hex, alpha = 1.0) => {
  if (!hex || hex.length < 7) return [0.0, 0.0, 0.0, alpha];
  const r = parseInt(hex.slice(1, 3), 16) / 255.0;
  const g = parseInt(hex.slice(3, 5), 16) / 255.0;
  const b = parseInt(hex.slice(5, 7), 16) / 255.0;
  return [r, g, b, alpha];
};

function App() {
  const [workspace, setWorkspace] = useState("select");
  const [isAboutOpen, setIsAboutOpen] = useState(false);
  const [isDevConsoleOpen, setIsDevConsoleOpen] = useState(false);
  const [isInfoHudOpen, setIsInfoHudOpen] = useState(false);
  const [isSceneTreeOpen, setIsSceneTreeOpen] = useState(true);
  const [isInspectorOpen, setIsInspectorOpen] = useState(true);
  const [isTerrainEditorOpen, setIsTerrainEditorOpen] = useState(true);

  const [targetFpsCap, setTargetFpsCap] = useState(120); // 120 FPS default
  const [vsync, setVsync] = useState(true); // VSync ON default
  const [wireframe, setWireframe] = useState(false); // Wireframe overlay OFF default
  const [wireframeColor, setWireframeColor] = useState("#000000"); // Wireframe color default to black

  const [isLoading, setIsLoading] = useState(false);
  const [loadingTitle, setLoadingTitle] = useState("Loading Workspace");
  const [loadingStatus, setLoadingStatus] = useState("Preparing...");

  const handleSelectWorkspace = async (selected) => {
    // Exiting current workspace
    if (selected === "select" && workspace !== "select") {
      setIsLoading(true);
      setLoadingTitle("Tearing Down Workspace");
      try {
        await unloadWorkspace(workspace, setLoadingStatus);
      } catch (err) {
        console.error("Failed to unload workspace:", err);
      }
      setWorkspace("select");
      setIsSceneTreeOpen(false);
      setIsInspectorOpen(false);
      setIsInfoHudOpen(false);
      setIsLoading(false);
      return;
    }

    // Entering a new workspace
    if (selected !== "select") {
      setIsLoading(true);
      setLoadingTitle(selected === "scene" ? "Loading Scene Editor" : selected === "terrain" ? "Loading Terrain Editor" : "Loading Asset Manager");
      try {
        await loadWorkspace(selected, setLoadingStatus);
      } catch (err) {
        console.error("Failed to load workspace:", err);
      }
      setWorkspace(selected);
      if (selected === "scene") {
        setIsSceneTreeOpen(true);
        setIsInspectorOpen(true);
        setIsInfoHudOpen(false);
      } else if (selected === "terrain") {
        setIsSceneTreeOpen(false);
        setIsInspectorOpen(false);
        setIsInfoHudOpen(false);
        setIsTerrainEditorOpen(true);
      } else if (selected === "assets") {
        setIsSceneTreeOpen(false);
        setIsInspectorOpen(false);
        setIsInfoHudOpen(false);
        setIsTerrainEditorOpen(false);
      }
      setIsLoading(false);
    }
  };

  const keysPressed = useRef({ w: false, s: false, a: false, d: false });
  const mouseButtons = useRef({ left: false, middle: false });
  const perfSettings = useRef({ targetFpsCap: 120, vsync: true, wireframe: false, wireframeColor: [0.0, 0.0, 0.0, 1.0] });

  const syncInputState = () => {
    invoke('push_input_state', {
      keyW: keysPressed.current.w,
      keyS: keysPressed.current.s,
      keyA: keysPressed.current.a,
      keyD: keysPressed.current.d,
      mouseLeft: mouseButtons.current.left,
      mouseMiddle: mouseButtons.current.middle,
      targetFpsCap: perfSettings.current.targetFpsCap,
      vsync: perfSettings.current.vsync,
      wireframe: perfSettings.current.wireframe,
      wireframeColor: perfSettings.current.wireframeColor
    }).catch(err => console.error("Failed to push input state:", err));
  };

  const handleFpsCapChange = (newCap) => {
    setTargetFpsCap(newCap);
    perfSettings.current.targetFpsCap = newCap;
    syncInputState();
  };

  const handleVsyncChange = (newVsync) => {
    setVsync(newVsync);
    perfSettings.current.vsync = newVsync;
    syncInputState();
  };

  const handleWireframeChange = (newWireframe) => {
    setWireframe(newWireframe);
    perfSettings.current.wireframe = newWireframe;
    syncInputState();
  };

  const handleWireframeColorChange = (newColor) => {
    setWireframeColor(newColor);
    perfSettings.current.wireframeColor = hexToRgba(newColor, 1.0);
    syncInputState();
  };

  useEffect(() => {
    const handleKeyDown = (e) => {
      if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA') return;
      const key = e.key.toLowerCase();
      if (['w', 's', 'a', 'd'].includes(key)) {
        if (!keysPressed.current[key]) {
          keysPressed.current[key] = true;
          syncInputState();
        }
      }
    };

    const handleKeyUp = (e) => {
      if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA') return;
      const key = e.key.toLowerCase();
      if (['w', 's', 'a', 'd'].includes(key)) {
        if (keysPressed.current[key]) {
          keysPressed.current[key] = false;
          syncInputState();
        }
      }
    };

    const handleMouseDown = (e) => {
      if (e.target.closest('.menu-bar-container, .dev-console-overlay, .about-modal-overlay, .nezumi-panel-container, .nezumi-tool-dock-container')) return;
      if (e.button === 0) { // Left click
        mouseButtons.current.left = true;
        syncInputState();
      } else if (e.button === 1) { // Middle click
        mouseButtons.current.middle = true;
        syncInputState();
      }
    };

    const handleMouseUp = (e) => {
      if (e.button === 0 && mouseButtons.current.left) {
        mouseButtons.current.left = false;
        syncInputState();
      } else if (e.button === 1 && mouseButtons.current.middle) {
        mouseButtons.current.middle = false;
        syncInputState();
      }
    };

    const handleMouseMove = (e) => {
      if (mouseButtons.current.left || mouseButtons.current.middle) {
        invoke('update_camera_delta', {
          deltaX: e.movementX,
          deltaY: e.movementY,
          scrollDelta: 0.0
        }).catch(err => console.error("Failed to update camera delta:", err));
      }
    };

    const handleWheel = (e) => {
      if (e.target.closest('.menu-bar-container, .dev-console-overlay, .about-modal-overlay, .nezumi-panel-container, .nezumi-tool-dock-container')) return;
      invoke('update_camera_delta', {
        deltaX: 0.0,
        deltaY: 0.0,
        scrollDelta: e.deltaY
      }).catch(err => console.error("Failed to update scroll delta:", err));
    };

    const handleContextMenu = (e) => {
      if (!e.target.closest('.menu-bar-container, .dev-console-overlay, .about-modal-overlay, .nezumi-panel-container, .nezumi-tool-dock-container')) {
        e.preventDefault(); // Disable right click modal menu on 3D render surface
      }
    };

    window.addEventListener('keydown', handleKeyDown);
    window.addEventListener('keyup', handleKeyUp);
    window.addEventListener('mousedown', handleMouseDown);
    window.addEventListener('mouseup', handleMouseUp);
    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('wheel', handleWheel, { passive: true });
    window.addEventListener('contextmenu', handleContextMenu);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
      window.removeEventListener('keyup', handleKeyUp);
      window.removeEventListener('mousedown', handleMouseDown);
      window.removeEventListener('mouseup', handleMouseUp);
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('wheel', handleWheel);
      window.removeEventListener('contextmenu', handleContextMenu);
    };
  }, []);

  return (
    <SceneProvider key={workspace}>
      <MenuBar 
        workspace={workspace}
        onSelectWorkspace={handleSelectWorkspace}
        onOpenAbout={() => setIsAboutOpen(true)} 
        isDevConsoleOpen={isDevConsoleOpen}
        onToggleDevConsole={() => setIsDevConsoleOpen(prev => !prev)}
        isInfoHudOpen={isInfoHudOpen}
        onToggleInfoHud={() => setIsInfoHudOpen(prev => !prev)}
        isSceneTreeOpen={isSceneTreeOpen}
        onToggleSceneTree={() => setIsSceneTreeOpen(prev => !prev)}
        isInspectorOpen={isInspectorOpen}
        onToggleInspector={() => setIsInspectorOpen(prev => !prev)}
      />
      <ToolDock
        workspace={workspace}
        onSelectWorkspace={handleSelectWorkspace}
        isInfoHudOpen={isInfoHudOpen}
        onToggleInfoHud={() => setIsInfoHudOpen(prev => !prev)}
        isSceneTreeOpen={isSceneTreeOpen}
        onToggleSceneTree={() => setIsSceneTreeOpen(prev => !prev)}
        isInspectorOpen={isInspectorOpen}
        onToggleInspector={() => setIsInspectorOpen(prev => !prev)}
        isTerrainEditorOpen={isTerrainEditorOpen}
        onToggleTerrainEditor={() => setIsTerrainEditorOpen(prev => !prev)}
      />
      <AboutModal isOpen={isAboutOpen} onClose={() => setIsAboutOpen(false)} />
      <DevConsole isOpen={isDevConsoleOpen} onClose={() => setIsDevConsoleOpen(false)} />
      <LoadingModal isOpen={isLoading} title={loadingTitle} statusText={loadingStatus} />
      
      
      {workspace !== "select" && (
        <InfoHUD 
          isOpen={isInfoHudOpen} 
          onToggle={() => setIsInfoHudOpen(prev => !prev)} 
          targetFpsCap={targetFpsCap}
          onFpsCapChange={handleFpsCapChange}
          vsync={vsync}
          onVsyncChange={handleVsyncChange}
          wireframe={wireframe}
          onWireframeChange={handleWireframeChange}
          wireframeColor={wireframeColor}
          onWireframeColorChange={handleWireframeColorChange}
        />
      )}

      {workspace === "scene" && (
        <>
          <SceneTreePanel isOpen={isSceneTreeOpen} onToggle={() => setIsSceneTreeOpen(prev => !prev)} />
          <InspectorPanel isOpen={isInspectorOpen} onToggle={() => setIsInspectorOpen(prev => !prev)} workspace={workspace} />
        </>
      )}

      {workspace === "terrain" && (
        <>
          <TerrainEditorPanel isOpen={isTerrainEditorOpen} onToggle={() => setIsTerrainEditorOpen(prev => !prev)} />
          <InspectorPanel isOpen={isInspectorOpen} onToggle={() => setIsInspectorOpen(prev => !prev)} workspace={workspace} />
        </>
      )}

      {workspace === "assets" && (
        <AssetEditorPanel />
      )}

      <main className="app-container">
      </main>
    </SceneProvider>
  );
}

export default App;
