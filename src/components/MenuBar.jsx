import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./MenuBar.css";

export default function MenuBar({ 
  workspace,
  onSelectWorkspace,
  onOpenAbout, 
  isDevConsoleOpen, 
  onToggleDevConsole, 
  isInfoHudOpen, 
  onToggleInfoHud,
  isSceneTreeOpen,
  onToggleSceneTree,
  isInspectorOpen,
  onToggleInspector
}) {
  const [activeMenu, setActiveMenu] = useState(null);
  const menuBarRef = useRef(null);
  const [toast, setToast] = useState({ message: "", type: "", visible: false });
  const toastTimeoutRef = useRef(null);

  const showToast = (message, type = "info") => {
    if (toastTimeoutRef.current) {
      clearTimeout(toastTimeoutRef.current);
    }
    setToast({ message, type, visible: true });
    toastTimeoutRef.current = setTimeout(() => {
      setToast(prev => ({ ...prev, visible: false }));
    }, 3000);
  };

  const handleSave = async () => {
    if (workspace !== "scene" && workspace !== "terrain") {
      console.warn("Saving is only available within scene or terrain editors.");
      return;
    }
    try {
      console.log(`Saving workspace: ${workspace}...`);
      await invoke("save_workspace_scene", { workspaceType: workspace });
      console.log("Workspace saved successfully.");
      showToast("Workspace saved successfully!", "success");
    } catch (err) {
      console.error("Failed to save workspace:", err);
      showToast(`Failed to save workspace: ${err}`, "error");
    }
  };

  // Close menu when clicking outside
  useEffect(() => {
    function handleClickOutside(event) {
      if (menuBarRef.current && !menuBarRef.current.contains(event.target)) {
        setActiveMenu(null);
      }
    }
    document.addEventListener("mousedown", handleClickOutside);
    return () => document.removeEventListener("mousedown", handleClickOutside);
  }, []);

  // Global keyboard shortcut for Developer Console (Ctrl+~ or F12)
  useEffect(() => {
    function handleKeyDown(event) {
      if ((event.ctrlKey && event.key === "`") || event.key === "F12") {
        event.preventDefault();
        if (onToggleDevConsole) onToggleDevConsole();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onToggleDevConsole]);

  // Global keyboard shortcut for Info HUD (Ctrl+I or F10)
  useEffect(() => {
    function handleKeyDown(event) {
      if ((event.ctrlKey && event.key.toLowerCase() === "i") || event.key === "F10") {
        event.preventDefault();
        if (onToggleInfoHud) onToggleInfoHud();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onToggleInfoHud]);

  // Global keyboard shortcut for Scene Hierarchy (Ctrl+T)
  useEffect(() => {
    function handleKeyDown(event) {
      if (event.ctrlKey && event.key.toLowerCase() === "t") {
        event.preventDefault();
        if (onToggleSceneTree) onToggleSceneTree();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onToggleSceneTree]);

  // Global keyboard shortcut for Property Inspector (Ctrl+P)
  useEffect(() => {
    function handleKeyDown(event) {
      if (event.ctrlKey && event.key.toLowerCase() === "p") {
        if (workspace !== "scene" && workspace !== "terrain") return;
        event.preventDefault();
        if (onToggleInspector) onToggleInspector();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onToggleInspector, workspace]);

  // Global keyboard shortcut to switch workspace (Ctrl+Shift+W)
  useEffect(() => {
    function handleKeyDown(event) {
      if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === "w") {
        event.preventDefault();
        if (onSelectWorkspace) onSelectWorkspace("select");
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onSelectWorkspace]);

  // Global keyboard shortcut to save workspace (Ctrl+S)
  useEffect(() => {
    function handleKeyDown(event) {
      if (event.ctrlKey && event.key.toLowerCase() === "s") {
        event.preventDefault();
        handleSave();
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [workspace]);

  const handleMenuClick = (menuName) => {
    setActiveMenu(activeMenu === menuName ? null : menuName);
  };

  const handleMenuHover = (menuName) => {
    if (activeMenu !== null && activeMenu !== menuName) {
      setActiveMenu(menuName);
    }
  };

  const handleItemClick = (action) => {
    setActiveMenu(null);
    if (action) action();
  };

  // Robust Tauri v2 Window Handlers with Web Fallbacks
  const handleExit = async () => {
    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().close();
    } catch (e) {
      console.warn("Tauri window API not available, fallback to window.close", e);
      window.close();
    }
  };

  const handleToggleFullscreen = async () => {
    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().toggleMaximize();
    } catch (e) {
      console.warn("Tauri window API not available, fallback to web fullscreen", e);
      if (!document.fullscreenElement) {
        document.documentElement.requestFullscreen().catch((err) => console.error(err));
      } else {
        document.exitFullscreen().catch((err) => console.error(err));
      }
    }
  };

  const handleReload = () => {
    window.location.reload();
  };

  const mockAction = (actionName) => {
    alert(`[Mock Action] ${actionName} triggered.`);
  };

  return (
    <div className="menu-bar-container" ref={menuBarRef}>
      <div className="menu-bar-items">
        {/* FILE MENU */}
        <div 
          className={`menu-bar-item ${activeMenu === "file" ? "active" : ""}`}
          onClick={() => handleMenuClick("file")}
          onMouseEnter={() => handleMenuHover("file")}
        >
          File
          {activeMenu === "file" && (
            <div className="menu-dropdown">
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("New Project")); }}>
                <span>New Project</span>
                <span className="menu-shortcut">Ctrl+N</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Open Project")); }}>
                <span>Open Project...</span>
                <span className="menu-shortcut">Ctrl+O</span>
              </div>
              <div className="menu-separator"></div>
              <div 
                className={`menu-dropdown-item ${(workspace !== "scene" && workspace !== "terrain") ? "disabled" : ""}`} 
                onClick={(e) => { 
                  if (workspace !== "scene" && workspace !== "terrain") return;
                  e.stopPropagation(); 
                  handleItemClick(handleSave); 
                }}
              >
                <span>Save</span>
                <span className="menu-shortcut">Ctrl+S</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Save As")); }}>
                <span>Save As...</span>
                <span className="menu-shortcut">Ctrl+Shift+S</span>
              </div>
              <div className="menu-separator"></div>
              <div className={`menu-dropdown-item ${workspace === "select" ? "disabled" : ""}`} onClick={(e) => { if (workspace === "select") return; e.stopPropagation(); handleItemClick(() => onSelectWorkspace("select")); }}>
                <span>Select Workspace...</span>
                <span className="menu-shortcut">Ctrl+Shift+W</span>
              </div>
              <div className="menu-separator"></div>
              <div className="menu-dropdown-item danger" onClick={(e) => { e.stopPropagation(); handleItemClick(handleExit); }}>
                <span>Exit</span>
                <span className="menu-shortcut">Alt+F4</span>
              </div>
            </div>
          )}
        </div>

        {/* EDIT MENU */}
        <div 
          className={`menu-bar-item ${activeMenu === "edit" ? "active" : ""}`}
          onClick={() => handleMenuClick("edit")}
          onMouseEnter={() => handleMenuHover("edit")}
        >
          Edit
          {activeMenu === "edit" && (
            <div className="menu-dropdown">
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Undo")); }}>
                <span>Undo</span>
                <span className="menu-shortcut">Ctrl+Z</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Redo")); }}>
                <span>Redo</span>
                <span className="menu-shortcut">Ctrl+Y</span>
              </div>
              <div className="menu-separator"></div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Cut")); }}>
                <span>Cut</span>
                <span className="menu-shortcut">Ctrl+X</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Copy")); }}>
                <span>Copy</span>
                <span className="menu-shortcut">Ctrl+C</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(() => mockAction("Paste")); }}>
                <span>Paste</span>
                <span className="menu-shortcut">Ctrl+V</span>
              </div>
            </div>
          )}
        </div>

        {/* VIEW MENU */}
        <div 
          className={`menu-bar-item ${activeMenu === "view" ? "active" : ""}`}
          onClick={() => handleMenuClick("view")}
          onMouseEnter={() => handleMenuHover("view")}
        >
          View
          {activeMenu === "view" && (
            <div className="menu-dropdown">
              <div className={`menu-dropdown-item ${workspace !== "scene" ? "disabled" : ""}`} onClick={(e) => { if (workspace !== "scene") return; e.stopPropagation(); handleItemClick(onToggleSceneTree); }}>
                <span>{isSceneTreeOpen ? "Disable Scene Hierarchy" : "Enable Scene Hierarchy"}</span>
                <span className="menu-shortcut">Ctrl+T</span>
              </div>
              <div 
                className={`menu-dropdown-item ${(workspace !== "scene" && workspace !== "terrain") ? "disabled" : ""}`} 
                onClick={(e) => { 
                  if (workspace !== "scene" && workspace !== "terrain") return; 
                  e.stopPropagation(); 
                  handleItemClick(onToggleInspector); 
                }}
              >
                <span>
                  {isInspectorOpen 
                    ? (workspace === "terrain" ? "Disable Light Inspector" : "Disable Property Inspector") 
                    : (workspace === "terrain" ? "Enable Light Inspector" : "Enable Property Inspector")
                  }
                </span>
                <span className="menu-shortcut">Ctrl+P</span>
              </div>
              <div className={`menu-dropdown-item ${workspace === "select" ? "disabled" : ""}`} onClick={(e) => { if (workspace === "select") return; e.stopPropagation(); handleItemClick(onToggleDevConsole); }}>
                <span>{isDevConsoleOpen ? "Disable Developer Console" : "Enable Developer Console"}</span>
                <span className="menu-shortcut">Ctrl+~</span>
              </div>
              <div className={`menu-dropdown-item ${workspace === "select" ? "disabled" : ""}`} onClick={(e) => { if (workspace === "select") return; e.stopPropagation(); handleItemClick(onToggleInfoHud); }}>
                <span>{isInfoHudOpen ? "Disable Info HUD" : "Enable Info HUD"}</span>
                <span className="menu-shortcut">Ctrl+I</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(handleToggleFullscreen); }}>
                <span>Toggle Fullscreen</span>
                <span className="menu-shortcut">F11</span>
              </div>
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(handleReload); }}>
                <span>Reload Window</span>
                <span className="menu-shortcut">Ctrl+R</span>
              </div>
            </div>
          )}
        </div>

        {/* ABOUT MENU */}
        <div 
          className={`menu-bar-item ${activeMenu === "about" ? "active" : ""}`}
          onClick={() => handleMenuClick("about")}
          onMouseEnter={() => handleMenuHover("about")}
        >
          About
          {activeMenu === "about" && (
            <div className="menu-dropdown">
              <div className="menu-dropdown-item" onClick={(e) => { e.stopPropagation(); handleItemClick(onOpenAbout); }}>
                <span>About Nezumi Engine</span>
              </div>
            </div>
          )}
        </div>

        {workspace !== "select" && (
          <button 
            className="menu-bar-workspace-btn"
            onClick={() => onSelectWorkspace("select")}
            title="Return to Workspace Selector (Ctrl+Shift+W)"
            type="button"
          >
            <span className="workspace-btn-icon">🏠</span>
            <span className="workspace-btn-label">Exit Workspace</span>
          </button>
        )}
      </div>
      
      <div className="menu-bar-status">
        <span>
          Nezumi Engine v0.1.0 {workspace === "select" ? "| Selection Mode" : workspace === "scene" ? "| Scene Editor" : workspace === "terrain" ? "| Terrain Editor" : workspace === "assets" ? "| Asset Manager" : ""}
        </span>
      </div>
      
      <div className={`nezumi-toast ${toast.type} ${toast.visible ? "visible" : ""}`}>
        <span className="toast-icon">{toast.type === "success" ? "✅" : toast.type === "error" ? "❌" : "ℹ️"}</span>
        <span className="toast-message">{toast.message}</span>
      </div>
    </div>
  );
}
