import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import './InfoHUD.css';

export default function InfoHUD({ isOpen, onToggle, targetFpsCap = 120, onFpsCapChange, vsync = true, onVsyncChange }) {
  const [engineFps, setEngineFps] = useState(0);
  const [engineLatency, setEngineLatency] = useState(0);
  const [resolution, setResolution] = useState([1280, 720]);
  const [cameraPos, setCameraPos] = useState([0.0, 0.0, 3.5]);
  const [dockPosition, setDockPosition] = useState('top-right'); // 'top-right', 'top-left', 'bottom-right', 'bottom-left'

  useEffect(() => {
    const interval = setInterval(async () => {
      try {
        const metrics = await invoke('get_engine_metrics');
        if (metrics) {
          setEngineFps(metrics.engine_fps);
          setEngineLatency(Math.round(metrics.render_latency_ms * 10) / 10);
          if (metrics.resolution) setResolution(metrics.resolution);
          if (metrics.camera_pos) setCameraPos(metrics.camera_pos);
        }
      } catch (err) {
        console.error("Failed to poll metrics:", err);
      }
    }, 100);

    return () => clearInterval(interval);
  }, []);

  const cycleDockPosition = () => {
    const positions = ['top-right', 'top-left', 'bottom-left', 'bottom-right'];
    const currentIndex = positions.indexOf(dockPosition);
    const nextIndex = (currentIndex + 1) % positions.length;
    setDockPosition(positions[nextIndex]);
  };

  const getDockLabel = (pos) => {
    switch(pos) {
      case 'top-right': return '↗ Top Right';
      case 'top-left': return '↖ Top Left';
      case 'bottom-left': return '↙ Bottom Left';
      case 'bottom-right': return '↘ Bottom Right';
      default: return '↗ Top Right';
    }
  };

  if (!isOpen) {
    return (
      <div className={`info-hud-pill ${dockPosition}`} onClick={onToggle} title="Click to expand Info HUD (Ctrl+I)">
        <span className="pill-icon">📊</span>
        <span className="pill-text">Info HUD</span>
        <span className="pill-fps">{engineFps} FPS</span>
      </div>
    );
  }

  return (
    <div className={`info-hud-container ${dockPosition}`}>
      <div className="info-hud-header">
        <div className="info-hud-title-area">
          <span className="info-hud-icon">📊</span>
          <h3 className="info-hud-title">Nezumi Engine HUD</h3>
        </div>
        <div className="info-hud-actions">
          <button className="hud-btn dock-btn" onClick={cycleDockPosition} title={`Docking: ${getDockLabel(dockPosition)}`}>
            {getDockLabel(dockPosition)}
          </button>
          <button className="hud-btn close-btn" onClick={onToggle} title="Minimize HUD (Ctrl+I)">
            ▬
          </button>
        </div>
      </div>

      <div className="info-hud-body">
        <div className="metric-row">
          <span className="metric-label">wgpu Render FPS</span>
          <div className="metric-value-group">
            <span className="metric-value highlight">{engineFps} FPS</span>
            <span className="metric-sub">{engineLatency}ms</span>
          </div>
        </div>

        <div className="metric-row">
          <span className="metric-label">Viewport Resolution</span>
          <span className="metric-value">{resolution[0]} × {resolution[1]} px</span>
        </div>

        <div className="perf-section">
          <div className="perf-header">
            <span className="perf-title">Display & Performance</span>
          </div>

          <div className="metric-row">
            <span className="metric-label">Vertical Sync (VSync)</span>
            <div 
              className={`vsync-switch ${vsync ? 'active' : ''}`} 
              onClick={() => onVsyncChange && onVsyncChange(!vsync)}
              title={vsync ? "VSync Enabled (Locks to Refresh Rate)" : "VSync Disabled (Immediate Presentation)"}
            >
              <div className="vsync-thumb"></div>
              <span className="vsync-label">{vsync ? 'ON' : 'OFF'}</span>
            </div>
          </div>

          <div className="metric-row fps-cap-row">
            <span className="metric-label">Target FPS Limit</span>
            <div className="fps-preset-group">
              {[0, 30, 60, 120, 144, 240].map((cap) => (
                <button
                  key={cap}
                  className={`fps-btn ${targetFpsCap === cap ? 'active' : ''}`}
                  onClick={() => onFpsCapChange && onFpsCapChange(cap)}
                  title={cap === 0 ? "Uncapped FPS" : `Cap at ${cap} FPS`}
                >
                  {cap === 0 ? 'MAX' : cap}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="metric-row camera-row">
          <span className="metric-label">Camera Location</span>
          <div className="camera-coords">
            <div className="coord-box">
              <span className="coord-label">X</span>
              <span className="coord-val">{cameraPos[0].toFixed(2)}</span>
            </div>
            <div className="coord-box">
              <span className="coord-label">Y</span>
              <span className="coord-val">{cameraPos[1].toFixed(2)}</span>
            </div>
            <div className="coord-box">
              <span className="coord-label">Z</span>
              <span className="coord-val">{cameraPos[2].toFixed(2)}</span>
            </div>
          </div>
        </div>

        <div className="hud-footer-hints">
          <div className="hint-item"><span>🖱️ Hold Left Click</span><span>Orbit</span></div>
          <div className="hint-item"><span>🖱️ Hold Mid Click</span><span>Pan</span></div>
          <div className="hint-item"><span>🖱️ Scroll Wheel</span><span>Zoom</span></div>
          <div className="hint-item"><span>⌨️ WSAD Keys</span><span>Move</span></div>
        </div>
      </div>
    </div>
  );
}
