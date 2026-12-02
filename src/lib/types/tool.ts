import type { Pathname } from "$app/types";
import type { LocalizedText } from "$lib/i18n";

export type ToolAvailability = "bundled" | "downloadable";

export type ToolDefinition = {
    id: string;
    name: LocalizedText;
    description: LocalizedText;
    category: "text" | "encoding";
    icon: string;
    href?: Pathname;
    availability: ToolAvailability;
    downloadSize?: string;
};
