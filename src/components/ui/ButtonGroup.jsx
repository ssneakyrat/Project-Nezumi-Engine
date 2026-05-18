import './ButtonGroup.css';

export default function ButtonGroup({
  options = [],
  activeValue,
  onChange,
  columns, // Optional: custom number of grid columns
  className = '',
  disabled = false
}) {
  const gridStyle = columns ? { gridTemplateColumns: `repeat(${columns}, 1fr)` } : {};

  return (
    <div className={`nezumi-button-group ${className}`} style={gridStyle}>
      {options.map((opt, idx) => {
        const isObj = typeof opt === 'object' && opt !== null;
        const value = isObj ? opt.value : opt;
        const label = isObj ? opt.label : opt;
        const title = isObj ? (opt.title || '') : '';
        const isActive = activeValue === value;

        return (
          <button
            key={idx}
            className={`nezumi-btn-option ${isActive ? 'active' : ''}`}
            onClick={() => !disabled && onChange && onChange(value)}
            title={title}
            disabled={disabled}
            type="button"
          >
            {label}
          </button>
        );
      })}
    </div>
  );
}
