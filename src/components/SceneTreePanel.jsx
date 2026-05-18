import { useState, useRef, useEffect } from 'react';
import { useScene } from '../context/SceneProvider';
import EnginePanel from './ui/EnginePanel';
import './SceneTreePanel.css';

export default function SceneTreePanel({ isOpen, onToggle }) {
  const { entities, selectedEntityId, setSelectedEntityId, spawnEntity, despawnEntity } = useScene();
  const [isAddOpen, setIsAddOpen] = useState(false);
  const dropdownRef = useRef(null);

  useEffect(() => {
    const handleClickOutside = (e) => {
      if (dropdownRef.current && !dropdownRef.current.contains(e.target)) {
        setIsAddOpen(false);
      }
    };
    if (isAddOpen) {
      window.addEventListener('mousedown', handleClickOutside);
    }
    return () => window.removeEventListener('mousedown', handleClickOutside);
  }, [isAddOpen]);

  const handleAddEntity = (name, meshType) => {
    spawnEntity(name, meshType);
    setIsAddOpen(false);
  };

  const getMeshIcon = (meshType) => {
    if (meshType === 'Cube') return '📦';
    if (meshType === 'Terrain') return '🏔️';
    if (meshType === 'LightIndicator') return '💡';
    return '📦';
  };

  const headerActions = (
    <div className="scene-tree-actions" ref={dropdownRef}>
      <button 
        className="add-entity-btn" 
        onClick={() => setIsAddOpen(prev => !prev)}
        title="Spawn a new entity into the scene"
        type="button"
      >
        <span>➕</span> Add Entity <span>▾</span>
      </button>

      {isAddOpen && (
        <div className="add-entity-dropdown">
          <button 
            className="dropdown-item" 
            onClick={() => handleAddEntity("Spawned Cube", "cube")}
            type="button"
          >
            <span>📦</span> 3D Cube Mesh
          </button>
          <button 
            className="dropdown-item" 
            onClick={() => handleAddEntity("Spawned Light", "light")}
            type="button"
          >
            <span>💡</span> Point Light
          </button>
        </div>
      )}
    </div>
  );

  const entityEntries = Object.entries(entities);

  return (
    <EnginePanel
      title="Scene Hierarchy"
      icon="🌳"
      isOpen={isOpen}
      onToggle={onToggle}
      defaultPosition={{ x: 20, y: 80 }}
      headerActions={headerActions}
      className="scene-tree-container"
    >
      <div className="scene-tree-list">
        {entityEntries.length === 0 ? (
          <div className="empty-tree">No entities in scene world.</div>
        ) : (
          entityEntries.map(([uuid, entity]) => {
            const isActive = selectedEntityId === uuid;
            const icon = entity.mesh_renderer ? getMeshIcon(entity.mesh_renderer.mesh_type) : '📦';

            return (
              <div 
                key={uuid}
                className={`scene-tree-node ${isActive ? 'active' : ''}`}
                onClick={() => setSelectedEntityId(uuid)}
              >
                <div className="node-info">
                  <span className="node-icon">{icon}</span>
                  <span className="node-name" title={entity.name}>{entity.name}</span>
                </div>

                <div className="node-actions">
                  <button
                    className="despawn-btn"
                    onClick={(e) => {
                      e.stopPropagation();
                      despawnEntity(uuid);
                    }}
                    title="Despawn Entity"
                    type="button"
                  >
                    🗑️
                  </button>
                </div>
              </div>
            );
          })
        )}
      </div>
    </EnginePanel>
  );
}
