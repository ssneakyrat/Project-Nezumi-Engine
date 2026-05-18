import './ToggleSwitch.css';

export default function ToggleSwitch({
  checked,
  onChange,
  activeLabel = 'ON',
  inactiveLabel = 'OFF',
  title = '',
  className = '',
  disabled = false
}) {
  const handleClick = () => {
    if (!disabled && onChange) {
      onChange(!checked);
    }
  };

  return (
    <div
      className={`nezumi-toggle-switch ${checked ? 'active' : ''} ${disabled ? 'disabled' : ''} ${className}`}
      onClick={handleClick}
      title={title}
      role="switch"
      aria-checked={checked}
    >
      <div className="nezumi-toggle-thumb"></div>
      <span className="nezumi-toggle-label">
        {checked ? activeLabel : inactiveLabel}
      </span>
    </div>
  );
}
