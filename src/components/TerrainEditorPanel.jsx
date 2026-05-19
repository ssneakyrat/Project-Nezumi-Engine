import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { useEngineMetrics } from '../context/EngineProvider';
import { useScene } from '../context/SceneProvider';
import EnginePanel from './ui/EnginePanel';
import SectionHeader from './ui/SectionHeader';
import MetricRow from './ui/MetricRow';
import './TerrainEditorPanel.css';

const SLOT_LABELS = [
  "Layer 1: Deep Water",
  "Layer 2: Shallow Water",
  "Layer 3: Dirt",
  "Layer 4: Grass",
  "Layer 5: Rock",
  "Layer 6: Snow"
];

function TextureThumbnail({ path }) {
  const [src, setSrc] = useState(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!path) {
      setSrc(null);
      return;
    }
    let active = true;
    const loadPreview = async () => {
      setLoading(true);
      try {
        const base64 = await invoke("preview_asset_base64", { path });
        if (active) {
          setSrc(base64);
        }
      } catch (err) {
        console.warn("Failed to load thumbnail preview for:", path, err);
        if (active) setSrc(null);
      } finally {
        if (active) setLoading(false);
      }
    };
    loadPreview();
    return () => {
      active = false;
    };
  }, [path]);

  if (loading) {
    return <div className="texture-thumbnail-spinner">⌛</div>;
  }
  if (!src) {
    return <div className="texture-thumbnail-fallback">⬜</div>;
  }
  return <img src={src} className="texture-thumbnail-img" alt="Layer preview" />;
}

export default function TerrainEditorPanel({ isOpen, onToggle }) {
  const { terrainWidth, terrainDepth } = useEngineMetrics();
  const { entities, updateComponent } = useScene();
  
  const [widthInput, setWidthInput] = useState(50);
  const [depthInput, setDepthInput] = useState(50);
  const [isGenerating, setIsGenerating] = useState(false);
  const [notification, setNotification] = useState({ message: '', type: '' });
  const [textureAssets, setTextureAssets] = useState([]);
  
  // File picker modal state
  const [activeSelectIndex, setActiveSelectIndex] = useState(null);
  const [searchQuery, setSearchQuery] = useState('');

  // Find terrain entity
  const terrainEntity = Object.values(entities).find(e => e.mesh_renderer?.mesh_type === 'Terrain');
  const currentLayers = terrainEntity?.terrain_layers?.layers || [];
  const layers = Array.from({ length: 6 }, (_, i) => currentLayers[i] || '');

  const showNotification = (msg, type = 'info') => {
    setNotification({ message: msg, type });
    setTimeout(() => {
      setNotification({ message: '', type: '' });
    }, 4000);
  };

  // Fetch available textures on mount and when entities change
  useEffect(() => {
    const fetchTextures = async () => {
      try {
        let assets = await invoke("get_assets_in_pack");
        if (assets.length === 0) {
          const loose = await invoke("get_loose_assets");
          assets = loose.map(path => ({ path }));
        }
        const images = assets.filter(a => 
          a.path.endsWith('.jpeg') || 
          a.path.endsWith('.jpg') || 
          a.path.endsWith('.png')
        );
        setTextureAssets(images);
      } catch (err) {
        console.error("Failed to fetch texture assets:", err);
      }
    };
    fetchTextures();
  }, [entities]);

  const handleGenerate = async () => {
    const w = parseInt(widthInput, 10);
    const d = parseInt(depthInput, 10);

    if (isNaN(w) || w < 10 || w > 300) {
      showNotification('Width must be between 10 and 300 grid units.', 'error');
      return;
    }
    if (isNaN(d) || d < 10 || d > 300) {
      showNotification('Depth must be between 10 and 300 grid units.', 'error');
      return;
    }

    setIsGenerating(true);
    showNotification('Rebuilding flat terrain grid on GPU...', 'info');

    try {
      await invoke('generate_flat_terrain', { width: w, depth: d });
      showNotification(`Terrain generated successfully: ${w} × ${d}`, 'success');
    } catch (err) {
      console.error(err);
      showNotification(`Failed to generate terrain: ${err}`, 'error');
    } finally {
      setIsGenerating(false);
    }
  };

  const handleAssignTexture = (index, texturePath) => {
    if (!terrainEntity) return;
    const newLayers = [...layers];
    newLayers[index] = texturePath;
    
    // Prune trailing empty layers
    while (newLayers.length > 0 && newLayers[newLayers.length - 1] === '') {
      newLayers.pop();
    }

    updateComponent(terrainEntity.id, 'terrain_layers', { layers: newLayers });
    showNotification(`Assigned ${texturePath.replace("terrain/", "")} to ${SLOT_LABELS[index].split(":")[1]}`, 'success');
  };

  const handleClearTexture = (index) => {
    if (!terrainEntity) return;
    const newLayers = [...layers];
    newLayers[index] = '';

    // Prune trailing empty layers
    while (newLayers.length > 0 && newLayers[newLayers.length - 1] === '') {
      newLayers.pop();
    }

    updateComponent(terrainEntity.id, 'terrain_layers', { layers: newLayers });
    showNotification(`Cleared ${SLOT_LABELS[index].split(":")[1]} to White Procedural`, 'info');
  };

  // Filter textures in modal
  const filteredAssets = textureAssets.filter(asset =>
    asset.path.toLowerCase().includes(searchQuery.toLowerCase())
  );

  // Derived stats
  const vertexCount = terrainWidth * terrainDepth;
  const faceCount = (terrainWidth - 1) * (terrainDepth - 1) * 2;

  return (
    <>
      <EnginePanel
        title="Terrain Editor"
        icon="🏔️"
        isOpen={isOpen}
        onToggle={onToggle}
        defaultPosition={{ x: 20, y: 80 }}
        className="terrain-editor-container"
      >
        <div className="terrain-editor-body">
          {notification.message && (
            <div className={`terrain-notification ${notification.type}`}>
              <span className="notif-bullet"></span>
              <span>{notification.message}</span>
            </div>
          )}

          <SectionHeader title="Active Terrain Geometry" />
          <div className="terrain-stats-card">
            <MetricRow label="Dimensions" value={`${terrainWidth} × ${terrainDepth}`} />
            <MetricRow label="Total Vertices" value={vertexCount.toLocaleString()} />
            <MetricRow label="Triangle Count" value={faceCount.toLocaleString()} />
            <MetricRow label="Mesh Status" value="Flat Procedural" highlight={true} />
          </div>

          <SectionHeader title="Flat Terrain Generator" />
          <div className="generator-controls">
            <div className="property-group">
              <div className="property-header">
                <span>Grid Width</span>
                <span className="unit-label">{widthInput} units</span>
              </div>
              <div className="property-slider-row">
                <input
                  type="range"
                  className="property-slider"
                  min="10"
                  max="300"
                  step="1"
                  value={widthInput}
                  onChange={(e) => setWidthInput(parseInt(e.target.value, 10))}
                />
                <input
                  type="number"
                  className="property-input"
                  min="10"
                  max="300"
                  value={widthInput}
                  onChange={(e) => setWidthInput(Math.max(10, Math.min(300, parseInt(e.target.value, 10) || 10)))}
                />
              </div>
            </div>

            <div className="property-group">
              <div className="property-header">
                <span>Grid Depth</span>
                <span className="unit-label">{depthInput} units</span>
              </div>
              <div className="property-slider-row">
                <input
                  type="range"
                  className="property-slider"
                  min="10"
                  max="300"
                  step="1"
                  value={depthInput}
                  onChange={(e) => setDepthInput(parseInt(e.target.value, 10))}
                />
                <input
                  type="number"
                  className="property-input"
                  min="10"
                  max="300"
                  value={depthInput}
                  onChange={(e) => setDepthInput(Math.max(10, Math.min(300, parseInt(e.target.value, 10) || 10)))}
                />
              </div>
            </div>

            <button
              className={`btn-terrain-action primary-glow ${isGenerating ? 'generating' : ''}`}
              onClick={handleGenerate}
              disabled={isGenerating}
            >
              {isGenerating ? (
                <>
                  <span className="spinner-small"></span>
                  Generating...
                </>
              ) : (
                <>
                  <span>🏔️</span> Generate Flat Terrain
                </>
              )}
            </button>
          </div>

          <SectionHeader title="Terrain Texture Layers" />
          <div className="terrain-layers-list">
            {layers.map((layerPath, i) => {
              const isAssigned = !!layerPath;
              return (
                <div key={i} className={`layer-slot-card ${isAssigned ? 'assigned' : 'empty'}`}>
                  <div className="layer-slot-header">
                    <span className="layer-label">{SLOT_LABELS[i]}</span>
                  </div>
                  <div className="layer-slot-body">
                    <div className="layer-thumbnail-wrapper" onClick={() => setActiveSelectIndex(i)} style={{ cursor: 'pointer' }} title="Change texture">
                      <TextureThumbnail path={layerPath} />
                    </div>
                    <div className="layer-details">
                      {isAssigned ? (
                        <>
                          <span className="layer-path" title={layerPath}>
                            {layerPath.replace("terrain/", "")}
                          </span>
                          <div style={{ display: 'flex', gap: '0.4rem', marginTop: '0.2rem' }}>
                            <button
                              type="button"
                              className="btn-browse-texture"
                              onClick={() => setActiveSelectIndex(i)}
                              title="Choose a different texture"
                            >
                              🔄 Change
                            </button>
                            <button
                              type="button"
                              className="btn-clear-layer"
                              onClick={() => handleClearTexture(i)}
                              title="Remove texture and reset to white procedural"
                            >
                              🗑️ Clear
                            </button>
                          </div>
                        </>
                      ) : (
                        <>
                          <span className="layer-path empty">1x1 Procedural (White)</span>
                          <button
                            type="button"
                            className="btn-browse-texture"
                            onClick={() => setActiveSelectIndex(i)}
                          >
                            ➕ Browse Texture...
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </EnginePanel>

      {/* Asset Browser Style Selector Modal */}
      {activeSelectIndex !== null && (
        <div className="asset-picker-modal-overlay" onClick={() => { setActiveSelectIndex(null); setSearchQuery(''); }}>
          <div className="asset-picker-modal-content" onClick={(e) => e.stopPropagation()}>
            <div className="picker-modal-header">
              <h3>Select Texture for {SLOT_LABELS[activeSelectIndex].split(":")[1]}</h3>
              <button type="button" className="picker-modal-close" onClick={() => { setActiveSelectIndex(null); setSearchQuery(''); }}>×</button>
            </div>
            
            <div className="picker-modal-search">
              <span className="search-icon">🔍</span>
              <input
                type="text"
                placeholder="Search textures by name..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                autoFocus
              />
              {searchQuery && (
                <button type="button" className="search-clear" onClick={() => setSearchQuery("")}>×</button>
              )}
            </div>

            <div className="picker-modal-grid">
              {filteredAssets.length === 0 ? (
                <div className="empty-picker">No matching texture files found in asset pack.</div>
              ) : (
                filteredAssets.map(asset => {
                  const displayName = asset.path.replace("terrain/", "");
                  return (
                    <div
                      key={asset.path}
                      className="picker-asset-card"
                      onClick={() => {
                        handleAssignTexture(activeSelectIndex, asset.path);
                        setActiveSelectIndex(null);
                        setSearchQuery('');
                      }}
                    >
                      <div className="card-thumbnail-wrapper">
                        <TextureThumbnail path={asset.path} />
                      </div>
                      <div className="card-info">
                        <span className="card-name" title={displayName}>{displayName}</span>
                        <span className="card-path" title={asset.path}>{asset.path}</span>
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          </div>
        </div>
      )}
    </>
  );
}
