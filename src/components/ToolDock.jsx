import { useEngineMetrics } from '../context/EngineProvider';
import { useScene } from '../context/SceneProvider';
import './ToolDock.css';

export default function ToolDock({
  workspace,
  onSelectWorkspace,
  isInfoHudOpen,
  onToggleInfoHud,
  isSceneTreeOpen,
  onToggleSceneTree,
  isInspectorOpen,
  onToggleInspector,
  isTerrainEditorOpen,
  onToggleTerrainEditor
}) {
  const { engineFps } = useEngineMetrics();
  const { entities, selectedEntityId, setSelectedEntityId } = useScene() || {};

  // Workspace Selection Mode
  if (workspace === "select") {
    return (
      <div className="nezumi-tool-dock-container animate-fade-in">
        <div className="nezumi-tool-dock-items">
          <button
            className="nezumi-dock-btn"
            onClick={() => onSelectWorkspace("scene")}
            title="Load Scene Editor"
            type="button"
          >
            <span className="dock-btn-icon">🌳</span>
            <span className="dock-btn-label">Scene</span>
          </button>
          
          <button
            className="nezumi-dock-btn"
            onClick={() => onSelectWorkspace("terrain")}
            title="Load Terrain Editor"
            type="button"
          >
            <span className="dock-btn-icon">🏔️</span>
            <span className="dock-btn-label">Terrain</span>
          </button>

          <button
            className="nezumi-dock-btn"
            onClick={() => onSelectWorkspace("assets")}
            title="Load Asset Editor"
            type="button"
          >
            <span className="dock-btn-icon">📂</span>
            <span className="dock-btn-label">Assets</span>
          </button>
          
          <div className="nezumi-dock-separator"></div>
          
          <div className="nezumi-dock-fps" title="wgpu Engine FPS">
            <span className="fps-val">{engineFps}</span>
            <span className="fps-unit">FPS</span>
          </div>
        </div>
      </div>
    );
  }

  // Terrain Editor Workspace
  if (workspace === "terrain") {
    return (
      <div className="nezumi-tool-dock-container">
        <div className="nezumi-tool-dock-items">
          {/* Info HUD Toggle */}
          <button
            className={`nezumi-dock-btn ${isInfoHudOpen ? 'active' : ''}`}
            onClick={onToggleInfoHud}
            title={`${isInfoHudOpen ? 'Close' : 'Open'} Info HUD (Ctrl+I)`}
            type="button"
          >
            <span className="dock-btn-icon">📊</span>
            <span className="dock-btn-label">HUD</span>
          </button>

          {/* Terrain Editor Toggle */}
          <button
            className={`nezumi-dock-btn ${isTerrainEditorOpen ? 'active' : ''}`}
            onClick={onToggleTerrainEditor}
            title={`${isTerrainEditorOpen ? 'Close' : 'Open'} Terrain Editor Panel`}
            type="button"
          >
            <span className="dock-btn-icon">🏔️</span>
            <span className="dock-btn-label">Editor</span>
          </button>

          {/* Directional Light Inspector Toggle */}
          <button
            className={`nezumi-dock-btn ${isInspectorOpen ? 'active' : ''}`}
            onClick={onToggleInspector}
            title={`${isInspectorOpen ? 'Close' : 'Open'} Directional Light Inspector (Ctrl+P)`}
            type="button"
          >
            <span className="dock-btn-icon">💡</span>
            <span className="dock-btn-label">Light</span>
          </button>

          <div className="nezumi-dock-separator"></div>

          {/* Live FPS Counter */}
          <div className="nezumi-dock-fps" title="wgpu Engine FPS">
            <span className="fps-val">{engineFps}</span>
            <span className="fps-unit">FPS</span>
          </div>
        </div>
      </div>
    );
  }

  // Asset Editor Workspace
  if (workspace === "assets") {
    return (
      <div className="nezumi-tool-dock-container animate-fade-in">
        <div className="nezumi-tool-dock-items">
          {/* Info HUD Toggle */}
          <button
            className={`nezumi-dock-btn ${isInfoHudOpen ? 'active' : ''}`}
            onClick={onToggleInfoHud}
            title={`${isInfoHudOpen ? 'Close' : 'Open'} Info HUD (Ctrl+I)`}
            type="button"
          >
            <span className="dock-btn-icon">📊</span>
            <span className="dock-btn-label">HUD</span>
          </button>

          <div className="nezumi-dock-separator"></div>

          {/* Live FPS Counter */}
          <div className="nezumi-dock-fps" title="wgpu Engine FPS">
            <span className="fps-val">{engineFps}</span>
            <span className="fps-unit">FPS</span>
          </div>
        </div>
      </div>
    );
  }

  // Default: Scene Editor Workspace
  return (
    <div className="nezumi-tool-dock-container">
      <div className="nezumi-tool-dock-items">
        {/* Info HUD Toggle */}
        <button
          className={`nezumi-dock-btn ${isInfoHudOpen ? 'active' : ''}`}
          onClick={onToggleInfoHud}
          title={`${isInfoHudOpen ? 'Close' : 'Open'} Info HUD (Ctrl+I)`}
          type="button"
        >
          <span className="dock-btn-icon">📊</span>
          <span className="dock-btn-label">HUD</span>
        </button>

        <div className="nezumi-dock-separator"></div>

        {/* Scene Tree Toggle */}
        <button
          className={`nezumi-dock-btn ${isSceneTreeOpen ? 'active' : ''}`}
          onClick={onToggleSceneTree}
          title={`${isSceneTreeOpen ? 'Close' : 'Open'} Scene Hierarchy (Ctrl+T)`}
          type="button"
        >
          <span className="dock-btn-icon">🌳</span>
          <span className="dock-btn-label">Scene</span>
        </button>

        {/* Property Inspector Toggle */}
        <button
          className={`nezumi-dock-btn ${isInspectorOpen ? 'active' : ''}`}
          onClick={onToggleInspector}
          title={`${isInspectorOpen ? 'Close' : 'Open'} Property Inspector (Ctrl+P)`}
          type="button"
        >
          <span className="dock-btn-icon">🛠️</span>
          <span className="dock-btn-label">Inspector</span>
        </button>

        {/* Asset Browser */}
        <button 
          className={`nezumi-dock-btn ${workspace === 'assets' ? 'active' : ''}`} 
          onClick={() => onSelectWorkspace("assets")}
          title="Open Asset Manager Workspace" 
          type="button"
        >
          <span className="dock-btn-icon">📂</span>
          <span className="dock-btn-label">Assets</span>
        </button>

        <div className="nezumi-dock-separator"></div>

        {/* Live FPS Counter */}
        <div className="nezumi-dock-fps" title="wgpu Engine FPS">
          <span className="fps-val">{engineFps}</span>
          <span className="fps-unit">FPS</span>
        </div>
      </div>
    </div>
  );
}
