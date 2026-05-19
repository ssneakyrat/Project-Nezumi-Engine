import { createContext, useContext, useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

const EngineContext = createContext(null);

export function EngineProvider({ children }) {
  const [metrics, setMetrics] = useState({
    engineFps: 0,
    engineLatency: 0,
    resolution: [1280, 720],
    cameraPos: [0.0, 0.0, 3.5],
    terrainWidth: 50,
    terrainDepth: 50
  });

  useEffect(() => {
    const interval = setInterval(async () => {
      try {
        const data = await invoke('get_engine_metrics');
        if (data) {
          setMetrics({
            engineFps: data.engine_fps || 0,
            engineLatency: Math.round((data.render_latency_ms || 0) * 10) / 10,
            resolution: data.resolution || [1280, 720],
            cameraPos: data.camera_pos || [0.0, 0.0, 3.5],
            terrainWidth: data.terrain_width || 50,
            terrainDepth: data.terrain_depth || 50
          });
        }
      } catch (err) {
        // Suppress errors if engine is not fully initialized or running in dev browser
      }
    }, 100);

    return () => clearInterval(interval);
  }, []);

  return (
    <EngineContext.Provider value={metrics}>
      {children}
    </EngineContext.Provider>
  );
}

export function useEngineMetrics() {
  const context = useContext(EngineContext);
  if (!context) {
    throw new Error("useEngineMetrics must be used within an EngineProvider");
  }
  return context;
}
