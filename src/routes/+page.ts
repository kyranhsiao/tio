import { browser } from "$app/environment";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { passwordGeneratorInstallation } from "$lib/password-generator";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ depends }) => {
    depends(passwordGeneratorInstallation);
    if (!browser || !isTauri()) return { passwordGeneratorInstalled: false };

    try {
        const bytes = await invoke<number[] | null>("load_password_generator");
        return { passwordGeneratorInstalled: bytes !== null };
    } catch {
        return { passwordGeneratorInstalled: false };
    }
};
