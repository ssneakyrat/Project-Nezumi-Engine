import "./LoadingModal.css";

export default function LoadingModal({ isOpen, title = "Loading Workspace", statusText = "Preparing resources..." }) {
  if (!isOpen) return null;

  return (
    <div className="loading-modal-overlay">
      <div className="loading-modal-card">
        <div className="loading-spinner-container">
          <div className="loading-spinner-outer"></div>
          <div className="loading-spinner-inner"></div>
          <span className="loading-spinner-icon">⚡</span>
        </div>
        <h2 className="loading-modal-title">{title}</h2>
        <div className="loading-status-bar">
          <div className="loading-status-progress"></div>
        </div>
        <p className="loading-modal-status">{statusText}</p>
      </div>
    </div>
  );
}
