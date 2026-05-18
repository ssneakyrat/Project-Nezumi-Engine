import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import './Viewport3D.css';

export default function Viewport3D() {
  const [isPlaying, setIsPlaying] = useState(true);
  const [rotationX, setRotationX] = useState(15);
  const [rotationY, setRotationY] = useState(45);
  const [rotationZ, setRotationZ] = useState(0);
  const [zoom, setZoom] = useState(3.5);
  const [targetFpsCap, setTargetFpsCap] = useState(0); // 0 = Uncapped

  const [engineFps, setEngineFps] = useState(0);
  const [engineLatency, setEngineLatency] = useState(0);

  useEffect(() => {
    invoke('push_input_state', {
      rotationX,
      rotationY,
      rotationZ,
      zoom,
      isPlaying,
      targetFpsCap
    }).catch(err => console.error("Failed to push input state:", err));
  }, [rotationX, rotationY, rotationZ, zoom, isPlaying, targetFpsCap]);

  useEffect(() => {
    const interval = setInterval(async () => {
      try {
        const metrics = await invoke('get_engine_metrics');
        if (metrics) {
          setEngineFps(metrics.engine_fps);
          setEngineLatency(Math.round(metrics.render_latency_ms * 10) / 10);
        }
      } catch (err) {
        console.error("Failed to poll metrics:", err);
      }
    }, 200);

    return () => clearInterval(interval);
  }, []);

  const handleReset = () => {
    setRotationX(15);
    setRotationY(45);
    setRotationZ(0);
    setZoom(3.5);
    setTargetFpsCap(0);
  };

  return (
    <div className="viewport-card">
      <div className="viewport-header">
        <div className="viewport-title-area">
          <h2 className="viewport-title">Nezumi HUD Overlay</h2>
          <p className="viewport-subtitle">wgpu Native Window Surface • Transparent WebView UI</p>
        </div>
        <div className="viewport-badges">
          <div className="metrics-container">
            <div className="engine-fps-badge" title="True wgpu Background Simulation & Render FPS">
              <span>⚙️ wgpu Native: {engineFps} FPS</span>
              <span style={{ opacity: 0.5 }}>|</span>
              <span>{engineLatency}ms</span>
            </div>
          </div>
          <div className="wgpu-badge">
            <div className="wgpu-dot"></div>
            <span>Native Surface Online</span>
          </div>
        </div>
      </div>

      <div className="viewport-controls">
        <div className="controls-row">
          <div className="slider-group">
            <div className="slider-label">
              <span>Rotation X</span>
              <span className="slider-value">{rotationX}°</span>
            </div>
            <input 
              type="range" 
              min="0" 
              max="360" 
              step="0.5"
              value={rotationX} 
              onChange={(e) => { setIsPlaying(false); setRotationX(parseFloat(e.target.value)); }}
              className="control-slider"
            />
          </div>

          <div className="slider-group">
            <div className="slider-label">
              <span>Rotation Y</span>
              <span className="slider-value">{rotationY}°</span>
            </div>
            <input 
              type="range" 
              min="0" 
              max="360" 
              step="0.5"
              value={rotationY} 
              onChange={(e) => { setIsPlaying(false); setRotationY(parseFloat(e.target.value)); }}
              className="control-slider"
            />
          </div>
        </div>

        <div className="controls-row">
          <div className="slider-group">
            <div className="slider-label">
              <span>Rotation Z</span>
              <span className="slider-value">{rotationZ}°</span>
            </div>
            <input 
              type="range" 
              min="0" 
              max="360" 
              step="0.5"
              value={rotationZ} 
              onChange={(e) => { setIsPlaying(false); setRotationZ(parseFloat(e.target.value)); }}
              className="control-slider"
            />
          </div>

          <div className="slider-group">
            <div className="slider-label">
              <span>Camera Zoom</span>
              <span className="slider-value">{zoom}x</span>
            </div>
            <input 
              type="range" 
              min="1.5" 
              max="10.0" 
              step="0.1"
              value={zoom} 
              onChange={(e) => setZoom(parseFloat(e.target.value))}
              className="control-slider"
            />
          </div>
        </div>

        <div className="controls-row">
          <div className="slider-group" style={{ flex: '1 1 100%' }}>
            <div className="slider-label">
              <span>⚙️ wgpu Engine Target FPS Cap</span>
              <span className="slider-value">{targetFpsCap === 0 ? "⚡ Uncapped (Max Hardware Speed)" : `${targetFpsCap} FPS`}</span>
            </div>
            <input 
              type="range" 
              min="0" 
              max="480" 
              step="30"
              value={targetFpsCap} 
              onChange={(e) => setTargetFpsCap(parseInt(e.target.value))}
              className="control-slider"
            />
          </div>
        </div>

        <div className="button-group">
          <button 
            className={`btn-control ${isPlaying ? 'active' : ''}`}
            onClick={() => setIsPlaying(!isPlaying)}
          >
            {isPlaying ? '⏸ Pause Simulation' : '▶ Play Simulation'}
          </button>
          <button className="btn-control" onClick={handleReset}>
            🔄 Reset View
          </button>
        </div>
      </div>
    </div>
  );
}
