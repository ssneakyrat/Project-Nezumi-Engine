import { useState, useEffect, useRef } from 'react';
import './EnginePanel.css';

export default function EnginePanel({
  title = 'Engine Panel',
  icon = '📦',
  isOpen = true,
  onToggle,
  defaultPosition, // Optional initial { x, y } position
  headerActions, // Optional extra action buttons in header
  className = '',
  children
}) {
  const [position, setPosition] = useState(() => defaultPosition || { x: 80, y: 80 });
  const [isDragging, setIsDragging] = useState(false);
  const dragOffset = useRef({ x: 0, y: 0 });

  const handleMouseDown = (e) => {
    if (e.target.closest('.nezumi-panel-actions')) return; // Ignore if clicking action buttons
    setIsDragging(true);
    dragOffset.current = {
      x: e.clientX - position.x,
      y: e.clientY - position.y
    };
  };

  useEffect(() => {
    const handleMouseMove = (e) => {
      if (!isDragging) return;
      
      let newX = e.clientX - dragOffset.current.x;
      let newY = e.clientY - dragOffset.current.y;

      // Screen boundary clamping
      const panelWidth = 320; // from CSS
      const maxW = window.innerWidth - panelWidth;
      const maxH = window.innerHeight - 50; // Keep header accessible

      if (newX < 0) newX = 0;
      if (newX > maxW) newX = maxW;
      if (newY < 56) newY = 56; // Stay below top Menu Bar and Tool Dock
      if (newY > maxH) newY = maxH;

      setPosition({ x: newX, y: newY });
    };

    const handleMouseUp = () => {
      setIsDragging(false);
    };

    if (isDragging) {
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
    }

    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };
  }, [isDragging, position]);

  // Ensure panel stays within window bounds on resize
  useEffect(() => {
    const handleResize = () => {
      setPosition(prev => {
        const panelWidth = 320;
        const maxW = window.innerWidth - panelWidth;
        const maxH = window.innerHeight - 50;

        let newX = prev.x;
        let newY = prev.y;

        if (newX > maxW) newX = maxW < 0 ? 0 : maxW;
        if (newX < 0) newX = 0;
        
        if (newY > maxH) newY = maxH < 56 ? 56 : maxH;
        if (newY < 56) newY = 56;

        if (newX !== prev.x || newY !== prev.y) {
          return { x: newX, y: newY };
        }
        return prev;
      });
    };

    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, []);

  if (!isOpen) {
    return null;
  }

  return (
    <div 
      className={`nezumi-panel-container ${className}`}
      style={{ left: position.x, top: position.y }}
    >
      <div 
        className={`nezumi-panel-header ${isDragging ? 'dragging' : ''}`}
        onMouseDown={handleMouseDown}
        title="Click and drag to move panel"
      >
        <div className="nezumi-panel-title-area">
          <span className="nezumi-panel-icon">{icon}</span>
          <h3 className="nezumi-panel-title">{title}</h3>
        </div>
        <div className="nezumi-panel-actions">
          {headerActions}
          <button 
            className="nezumi-panel-btn close-btn" 
            onClick={onToggle} 
            title="Minimize Panel to Tool Dock"
            type="button"
          >
            ▬
          </button>
        </div>
      </div>

      <div className="nezumi-panel-body">
        {children}
      </div>
    </div>
  );
}
