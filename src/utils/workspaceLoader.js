import { invoke } from "@tauri-apps/api/core";

/**
 * Reusable workspace loader helper.
 * Simulates detailed asset loading stages, triggers backend IPC commands, and reports progress.
 * 
 * @param {string} workspaceType - The workspace type ('scene', 'terrain', etc.)
 * @param {function} onStatusChange - Callback function to update status labels in the UI
 */
export async function loadWorkspace(workspaceType, onStatusChange) {
  if (workspaceType === "scene") {
    onStatusChange("Connecting to engine instance...");
    await new Promise(resolve => setTimeout(resolve, 350));
    
    onStatusChange("Initializing ECS Scene World...");
    try {
      await invoke("load_workspace_scene", { workspaceType });
    } catch (err) {
      console.warn("Tauri invoke load_workspace_scene not available:", err);
    }

    // Wait for the textures to finish loading on the engine thread
    let loading = true;
    while (loading) {
      await new Promise(resolve => setTimeout(resolve, 50));
      try {
        const [isLoadingAssets, stage] = await invoke("get_asset_loading_status");
        loading = isLoadingAssets;
        if (loading && stage) {
          onStatusChange(`Textures: ${stage}`);
        }
      } catch (err) {
        console.warn("Failed to poll status:", err);
        loading = false; // Stop polling on error
      }
    }
    
    onStatusChange("Rebuilding terrain and primitive meshes...");
    await new Promise(resolve => setTimeout(resolve, 300));
    
    onStatusChange("Workspace ready.");
  } else if (workspaceType === "terrain") {
    onStatusChange("Connecting to engine instance...");
    await new Promise(resolve => setTimeout(resolve, 200));

    onStatusChange("Initializing Terrain Editor workspace...");
    try {
      await invoke("load_workspace_scene", { workspaceType });
    } catch (err) {
      console.warn("Tauri invoke load_workspace_scene not available:", err);
    }

    // Wait for textures to finish loading
    let loading = true;
    while (loading) {
      await new Promise(resolve => setTimeout(resolve, 50));
      try {
        const [isLoadingAssets, stage] = await invoke("get_asset_loading_status");
        loading = isLoadingAssets;
        if (loading && stage) {
          onStatusChange(`Textures: ${stage}`);
        }
      } catch (err) {
        console.warn("Failed to poll status:", err);
        loading = false;
      }
    }

    onStatusChange("Workspace ready.");
  } else if (workspaceType === "assets") {
    onStatusChange("Initializing Asset Editor workspace...");
    await new Promise(resolve => setTimeout(resolve, 300));
    
    onStatusChange("Scanning package index table...");
    await new Promise(resolve => setTimeout(resolve, 300));
    
    onStatusChange("Workspace ready.");
  } else {
    onStatusChange("Mounting workspace...");
    await new Promise(resolve => setTimeout(resolve, 500));
    onStatusChange("Workspace ready.");
  }
}

/**
 * Reusable workspace unloader helper.
 * 
 * @param {string} workspaceType - The workspace type ('scene', 'terrain', etc.)
 * @param {function} onStatusChange - Callback function to update status labels in the UI
 */
export async function unloadWorkspace(workspaceType, onStatusChange) {
  if (workspaceType === "scene") {
    onStatusChange("Tearing down scene components...");
    await new Promise(resolve => setTimeout(resolve, 250));
    
    onStatusChange("Clearing WGPU mesh instances...");
    try {
      await invoke("unload_workspace_scene");
    } catch (err) {
      console.warn("Tauri invoke unload_workspace_scene not available:", err);
    }
    await new Promise(resolve => setTimeout(resolve, 350));
    
    onStatusChange("Resources released.");
  } else if (workspaceType === "terrain") {
    onStatusChange("Clearing WGPU mesh instances...");
    try {
      await invoke("unload_workspace_scene");
    } catch (err) {
      console.warn("Tauri invoke unload_workspace_scene not available:", err);
    }
    await new Promise(resolve => setTimeout(resolve, 250));
    onStatusChange("Resources released.");
  } else if (workspaceType === "assets") {
    onStatusChange("Unmounting Asset database caches...");
    await new Promise(resolve => setTimeout(resolve, 300));
    
    onStatusChange("Resources released.");
  } else {
    onStatusChange("Unmounting workspace resources...");
    await new Promise(resolve => setTimeout(resolve, 500));
    onStatusChange("Resources released.");
  }
}
