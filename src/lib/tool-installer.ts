import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export const toolInstallationsDependency = "tio:tool-installations";

export type ToolInstallProgress = {
    toolId: string;
    downloaded: number;
    total: number | null;
};

export async function listInstalledTools(): Promise<string[]> {
    return invoke<string[]>("list_installed_tools");
}

export async function loadToolPackage(toolId: string): Promise<number[] | null> {
    return invoke<number[] | null>("load_tool_package", { toolId });
}

export async function installToolPackage(
    toolId: string,
    onProgress?: (progress: ToolInstallProgress) => void
): Promise<number[]> {
    let unlisten: UnlistenFn | undefined;
    if (onProgress) {
        unlisten = await listen<ToolInstallProgress>("tool-install-progress", (event) => {
            if (event.payload.toolId === toolId) {
                onProgress(event.payload);
            }
        });
    }

    try {
        return await invoke<number[]>("install_tool_package", { toolId });
    } finally {
        unlisten?.();
    }
}

export async function uninstallToolPackage(toolId: string): Promise<void> {
    await invoke("uninstall_tool_package", { toolId });
}
