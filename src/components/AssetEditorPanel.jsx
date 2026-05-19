import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./AssetEditorPanel.css";

export default function AssetEditorPanel() {
  const [packStatus, setPackStatus] = useState({
    exists: false,
    path: "",
    size_bytes: 0,
    file_count: 0,
    last_modified: 0,
  });
  
  const [packContents, setPackContents] = useState([]);
  const [looseAssets, setLooseAssets] = useState([]);
  const [selectedTab, setSelectedTab] = useState("pack"); // "pack" or "loose"
  const [searchQuery, setSearchQuery] = useState("");
  
  // Selection details
  const [selectedAsset, setSelectedAsset] = useState(null);
  const [previewDataUrl, setPreviewDataUrl] = useState(null);
  const [loadingPreview, setLoadingPreview] = useState(false);
  const [copiedUuid, setCopiedUuid] = useState(false);
  const [copiedPath, setCopiedPath] = useState(false);

  // Status message overlays
  const [actionStatus, setActionStatus] = useState({ message: "", type: "" }); // type: "success" | "error" | "info"

  const fetchStatusAndLists = async () => {
    try {
      const status = await invoke("get_pack_status");
      setPackStatus(status);
      
      const packed = await invoke("get_assets_in_pack");
      setPackContents(packed);
      
      const loose = await invoke("get_loose_assets");
      setLooseAssets(loose);
    } catch (err) {
      console.error("Failed to query asset data:", err);
      showNotification("Failed to fetch asset metadata from backend.", "error");
    }
  };

  useEffect(() => {
    fetchStatusAndLists();
  }, []);

  const showNotification = (msg, type = "info") => {
    setActionStatus({ message: msg, type });
    setTimeout(() => {
      setActionStatus({ message: "", type: "" });
    }, 4000);
  };

  const handlePack = async () => {
    showNotification("Compiling loose files into asset archive...", "info");
    try {
      await invoke("pack_assets");
      showNotification("Successfully compiled assets.pak and notified engine loop!", "success");
      fetchStatusAndLists();
    } catch (err) {
      showNotification(`Packing failed: ${err}`, "error");
    }
  };

  const handleUnpack = async () => {
    showNotification("Extracting assets.pak archive...", "info");
    try {
      await invoke("unpack_assets");
      showNotification("Successfully extracted archive to the 'res/' folder!", "success");
      fetchStatusAndLists();
    } catch (err) {
      showNotification(`Extraction failed: ${err}`, "error");
    }
  };

  const handleSelectAsset = async (asset) => {
    setSelectedAsset(asset);
    setCopiedUuid(false);
    setCopiedPath(false);
    
    // Check if it's packed or loose
    const path = typeof asset === "string" ? asset : asset.path;
    const isImage = path.endsWith(".jpeg") || path.endsWith(".jpg") || path.endsWith(".png");
    
    if (isImage) {
      setLoadingPreview(true);
      setPreviewDataUrl(null);
      
      try {
        if (typeof asset === "string") {
          // For loose assets, we can fetch preview using the tauri backend command if we packed it,
          // or if they want to preview it, we preview it.
          // Wait! Our preview command loads from assets.pak. If it's loose, does it load?
          // Since our preview command is `preview_asset_base64(path)`, it expects assets.pak to exist.
          // If assets.pak doesn't exist, we can't preview it through pack. But we can build assets.pak first!
          // We will show a warning if assets.pak doesn't exist when previewing.
          if (!packStatus.exists) {
            setPreviewDataUrl(null);
            setLoadingPreview(false);
            return;
          }
          const base64 = await invoke("preview_asset_base64", { path });
          setPreviewDataUrl(base64);
        } else {
          // From pack
          const base64 = await invoke("preview_asset_base64", { path: asset.path });
          setPreviewDataUrl(base64);
        }
      } catch (err) {
        console.error("Preview failed:", err);
      } finally {
        setLoadingPreview(false);
      }
    } else {
      setPreviewDataUrl(null);
    }
  };

  const copyToClipboard = (text, type) => {
    navigator.clipboard.writeText(text);
    if (type === "uuid") {
      setCopiedUuid(true);
      setTimeout(() => setCopiedUuid(false), 2000);
    } else {
      setCopiedPath(true);
      setTimeout(() => setCopiedPath(false), 2000);
    }
  };

  const formatBytes = (bytes) => {
    if (bytes === 0) return "0 Bytes";
    const k = 1024;
    const sizes = ["Bytes", "KB", "MB", "GB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
  };

  const formatEpoch = (epoch) => {
    if (!epoch) return "Never";
    const date = new Date(epoch * 1000);
    return date.toLocaleString();
  };

  // Filter listings based on search
  const filteredPack = packContents.filter((item) =>
    item.path.toLowerCase().includes(searchQuery.toLowerCase())
  );
  
  const filteredLoose = looseAssets.filter((path) =>
    path.toLowerCase().includes(searchQuery.toLowerCase())
  );

  return (
    <div className="asset-editor-panel-wrapper animate-slide-up">
      <div className="asset-editor-header">
        <div className="asset-editor-title-area">
          <span className="asset-editor-icon">📂</span>
          <h2>Asset Database Manager</h2>
          <span className="subtitle-tag">Binary Packaging & Indexing System</span>
        </div>
        {actionStatus.message && (
          <div className={`action-notification ${actionStatus.type}`}>
            <span className="notif-bullet"></span>
            {actionStatus.message}
          </div>
        )}
      </div>

      <div className="asset-editor-body">
        
        {/* COLUMN 1: ARCHIVE STATUS */}
        <div className="asset-column status-column">
          <div className="card-header">Archive Status</div>
          <div className="card-body">
            <div className={`status-badge ${packStatus.exists ? "active" : "missing"}`}>
              {packStatus.exists ? "Archive Mounted (assets.pak)" : "Archive Missing"}
            </div>
            
            <div className="meta-list">
              <div className="meta-item">
                <span className="meta-label">Format:</span>
                <span className="meta-value">{packStatus.exists ? "NEZ Binary v1" : "N/A"}</span>
              </div>
              <div className="meta-item">
                <span className="meta-label">File Count:</span>
                <span className="meta-value">{packStatus.exists ? packStatus.file_count : 0} items</span>
              </div>
              <div className="meta-item">
                <span className="meta-label">Archive Size:</span>
                <span className="meta-value">{packStatus.exists ? formatBytes(packStatus.size_bytes) : "0 Bytes"}</span>
              </div>
              <div className="meta-item">
                <span className="meta-label">Last Pack:</span>
                <span className="meta-value">{packStatus.exists ? formatEpoch(packStatus.last_modified) : "Never"}</span>
              </div>
              <div className="meta-item vertical">
                <span className="meta-label">Registry File:</span>
                <span className="meta-value path-text" title="res/assets.json">res/assets.json</span>
              </div>
            </div>

            <div className="action-button-group">
              <button className="btn-pack-action primary-glow" onClick={handlePack}>
                <span>📦</span> Compile assets.pak
              </button>
              <button 
                className="btn-pack-action secondary-glow" 
                onClick={handleUnpack}
                disabled={!packStatus.exists}
              >
                <span>🔓</span> Extract Pack Contents
              </button>
              <button className="btn-pack-action text-glow" onClick={fetchStatusAndLists}>
                <span>🔄</span> Refresh Registry
              </button>
            </div>
          </div>
        </div>

        {/* COLUMN 2: FILE EXPLORER */}
        <div className="asset-column explorer-column">
          <div className="explorer-tabs">
            <button 
              className={`tab-btn ${selectedTab === "pack" ? "active" : ""}`}
              onClick={() => { setSelectedTab("pack"); setSelectedAsset(null); }}
            >
              Pack Contents ({filteredPack.length})
            </button>
            <button 
              className={`tab-btn ${selectedTab === "loose" ? "active" : ""}`}
              onClick={() => { setSelectedTab("loose"); setSelectedAsset(null); }}
            >
              Loose Source ({filteredLoose.length})
            </button>
          </div>

          <div className="explorer-search">
            <span className="search-icon">🔍</span>
            <input 
              type="text" 
              placeholder="Search assets by name..." 
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
            {searchQuery && (
              <button className="search-clear" onClick={() => setSearchQuery("")}>×</button>
            )}
          </div>

          <div className="explorer-list-container">
            {selectedTab === "pack" ? (
              filteredPack.length === 0 ? (
                <div className="empty-explorer">
                  {packStatus.exists 
                    ? "No matching assets found in pack." 
                    : "Compile assets.pak to view packed entries."
                  }
                </div>
              ) : (
                <div className="explorer-list">
                  <div className="list-header">
                    <span>Path / Name</span>
                    <span>Size</span>
                  </div>
                  {filteredPack.map((item) => {
                    const isSelected = selectedAsset && selectedAsset.path === item.path;
                    const isImg = item.path.endsWith(".jpeg") || item.path.endsWith(".jpg") || item.path.endsWith(".png");
                    return (
                      <div 
                        key={item.uuid}
                        className={`explorer-row ${isSelected ? "selected" : ""}`}
                        onClick={() => handleSelectAsset(item)}
                      >
                        <span className="row-name">
                          <span className="file-icon">{isImg ? "🖼️" : "📄"}</span>
                          {item.path}
                        </span>
                        <span className="row-size">{formatBytes(item.size)}</span>
                      </div>
                    );
                  })}
                </div>
              )
            ) : (
              filteredLoose.length === 0 ? (
                <div className="empty-explorer">No loose files detected in res/ folder.</div>
              ) : (
                <div className="explorer-list">
                  <div className="list-header">
                    <span>Path / Name</span>
                    <span>Status</span>
                  </div>
                  {filteredLoose.map((path) => {
                    const isSelected = selectedAsset === path;
                    const isImg = path.endsWith(".jpeg") || path.endsWith(".jpg") || path.endsWith(".png");
                    return (
                      <div 
                        key={path}
                        className={`explorer-row ${isSelected ? "selected" : ""}`}
                        onClick={() => handleSelectAsset(path)}
                      >
                        <span className="row-name">
                          <span className="file-icon">{isImg ? "🖼️" : "📄"}</span>
                          {path}
                        </span>
                        <span className="row-size tag-loose">Loose</span>
                      </div>
                    );
                  })}
                </div>
              )
            )}
          </div>
        </div>

        {/* COLUMN 3: ASSET DETAIL & PREVIEW */}
        <div className="asset-column preview-column">
          <div className="card-header">Asset Inspector</div>
          <div className="card-body preview-body">
            {!selectedAsset ? (
              <div className="empty-preview">
                <div className="empty-preview-icon">👁️</div>
                <div>Select an asset from the explorer list to inspect metadata and visual preview.</div>
              </div>
            ) : (
              <div className="preview-details-container">
                <div className="visual-preview-box">
                  {loadingPreview ? (
                    <div className="preview-loading">
                      <div className="spinner"></div>
                      <span>Extracting bytes...</span>
                    </div>
                  ) : previewDataUrl ? (
                    <img src={previewDataUrl} alt="Asset Preview" className="preview-image" />
                  ) : (
                    <div className="no-visual-preview">
                      <span>{typeof selectedAsset === "string" && !packStatus.exists ? "No archive loaded to extract preview." : "No visual preview available."}</span>
                    </div>
                  )}
                </div>

                <div className="preview-meta-title">Asset Properties</div>
                <div className="meta-list">
                  <div className="meta-item vertical">
                    <span className="meta-label">Relative Path:</span>
                    <span className="meta-value path-text selectable">
                      {typeof selectedAsset === "string" ? selectedAsset : selectedAsset.path}
                    </span>
                  </div>
                  
                  {typeof selectedAsset !== "string" && (
                    <>
                      <div className="meta-item vertical">
                        <span className="meta-label">Asset UUID:</span>
                        <span className="meta-value uuid-text selectable">
                          {selectedAsset.uuid}
                        </span>
                      </div>
                      <div className="meta-item">
                        <span className="meta-label">Raw Offset:</span>
                        <span className="meta-value">{selectedAsset.offset} bytes</span>
                      </div>
                      <div className="meta-item">
                        <span className="meta-label">Byte Size:</span>
                        <span className="meta-value">{formatBytes(selectedAsset.size)} ({selectedAsset.size} bytes)</span>
                      </div>
                    </>
                  )}
                </div>

                <div className="preview-action-group">
                  {typeof selectedAsset !== "string" && (
                    <button 
                      className={`btn-preview-action ${copiedUuid ? "success" : ""}`}
                      onClick={() => copyToClipboard(selectedAsset.uuid, "uuid")}
                    >
                      {copiedUuid ? "✓ UUID Copied!" : "📋 Copy Asset UUID"}
                    </button>
                  )}
                  <button 
                    className={`btn-preview-action ${copiedPath ? "success" : ""}`}
                    onClick={() => copyToClipboard(typeof selectedAsset === "string" ? selectedAsset : selectedAsset.path, "path")}
                  >
                    {copiedPath ? "✓ Path Copied!" : "🔗 Copy Relative Path"}
                  </button>
                </div>
              </div>
            )}
          </div>
        </div>

      </div>
    </div>
  );
}
