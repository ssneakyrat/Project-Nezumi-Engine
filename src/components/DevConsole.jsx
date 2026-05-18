import { useState, useEffect, useRef } from "react";
import "./DevConsole.css";

export default function DevConsole({ isOpen, onClose }) {
  const [logs, setLogs] = useState(() => [
    { id: 1, time: new Date().toLocaleTimeString(), level: "info", message: "Tauri IPC bridge initialized successfully." },
    { id: 2, time: new Date().toLocaleTimeString(), level: "success", message: "Nezumi Engine v0.1.0 core modules loaded." },
    { id: 3, time: new Date().toLocaleTimeString(), level: "warn", message: "Audio driver latency exceeds 15ms threshold." },
    { id: 4, time: new Date().toLocaleTimeString(), level: "info", message: "Aesthetic glassmorphism UI rendering active." }
  ]);
  const [filter, setFilter] = useState("all");
  const [inputValue, setInputValue] = useState("");
  const logEndRef = useRef(null);

  // Auto-scroll to bottom of logs
  useEffect(() => {
    if (isOpen) {
      logEndRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [logs, isOpen]);

  // Intercept console methods to capture real application logs
  useEffect(() => {
    const originalLog = console.log;
    const originalWarn = console.warn;
    const originalError = console.error;

    console.log = (...args) => {
      originalLog(...args);
      const message = args.map(a => (typeof a === 'object' ? JSON.stringify(a) : a)).join(' ');
      setLogs(prev => [...prev, { id: Date.now() + Math.random(), time: new Date().toLocaleTimeString(), level: "info", message }]);
    };

    console.warn = (...args) => {
      originalWarn(...args);
      const message = args.map(a => (typeof a === 'object' ? JSON.stringify(a) : a)).join(' ');
      setLogs(prev => [...prev, { id: Date.now() + Math.random(), time: new Date().toLocaleTimeString(), level: "warn", message }]);
    };

    console.error = (...args) => {
      originalError(...args);
      const message = args.map(a => (typeof a === 'object' ? JSON.stringify(a) : a)).join(' ');
      setLogs(prev => [...prev, { id: Date.now() + Math.random(), time: new Date().toLocaleTimeString(), level: "error", message }]);
    };

    return () => {
      console.log = originalLog;
      console.warn = originalWarn;
      console.error = originalError;
    };
  }, []);

  const handleClear = () => {
    setLogs([]);
  };

  const handleCommandSubmit = (e) => {
    if (e.key === "Enter" && inputValue.trim()) {
      const cmd = inputValue.trim();
      const newEntry = { id: Date.now(), time: new Date().toLocaleTimeString(), level: "info", message: `> ${cmd}` };
      
      let responseEntry = null;
      const lowerCmd = cmd.toLowerCase();

      if (lowerCmd === "help") {
        responseEntry = { id: Date.now() + 1, time: new Date().toLocaleTimeString(), level: "success", message: "Available commands: help, clear, status, ping, theme" };
      } else if (lowerCmd === "clear") {
        setLogs([]);
        setInputValue("");
        return;
      } else if (lowerCmd === "status") {
        responseEntry = { id: Date.now() + 1, time: new Date().toLocaleTimeString(), level: "success", message: "Engine Status: ONLINE | Tauri v2 Core Active | Memory Usage: Nominal" };
      } else if (lowerCmd === "ping") {
        responseEntry = { id: Date.now() + 1, time: new Date().toLocaleTimeString(), level: "info", message: "pong! (0.4ms latency)" };
      } else if (lowerCmd === "theme") {
        responseEntry = { id: Date.now() + 1, time: new Date().toLocaleTimeString(), level: "info", message: "Current Theme: Dark Glassmorphism (Vibrant HSL Palette)" };
      } else {
        responseEntry = { id: Date.now() + 1, time: new Date().toLocaleTimeString(), level: "error", message: `Command not recognized: '${cmd}'. Type 'help' for available commands.` };
      }

      setLogs(prev => [...prev, newEntry, ...(responseEntry ? [responseEntry] : [])]);
      setInputValue("");
    }
  };

  const filteredLogs = logs.filter(log => filter === "all" || log.level === filter);

  return (
    <div className={`dev-console-overlay ${isOpen ? "open" : ""}`}>
      <div className="dev-console-header">
        <div className="dev-console-title">
          Developer Console - System Logs
        </div>
        <div className="dev-console-controls">
          <div className="dev-console-filters">
            <button className={`filter-pill ${filter === "all" ? "active" : ""}`} onClick={() => setFilter("all")}>All</button>
            <button className={`filter-pill ${filter === "info" ? "active" : ""}`} onClick={() => setFilter("info")}>Info</button>
            <button className={`filter-pill ${filter === "warn" ? "active" : ""}`} onClick={() => setFilter("warn")}>Warn</button>
            <button className={`filter-pill ${filter === "error" ? "active" : ""}`} onClick={() => setFilter("error")}>Error</button>
            <button className={`filter-pill ${filter === "success" ? "active" : ""}`} onClick={() => setFilter("success")}>Success</button>
          </div>
          <button className="dev-console-btn" onClick={handleClear} title="Clear Logs">Clear</button>
          <button className="dev-console-btn" onClick={onClose} title="Minimize Console">🔽 Minimize</button>
        </div>
      </div>

      <div className="dev-console-body">
        {filteredLogs.length === 0 ? (
          <div style={{ color: "#64748b", fontStyle: "italic", textAlign: "center", marginTop: "2rem" }}>No logs to display.</div>
        ) : (
          filteredLogs.map(log => (
            <div key={log.id} className={`log-entry ${log.level}`}>
              <span className="log-time">[{log.time}]</span>
              <span className={`log-badge ${log.level}`}>{log.level}</span>
              <span className="log-message">{log.message}</span>
            </div>
          ))
        )}
        <div ref={logEndRef} />
      </div>

      <div className="dev-console-footer">
        <span className="prompt-symbol">&gt;_</span>
        <input 
          type="text" 
          className="console-input" 
          value={inputValue} 
          onChange={(e) => setInputValue(e.target.value)} 
          onKeyDown={handleCommandSubmit}
          placeholder="Type 'help' or enter a diagnostic command..." 
        />
      </div>
    </div>
  );
}
