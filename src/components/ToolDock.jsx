import { useEngineMetrics } from '../context/EngineProvider';
import './ToolDock.css';

export default function ToolDock({
  isInfoHudOpen,
  onToggleInfoHud,
  isDevConsoleOpen,
  onToggleDevConsole,
  isAboutOpen,
  onToggleAbout
}) {
  const { engineFps } = useEngineMetrics();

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

        {/* Dev Console Toggle */}
        <button
          className={`nezumi-dock-btn ${isDevConsoleOpen ? 'active' : ''}`}
          onClick={onToggleDevConsole}
          title={`${isDevConsoleOpen ? 'Close' : 'Open'} Developer Console (Ctrl+~)`}
          type="button"
        >
          <span className="dock-btn-icon">🖥️</span>
          <span className="dock-btn-label">Console</span>
        </button>

        {/* About Modal Toggle */}
        <button
          className={`nezumi-dock-btn ${isAboutOpen ? 'active' : ''}`}
          onClick={onToggleAbout}
          title={`${isAboutOpen ? 'Close' : 'Open'} About Nezumi Engine`}
          type="button"
        >
          <span className="dock-btn-icon">ℹ️</span>
          <span className="dock-btn-label">About</span>
        </button>

        <div className="nezumi-dock-separator"></div>

        {/* Future Tool Slots (Disabled/Preview) */}
        <button className="nezumi-dock-btn disabled" title="Scene Tree (Coming Soon)" type="button">
          <span className="dock-btn-icon">🌳</span>
          <span className="dock-btn-label">Scene</span>
        </button>
        <button className="nezumi-dock-btn disabled" title="Property Inspector (Coming Soon)" type="button">
          <span className="dock-btn-icon">🛠️</span>
          <span className="dock-btn-label">Inspector</span>
        </button>
        <button className="nezumi-dock-btn disabled" title="Asset Browser (Coming Soon)" type="button">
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
