import './MetricRow.css';

export default function MetricRow({ 
  label, 
  value, 
  subValue, 
  highlight = false, 
  direction = 'row', // 'row' | 'column'
  className = '', 
  children 
}) {
  return (
    <div className={`nezumi-metric-row direction-${direction} ${className}`}>
      {label && <span className="nezumi-metric-label">{label}</span>}
      
      {(value !== undefined || children) && (
        <div className="nezumi-metric-content">
          {value !== undefined && (
            <div className="nezumi-metric-value-group">
              <span className={`nezumi-metric-value ${highlight ? 'highlight' : ''}`}>
                {value}
              </span>
              {subValue !== undefined && (
                <span className="nezumi-metric-sub">{subValue}</span>
              )}
            </div>
          )}
          {children}
        </div>
      )}
    </div>
  );
}
