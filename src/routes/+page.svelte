<script lang="ts">
    import { goto, invalidate } from "$app/navigation";
    import { resolve } from "$app/paths";
    import { tools } from "$lib/data/tools";
    import ToolCard from "$lib/components/ToolCard.svelte";
    import { messages } from "$lib/i18n";
    import { toolInstallationsDependency, uninstallToolPackage } from "$lib/tool-installer";
    import type { ToolDefinition } from "$lib/types/tool";
    import type { PageProps } from "./$types";

    const categories = ["all", "text", "encoding"] as const satisfies readonly ("all" | ToolDefinition["category"])[];

    let { data }: PageProps = $props();
    let query = $state("");
    let category = $state<(typeof categories)[number]>("all");
    let searchInput: HTMLInputElement | undefined = $state();
    let openMenuToolId = $state<string | null>(null);
    let confirmingUninstallToolId = $state<string | null>(null);
    let uninstallingToolId = $state<string | null>(null);
    let uninstallFailedToolId = $state<string | null>(null);

    let installedToolIds = $derived(new Set(data.installedToolIds));
    let normalizedQuery = $derived(query.trim().toLowerCase());
    let filteredTools = $derived.by(() => {
        return tools.filter((tool) => {
            if (category !== "all" && tool.category !== category) return false;
            if (!normalizedQuery) return true;

            const fields = [
                tool.name["zh-CN"],
                tool.name.en,
                tool.description["zh-CN"],
                tool.description.en,
                $messages.categories[tool.category],
            ];
            return fields.some((field) => field.toLowerCase().includes(normalizedQuery));
        });
    });

    function closeMenu(): void {
        openMenuToolId = null;
        confirmingUninstallToolId = null;
    }

    function handleWindowClick(event: MouseEvent): void {
        if (!openMenuToolId) return;
        const selector = `[data-tool-menu="${openMenuToolId}"]`;
        const clickedInsideMenu = event
            .composedPath()
            .some((node) => node instanceof Element && node.matches(selector));
        if (!clickedInsideMenu) {
            closeMenu();
        }
    }

    function handleWindowKeydown(event: KeyboardEvent): void {
        if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
            event.preventDefault();
            searchInput?.focus();
            searchInput?.select();
        } else if (event.key === "Escape") {
            if (openMenuToolId) {
                closeMenu();
            } else if (document.activeElement === searchInput && query.length > 0) {
                query = "";
            }
        }
    }

    function handleSearchSubmit(event: SubmitEvent): void {
        event.preventDefault();
        const firstMatch = filteredTools[0];
        if (firstMatch?.href) {
            void goto(resolve(firstMatch.href));
        }
    }

    /** Remove the local package and refresh installed tool states from disk. */
    async function uninstallTool(toolId: string): Promise<void> {
        uninstallingToolId = toolId;
        uninstallFailedToolId = null;
        try {
            await uninstallToolPackage(toolId);
            await invalidate(toolInstallationsDependency);
            closeMenu();
        } catch {
            uninstallFailedToolId = toolId;
        } finally {
            uninstallingToolId = null;
        }
    }
</script>

<svelte:window onkeydown={handleWindowKeydown} onclick={handleWindowClick} />

{#snippet downloadableToolAction(toolId: string)}
    {@const isMenuOpen = openMenuToolId === toolId}
    {@const isConfirming = confirmingUninstallToolId === toolId}
    {@const isUninstalling = uninstallingToolId === toolId}
    <div class="relative" data-tool-menu={toolId}>
        <button
            type="button"
            class="tio-button tio-ghost grid size-7 place-items-center"
            aria-label={$messages.moreActions}
            aria-expanded={isMenuOpen}
            aria-haspopup="menu"
            onclick={() => {
                openMenuToolId = isMenuOpen ? null : toolId;
                confirmingUninstallToolId = null;
            }}
        >
            <svg class="size-4" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <circle cx="5" cy="12" r="1.75" />
                <circle cx="12" cy="12" r="1.75" />
                <circle cx="19" cy="12" r="1.75" />
            </svg>
        </button>

        {#if isMenuOpen}
            <div
                role="menu"
                class="tio-panel tio-menu absolute top-8 right-0 z-30 min-w-36 rounded-xl p-1.5"
            >
                {#if isConfirming}
                    <div class="flex flex-col gap-1">
                        <button
                            type="button"
                            role="menuitem"
                            class="tio-button flex w-full items-center justify-center px-2.5 py-1.5 text-xs font-medium enabled:bg-rose-700 enabled:text-white enabled:hover:bg-rose-800"
                            disabled={isUninstalling}
                            onclick={() => uninstallTool(toolId)}
                        >
                            {isUninstalling ? $messages.uninstalling : $messages.confirmUninstall}
                        </button>
                        <button
                            type="button"
                            role="menuitem"
                            class="tio-button tio-ghost flex w-full items-center justify-center px-2.5 py-1.5 text-xs font-medium"
                            disabled={isUninstalling}
                            onclick={(event) => {
                                event.stopPropagation();
                                confirmingUninstallToolId = null;
                            }}
                        >
                            {$messages.cancel}
                        </button>
                    </div>
                {:else}
                    <button
                        type="button"
                        role="menuitem"
                        class="tio-button flex w-full items-center gap-2 px-2.5 py-1.5 text-left text-xs font-medium text-rose-700 hover:bg-rose-50 dark:text-rose-300 dark:hover:bg-rose-500/10"
                        onclick={(event) => {
                            event.stopPropagation();
                            confirmingUninstallToolId = toolId;
                        }}
                    >
                        <svg class="size-3.5 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M3 6h18m-2 0v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
                        </svg>
                        {$messages.uninstall}
                    </button>
                {/if}
            </div>
        {/if}
    </div>
{/snippet}

<svelte:head>
    <title>{$messages.appName}</title>
</svelte:head>

<main class="tio-launcher-content tio-shell-width flex-1">
    <section class="flex flex-col items-center" aria-labelledby="launcher-title">
        <h1 id="launcher-title" class="tio-launcher-title text-center">{$messages.appName}</h1>
        <p class="tio-launcher-description mt-1 text-center text-sm font-medium">{$messages.appDescription}</p>
        <form class="w-full max-w-2xl" onsubmit={handleSearchSubmit}>
            <label class="sr-only" for="tool-search">{$messages.search}</label>
            <div class="tio-panel tio-search relative">
                <span class="tio-search-beam" aria-hidden="true">
                    <span class="tio-search-beam-spot"></span>
                </span>
                <svg
                    class="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-muted"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.75"
                    aria-hidden="true"
                >
                    <circle cx="11" cy="11" r="7"></circle>
                    <path d="m20 20-4-4"></path>
                </svg>
                <input
                    id="tool-search"
                    bind:this={searchInput}
                    bind:value={query}
                    class="tio-editor h-12 w-full rounded-xl pr-14 pl-12 text-sm"
                    type="text"
                    placeholder={$messages.searchPlaceholder}
                    autocomplete="off"
                />
                {#if query.length > 0}
                    <button
                        type="button"
                        class="tio-button tio-ghost absolute top-1/2 right-3 grid size-7 -translate-y-1/2 place-items-center"
                        aria-label={$messages.searchClear}
                        onclick={() => {
                            query = "";
                            searchInput?.focus();
                        }}
                    >
                        <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                            <path d="M18 6 6 18M6 6l12 12" />
                        </svg>
                    </button>
                {:else}
                    <kbd
                        class="tio-kbd pointer-events-none absolute top-1/2 right-3 hidden -translate-y-1/2 bg-recessed sm:inline-block"
                    >⌘K</kbd>
                {/if}
            </div>
        </form>
    </section>

    <section class="tio-launcher-tools">
        <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 class="text-sm font-semibold">
                {normalizedQuery ? $messages.searchResults : $messages.allTools}
                <span class="ml-1 font-mono text-xs font-normal text-muted tabular-nums">({filteredTools.length})</span>
            </h2>
            <div class="tio-segments rounded-full p-0.5" role="group" aria-label={$messages.allTools}>
                {#each categories as option (option)}
                    <button
                        type="button"
                        class="tio-segment min-h-6 rounded-full px-3 text-xs font-medium"
                        aria-pressed={category === option}
                        onclick={() => (category = option)}
                    >{option === "all" ? $messages.allCategories : $messages.categories[option]}</button>
                {/each}
            </div>
        </div>

        {#if filteredTools.length > 0}
            <div class="tio-launcher-grid mt-3 grid gap-4">
                {#each filteredTools as tool (tool.id)}
                    {@const isInstalled = tool.availability === "downloadable" && installedToolIds.has(tool.id)}
                    {#snippet cardAction()}
                        {@render downloadableToolAction(tool.id)}
                    {/snippet}
                    <ToolCard
                        {tool}
                        installed={isInstalled}
                        availabilityAction={isInstalled ? cardAction : undefined}
                    />
                {/each}
            </div>
        {:else}
            <div class="mt-3 flex flex-col items-center justify-center rounded-2xl border border-dashed border-edge bg-surface/60 px-6 py-12 text-center">
                <p class="text-sm font-medium">{$messages.searchNoResults}</p>
                <p class="mt-1 text-xs text-muted">{$messages.searchNoResultsHint}</p>
                <button
                    type="button"
                    class="tio-button tio-secondary mt-4 px-3 py-1.5 text-xs font-medium"
                    onclick={() => {
                        query = "";
                        category = "all";
                        searchInput?.focus();
                    }}
                >
                    {$messages.searchClear}
                </button>
            </div>
        {/if}

        {#if uninstallFailedToolId}
            <p
                role="status"
                class="mt-4 flex items-center gap-2 rounded-xl border border-rose-200 bg-rose-50 px-3.5 py-2.5 text-sm text-rose-700 dark:border-rose-500/30 dark:bg-rose-500/10 dark:text-rose-300"
            >
                <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="12" cy="12" r="10" />
                    <path d="M12 8v4m0 4h.01" />
                </svg>
                {$messages.uninstallFailed}
            </p>
        {/if}
    </section>
</main>
