import './Vector3Box.css';

export default function Vector3Box({
  label,
  x = 0,
  y = 0,
  z = 0,
  fractionDigits = 2,
  axisLabels = ['X', 'Y', 'Z'],
  className = ''
}) {
  const formatVal = (val) => {
    const num = Number(val);
    return isNaN(num) ? '0.00' : num.toFixed(fractionDigits);
  };

  return (
    <div className={`nezumi-vector3-container ${className}`}>
      {label && <span className="nezumi-vector3-main-label">{label}</span>}
      <div className="nezumi-vector3-boxes">
        <div className="nezumi-coord-box">
          <span className="nezumi-coord-label label-x">{axisLabels[0]}</span>
          <span className="nezumi-coord-val">{formatVal(x)}</span>
        </div>
        <div className="nezumi-coord-box">
          <span className="nezumi-coord-label label-y">{axisLabels[1]}</span>
          <span className="nezumi-coord-val">{formatVal(y)}</span>
        </div>
        <div className="nezumi-coord-box">
          <span className="nezumi-coord-label label-z">{axisLabels[2]}</span>
          <span className="nezumi-coord-val">{formatVal(z)}</span>
        </div>
      </div>
    </div>
  );
}
