import "./AboutModal.css";

export default function AboutModal({ isOpen, onClose }) {
  if (!isOpen) return null;

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-content glass-card-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <div className="modal-brand-badge">NEZUMI ENGINE</div>
          <button className="modal-close-btn" onClick={onClose}>×</button>
        </div>

        <h2 className="modal-title">Nezumi Engine</h2>
        <p className="modal-version">Version 0.1.0 (Desktop Edition)</p>

        <div className="modal-body">
          <p>
            An advanced, agentic AI-powered desktop engine crafted with stunning glassmorphism, seamless Tauri v2 desktop integration, and rich aesthetics.
          </p>

          <div className="modal-tech-stack">
            <div className="tech-item">
              <span className="tech-label">Core</span>
              <span className="tech-value">Tauri v2 (Rust)</span>
            </div>
            <div className="tech-item">
              <span className="tech-label">Frontend</span>
              <span className="tech-value">React 19 + Vite</span>
            </div>
            <div className="tech-item">
              <span className="tech-label">Styling</span>
              <span className="tech-value">Rich Glassmorphism</span>
            </div>
          </div>
        </div>

        <div className="modal-footer">
          <button className="btn-modal-primary" onClick={onClose}>
            Acknowledge
          </button>
        </div>
      </div>
    </div>
  );
}
