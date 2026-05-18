import './SectionHeader.css';

export default function SectionHeader({
  title,
  icon,
  className = '',
  children
}) {
  return (
    <div className={`nezumi-section-header ${className}`}>
      <div className="nezumi-section-title-area">
        {icon && <span className="nezumi-section-icon">{icon}</span>}
        <span className="nezumi-section-title">{title}</span>
      </div>
      {children && <div className="nezumi-section-actions">{children}</div>}
    </div>
  );
}
