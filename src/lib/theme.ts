import { readonly, writable } from "svelte/store";

export type Theme = "light" | "dark";

const storageKey = "tio.theme";
const currentTheme = writable<Theme>("light");

export const theme = readonly(currentTheme);

function applyTheme(nextTheme: Theme): void {
    document.documentElement.classList.toggle("dark", nextTheme === "dark");
    document.documentElement.style.colorScheme = nextTheme;
}

/** Restore saved theme or fall back to the operating system preference. */
export function initializeTheme(): void {
    let resolved: Theme = "light";
    try {
        const saved = localStorage.getItem(storageKey);
        if (saved === "light" || saved === "dark") {
            resolved = saved;
        } else if (window.matchMedia("(prefers-color-scheme: dark)").matches) {
            resolved = "dark";
        }
    } catch {
        if (window.matchMedia?.("(prefers-color-scheme: dark)").matches) {
            resolved = "dark";
        }
    }
    currentTheme.set(resolved);
    applyTheme(resolved);
}

/** Switch between light and dark themes and persist the choice. */
export function setTheme(nextTheme: Theme): void {
    currentTheme.set(nextTheme);
    applyTheme(nextTheme);
    try {
        localStorage.setItem(storageKey, nextTheme);
    } catch {
        // Theme switching still works without persistent storage.
    }
}

export function toggleTheme(): void {
    let next: Theme = "dark";
    currentTheme.update((value) => {
        next = value === "dark" ? "light" : "dark";
        return next;
    });
    applyTheme(next);
    try {
        localStorage.setItem(storageKey, next);
    } catch {
        // Theme switching still works without persistent storage.
    }
}
