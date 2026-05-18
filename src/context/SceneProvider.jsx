import { createContext, useContext, useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';

const SceneContext = createContext(null);

export function SceneProvider({ children }) {
  const [entities, setEntities] = useState({});
  const [selectedEntityId, setSelectedEntityId] = useState(null);
  const syncTimerRef = useRef({});

  // Fetch initial scene world from Rust ECS
  const fetchSceneWorld = useCallback(async () => {
    try {
      const world = await invoke('get_scene_world');
      if (world && world.entities) {
        setEntities(world.entities);
        // Default select the Demo Cube if available
        const keys = Object.keys(world.entities);
        const cubeKey = keys.find(k => world.entities[k].name === "Demo Cube");
        if (cubeKey) {
          setSelectedEntityId(cubeKey);
        } else if (keys.length > 0) {
          setSelectedEntityId(keys[0]);
        }
      }
    } catch (err) {
      console.warn("Failed to fetch scene world:", err);
    }
  }, []);

  useEffect(() => {
    fetchSceneWorld();
  }, [fetchSceneWorld]);

  // Update component locally and sync to Rust via IPC
  const updateComponent = useCallback((uuid, componentName, newValues) => {
    setEntities(prev => {
      const entity = prev[uuid];
      if (!entity) return prev;

      const updatedComponentData = {
        ...entity[componentName],
        ...newValues
      };

      const updatedEntity = {
        ...entity,
        [componentName]: updatedComponentData
      };

      // Throttle IPC call to max 60 FPS (16ms) to keep bridge clean but ensure real-time updates
      const now = Date.now();
      const timerKey = `${uuid}-${componentName}`;
      const lastTime = syncTimerRef.current[timerKey] || 0;

      if (now - lastTime >= 16) {
        syncTimerRef.current[timerKey] = now;
        invoke('update_component', {
          id: uuid,
          component: componentName === 'directional_light' ? 'directional_light' : componentName,
          data: updatedComponentData
        }).catch(err => console.error("Failed to update component IPC:", err));
      } else {
        // Schedule a trailing edge update for when the user stops scrubbing
        const timeoutKey = `${timerKey}-timeout`;
        if (syncTimerRef.current[timeoutKey]) {
          clearTimeout(syncTimerRef.current[timeoutKey]);
        }
        syncTimerRef.current[timeoutKey] = setTimeout(() => {
          syncTimerRef.current[timerKey] = Date.now();
          invoke('update_component', {
            id: uuid,
            component: componentName === 'directional_light' ? 'directional_light' : componentName,
            data: updatedComponentData
          }).catch(err => console.error("Failed to update component IPC:", err));
        }, 16);
      }

      return {
        ...prev,
        [uuid]: updatedEntity
      };
    });
  }, []);

  const spawnEntity = useCallback(async (name, meshType) => {
    try {
      const newId = await invoke('spawn_entity', { name, meshType });
      await fetchSceneWorld(); // Refresh world state
      setSelectedEntityId(newId);
    } catch (err) {
      console.error("Failed to spawn entity:", err);
    }
  }, [fetchSceneWorld]);

  const despawnEntity = useCallback(async (uuid) => {
    try {
      const success = await invoke('despawn_entity', { id: uuid });
      if (success) {
        setEntities(prev => {
          const copy = { ...prev };
          delete copy[uuid];
          const remaining = Object.keys(copy);
          if (selectedEntityId === uuid) {
            setSelectedEntityId(remaining.length > 0 ? remaining[0] : null);
          }
          return copy;
        });
      }
    } catch (err) {
      console.error("Failed to despawn entity:", err);
    }
  }, [selectedEntityId]);

  const value = {
    entities,
    selectedEntityId,
    setSelectedEntityId,
    updateComponent,
    spawnEntity,
    despawnEntity,
    refreshWorld: fetchSceneWorld
  };

  return (
    <SceneContext.Provider value={value}>
      {children}
    </SceneContext.Provider>
  );
}

export function useScene() {
  const context = useContext(SceneContext);
  if (!context) {
    throw new Error("useScene must be used within a SceneProvider");
  }
  return context;
}
