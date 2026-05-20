import { useEngineMetrics } from '../context/EngineProvider';
import EnginePanel from './ui/EnginePanel';
import MetricRow from './ui/MetricRow';
import ToggleSwitch from './ui/ToggleSwitch';
import ButtonGroup from './ui/ButtonGroup';
import Vector3Box from './ui/Vector3Box';
import SectionHeader from './ui/SectionHeader';

export default function InfoHUD({ 
  isOpen, 
  onToggle, 
  targetFpsCap = 120, 
  onFpsCapChange, 
  vsync = true, 
  onVsyncChange,
  wireframe = false,
  onWireframeChange,
  wireframeColor = "#000000",
  onWireframeColorChange
}) {
  const { engineFps, engineLatency, resolution, cameraPos } = useEngineMetrics();

  const fpsPill = <span className="pill-fps">{engineFps} FPS</span>;

  return (
    <EnginePanel
      title="Nezumi Engine HUD"
      icon="📊"
      isOpen={isOpen}
      onToggle={onToggle}
      defaultPosition={{ x: window.innerWidth > 360 ? window.innerWidth - 350 : 20, y: 80 }}
      pillTitle="Click to expand Info HUD (Ctrl+I)"
      pillContent={fpsPill}
    >
      <MetricRow 
        label="wgpu Render FPS" 
        value={`${engineFps} FPS`} 
        subValue={`${engineLatency}ms`}
        highlight={true}
      />

      <MetricRow 
        label="Viewport Resolution" 
        value={`${resolution[0]} × ${resolution[1]} px`} 
      />

      <SectionHeader title="Display & Performance" />

      <MetricRow label="Vertical Sync (VSync)">
        <ToggleSwitch
          checked={vsync}
          onChange={onVsyncChange}
          activeLabel="ON"
          inactiveLabel="OFF"
          title={vsync ? "VSync Enabled (Locks to Refresh Rate)" : "VSync Disabled (Immediate Presentation)"}
        />
      </MetricRow>

      <MetricRow label="Wireframe Overlay">
        <ToggleSwitch
          checked={wireframe}
          onChange={onWireframeChange}
          activeLabel="ON"
          inactiveLabel="OFF"
          title={wireframe ? "Wireframe Overlay Enabled" : "Wireframe Overlay Disabled"}
        />
      </MetricRow>

      {wireframe && (
        <MetricRow label="Wireframe Color">
          <div style={{ display: 'flex', alignItems: 'center', gap: '0.5rem' }}>
            <input 
              type="color" 
              className="property-color-picker" 
              value={wireframeColor} 
              onChange={(e) => onWireframeColorChange(e.target.value)} 
            />
            <span style={{ fontFamily: 'monospace', fontSize: '0.75rem', color: '#cbd5e1' }}>{wireframeColor}</span>
          </div>
        </MetricRow>
      )}

      <MetricRow label="Target FPS Limit" direction="column">
        <ButtonGroup
          options={[
            { label: 'MAX', value: 0, title: 'Uncapped FPS' },
            { label: '30', value: 30, title: 'Cap at 30 FPS' },
            { label: '60', value: 60, title: 'Cap at 60 FPS' },
            { label: '120', value: 120, title: 'Cap at 120 FPS' },
            { label: '144', value: 144, title: 'Cap at 144 FPS' },
            { label: '240', value: 240, title: 'Cap at 240 FPS' }
          ]}
          activeValue={targetFpsCap}
          onChange={onFpsCapChange}
          columns={6}
        />
      </MetricRow>

      <SectionHeader title="Camera Location" />

      <Vector3Box 
        x={cameraPos[0]} 
        y={cameraPos[1]} 
        z={cameraPos[2]} 
      />

      <SectionHeader title="Engine Controls" />

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '0.5rem', fontSize: '0.7rem', color: '#94a3b8' }}>
        <div style={{ background: 'rgba(255,255,255,0.03)', padding: '0.35rem 0.5rem', borderRadius: '6px', border: '1px solid rgba(255,255,255,0.05)' }}>
          <div style={{ marginBottom: '0.1rem' }}>🖱️ Hold Left Click</div>
          <div style={{ color: '#38bdf8', fontWeight: '700' }}>Orbit</div>
        </div>
        <div style={{ background: 'rgba(255,255,255,0.03)', padding: '0.35rem 0.5rem', borderRadius: '6px', border: '1px solid rgba(255,255,255,0.05)' }}>
          <div style={{ marginBottom: '0.1rem' }}>🖱️ Hold Mid Click</div>
          <div style={{ color: '#38bdf8', fontWeight: '700' }}>Pan</div>
        </div>
        <div style={{ background: 'rgba(255,255,255,0.03)', padding: '0.35rem 0.5rem', borderRadius: '6px', border: '1px solid rgba(255,255,255,0.05)' }}>
          <div style={{ marginBottom: '0.1rem' }}>🖱️ Scroll Wheel</div>
          <div style={{ color: '#38bdf8', fontWeight: '700' }}>Zoom</div>
        </div>
        <div style={{ background: 'rgba(255,255,255,0.03)', padding: '0.35rem 0.5rem', borderRadius: '6px', border: '1px solid rgba(255,255,255,0.05)' }}>
          <div style={{ marginBottom: '0.1rem' }}>⌨️ WSAD Keys</div>
          <div style={{ color: '#38bdf8', fontWeight: '700' }}>Move</div>
        </div>
      </div>
    </EnginePanel>
  );
}
