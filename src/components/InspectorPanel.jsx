import { useState, useEffect } from 'react';
import { useScene } from '../context/SceneProvider';
import EnginePanel from './ui/EnginePanel';
import SectionHeader from './ui/SectionHeader';
import MetricRow from './ui/MetricRow';
import ToggleSwitch from './ui/ToggleSwitch';
import './InspectorPanel.css';

export default function InspectorPanel({ isOpen, onToggle }) {
  const { entities, selectedEntityId, updateComponent } = useScene();
  const entity = selectedEntityId ? entities[selectedEntityId] : null;
  const [scriptSource, setScriptSource] = useState('');

  useEffect(() => {
    setScriptSource(entity?.script?.source || '');
  }, [entity?.script?.source, selectedEntityId]);

  if (!isOpen) return null;

  const getMeshIcon = (meshType) => {
    if (meshType === 'Cube') return '📦';
    if (meshType === 'Terrain') return '🏔️';
    if (meshType === 'LightIndicator') return '💡';
    return '📦';
  };

  // Helper to convert [r, g, b, a] float array to #RRGGBB hex string
  const rgbaToHex = (rgba) => {
    if (!rgba || rgba.length < 3) return '#ffffff';
    const r = Math.round(rgba[0] * 255).toString(16).padStart(2, '0');
    const g = Math.round(rgba[1] * 255).toString(16).padStart(2, '0');
    const b = Math.round(rgba[2] * 255).toString(16).padStart(2, '0');
    return `#${r}${g}${b}`;
  };

  // Helper to convert #RRGGBB hex string to [r, g, b, a] float array
  const hexToRgba = (hex, existingAlpha = 1.0) => {
    const r = parseInt(hex.slice(1, 3), 16) / 255.0;
    const g = parseInt(hex.slice(3, 5), 16) / 255.0;
    const b = parseInt(hex.slice(5, 7), 16) / 255.0;
    return [r, g, b, existingAlpha];
  };

  const renderSliderGroup = (label, values, onChange, min, max, step, labels = ['X', 'Y', 'Z']) => (
    <div className="property-group">
      <div style={{ fontSize: '0.75rem', fontWeight: '600', color: '#cbd5e1', marginBottom: '0.2rem' }}>{label}</div>
      {values.map((val, idx) => (
        <div key={labels[idx]} className="property-slider-row">
          <span className={`property-label label-${labels[idx].toLowerCase()}`}>{labels[idx]}</span>
          <input 
            type="range" 
            className="property-slider" 
            min={min} 
            max={max} 
            step={step} 
            value={val} 
            onChange={(e) => {
              const copy = [...values];
              copy[idx] = parseFloat(e.target.value);
              onChange(copy);
            }} 
          />
          <input 
            type="number" 
            className="property-input" 
            min={min} 
            max={max} 
            step={step} 
            value={val} 
            onChange={(e) => {
              const copy = [...values];
              copy[idx] = parseFloat(e.target.value) || 0;
              onChange(copy);
            }} 
          />
        </div>
      ))}
    </div>
  );

  return (
    <EnginePanel
      title="Property Inspector"
      icon="🛠️"
      isOpen={isOpen}
      onToggle={onToggle}
      defaultPosition={{ x: window.innerWidth > 360 ? window.innerWidth - 350 : 20, y: 460 }} // Position below Info HUD
      className="inspector-container"
    >
      <div className="inspector-body">
        {!entity ? (
          <div className="empty-inspector">Select an entity from the Scene Hierarchy to inspect its properties.</div>
        ) : (
          <>
            <div className="inspector-entity-header">
              <span className="inspector-entity-icon">
                {entity.mesh_renderer ? getMeshIcon(entity.mesh_renderer.mesh_type) : '📦'}
              </span>
              <span className="inspector-entity-name">{entity.name}</span>
              <span className="inspector-entity-uuid">{selectedEntityId.slice(0, 8)}...</span>
            </div>

            {entity.transform && (
              <>
                <SectionHeader title="Transform Component" />
                {renderSliderGroup("Position", entity.transform.pos, (newPos) => updateComponent(selectedEntityId, 'transform', { pos: newPos }), -30, 30, 0.1)}
                {renderSliderGroup("Rotation", entity.transform.rot, (newRot) => updateComponent(selectedEntityId, 'transform', { rot: newRot }), 0, 360, 1)}
                {renderSliderGroup("Scale", entity.transform.scale, (newScale) => updateComponent(selectedEntityId, 'transform', { scale: newScale }), 0.1, 10, 0.1)}
              </>
            )}

            {entity.animation && (
              <>
                <SectionHeader title="Animation Component" />
                <MetricRow label="Animation Paused">
                  <ToggleSwitch 
                    checked={entity.animation.is_paused} 
                    onChange={(checked) => updateComponent(selectedEntityId, 'animation', { is_paused: checked })}
                    activeLabel="PAUSED" 
                    inactiveLabel="PLAY" 
                  />
                </MetricRow>
                {renderSliderGroup("Rotation Speed", entity.animation.rot_speed, (newSpeed) => updateComponent(selectedEntityId, 'animation', { rot_speed: newSpeed }), -360, 360, 1)}
              </>
            )}

            {entity.material && (
              <>
                <SectionHeader title="Material Component" />
                <MetricRow label="Base Color">
                  <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                    <input 
                      type="color" 
                      className="property-color-picker" 
                      value={rgbaToHex(entity.material.color)} 
                      onChange={(e) => updateComponent(selectedEntityId, 'material', { color: hexToRgba(e.target.value, entity.material.color[3]) })} 
                    />
                    <span style={{ fontFamily: 'monospace', fontSize: '0.75rem', color: '#cbd5e1' }}>{rgbaToHex(entity.material.color)}</span>
                  </div>
                </MetricRow>
                <MetricRow label="Unlit / Glowing">
                  <ToggleSwitch 
                    checked={entity.material.is_unlit} 
                    onChange={(checked) => updateComponent(selectedEntityId, 'material', { is_unlit: checked })} 
                    activeLabel="ON" 
                    inactiveLabel="OFF" 
                  />
                </MetricRow>
                {entity.material.texture_splatting && (
                  <MetricRow label="Texture Splatting" value="6 Layers Active" highlight={true} />
                )}
              </>
            )}

            {entity.point_light && (
              <>
                <SectionHeader title="Point Light Component" />
                <MetricRow label="Light Color">
                  <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
                    <input 
                      type="color" 
                      className="property-color-picker" 
                      value={rgbaToHex(entity.point_light.color)} 
                      onChange={(e) => updateComponent(selectedEntityId, 'point_light', { color: hexToRgba(e.target.value, entity.point_light.color[3]) })} 
                    />
                    <span style={{ fontFamily: 'monospace', fontSize: '0.75rem', color: '#cbd5e1' }}>{rgbaToHex(entity.point_light.color)}</span>
                  </div>
                </MetricRow>

                <div className="property-group">
                  <div style={{ fontSize: '0.75rem', fontWeight: '600', color: '#cbd5e1', marginBottom: '0.2rem' }}>Intensity</div>
                  <div className="property-slider-row">
                    <input 
                      type="range" 
                      className="property-slider" 
                      min={0} 
                      max={5} 
                      step={0.1} 
                      value={entity.point_light.intensity} 
                      onChange={(e) => updateComponent(selectedEntityId, 'point_light', { intensity: parseFloat(e.target.value) })} 
                    />
                    <input 
                      type="number" 
                      className="property-input" 
                      min={0} 
                      max={5} 
                      step={0.1} 
                      value={entity.point_light.intensity} 
                      onChange={(e) => updateComponent(selectedEntityId, 'point_light', { intensity: parseFloat(e.target.value) || 0 })} 
                    />
                  </div>
                </div>

                <MetricRow label="Orbit Simulation">
                  <ToggleSwitch 
                    checked={entity.point_light.is_orbiting} 
                    onChange={(checked) => updateComponent(selectedEntityId, 'point_light', { is_orbiting: checked })} 
                    activeLabel="ORBIT" 
                    inactiveLabel="STATIC" 
                  />
                </MetricRow>

                {entity.point_light.is_orbiting && (
                  <div className="property-group">
                    <div style={{ fontSize: '0.75rem', fontWeight: '600', color: '#cbd5e1', marginBottom: '0.2rem' }}>Orbit Speed</div>
                    <div className="property-slider-row">
                      <input 
                        type="range" 
                        className="property-slider" 
                        min={0} 
                        max={2} 
                        step={0.05} 
                        value={entity.point_light.orbit_speed} 
                        onChange={(e) => updateComponent(selectedEntityId, 'point_light', { orbit_speed: parseFloat(e.target.value) })} 
                      />
                      <input 
                        type="number" 
                        className="property-input" 
                        min={0} 
                        max={2} 
                        step={0.05} 
                        value={entity.point_light.orbit_speed} 
                        onChange={(e) => updateComponent(selectedEntityId, 'point_light', { orbit_speed: parseFloat(e.target.value) || 0 })} 
                      />
                    </div>
                  </div>
                )}
              </>
            )}

            {entity.script && (
              <>
                <SectionHeader title="Rhai Script Component" />
                <MetricRow label="Script Active">
                  <ToggleSwitch 
                    checked={entity.script.is_active} 
                    onChange={(checked) => updateComponent(selectedEntityId, 'script', { is_active: checked })} 
                    activeLabel="ACTIVE" 
                    inactiveLabel="DISABLED" 
                  />
                </MetricRow>
                <div className="property-group">
                  <div style={{ fontSize: '0.75rem', fontWeight: '600', color: '#cbd5e1', marginBottom: '0.4rem', display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                    <span>Script Source (.rhai)</span>
                    <button 
                      className="apply-script-btn" 
                      onClick={() => updateComponent(selectedEntityId, 'script', { source: scriptSource })}
                    >
                      Apply Script
                    </button>
                  </div>
                  <textarea 
                    className="script-editor-textarea" 
                    value={scriptSource} 
                    onChange={(e) => setScriptSource(e.target.value)}
                    rows={6}
                    spellCheck={false}
                    placeholder="// Write Rhai script here..."
                  />
                </div>
              </>
            )}
          </>
        )}
      </div>
    </EnginePanel>
  );
}
