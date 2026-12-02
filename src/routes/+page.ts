import { browser } from "$app/environment";
import { isTauri } from "@tauri-apps/api/core";
import { listInstalledTools, toolInstallationsDependency } from "$lib/tool-installer";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ depends }) => {
    depends(toolInstallationsDependency);
    if (!browser || !isTauri()) return { installedToolIds: [] as string[] };

    try {
        const installedToolIds = await listInstalledTools();
        return { installedToolIds };
    } catch {
        return { installedToolIds: [] as string[] };
    }
};
