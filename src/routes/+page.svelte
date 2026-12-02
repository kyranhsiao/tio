<script lang="ts">
    import { goto, invalidate } from "$app/navigation";
    import { resolve } from "$app/paths";
    import { tools } from "$lib/data/tools";
    import ToolCard from "$lib/components/ToolCard.svelte";
    import { messages } from "$lib/i18n";
    import { toolInstallationsDependency, uninstallToolPackage } from "$lib/tool-installer";
    import type { PageProps } from "./$types";

    let { data }: PageProps = $props();
    let query = $state("");
    let searchInput: HTMLInputElement | undefined = $state();
    let openMenuToolId = $state<string | null>(null);
    let confirmingUninstallToolId = $state<string | null>(null);
    let uninstallingToolId = $state<string | null>(null);
    let uninstallFailedToolId = $state<string | null>(null);

    let installedToolIds = $derived(new Set(data.installedToolIds));
    let normalizedQuery = $derived(query.trim().toLowerCase());
    let filteredTools = $derived.by(() => {
        if (!normalizedQuery) return tools;
        return tools.filter((tool) => {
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
            class="grid size-7 cursor-pointer place-items-center rounded-lg text-gray-400 transition-colors hover:bg-gray-100 hover:text-gray-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 dark:text-gray-500 dark:hover:bg-gray-800 dark:hover:text-gray-200"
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
                class="absolute right-0 top-8 z-30 min-w-36 rounded-xl border border-gray-200 bg-white p-1.5 shadow-lg dark:border-gray-700 dark:bg-gray-900"
            >
                {#if isConfirming}
                    <div class="flex flex-col gap-1">
                        <button
                            type="button"
                            role="menuitem"
                            class="flex w-full cursor-pointer items-center justify-center rounded-lg bg-rose-600 px-2.5 py-1.5 text-xs font-medium text-white transition-colors hover:bg-rose-700 disabled:cursor-not-allowed disabled:opacity-60"
                            disabled={isUninstalling}
                            onclick={() => uninstallTool(toolId)}
                        >
                            {isUninstalling ? $messages.uninstalling : $messages.confirmUninstall}
                        </button>
                        <button
                            type="button"
                            role="menuitem"
                            class="flex w-full cursor-pointer items-center justify-center rounded-lg px-2.5 py-1.5 text-xs font-medium text-gray-600 transition-colors hover:bg-gray-100 dark:text-gray-300 dark:hover:bg-gray-800"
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
                        class="flex w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-xs font-medium text-rose-600 transition-colors hover:bg-rose-50 dark:text-rose-400 dark:hover:bg-rose-500/10"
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

<main class="bg-tio-radial flex w-full flex-1 flex-col items-center px-4 pt-10 pb-12 sm:px-6 sm:pt-14">
    <div class="w-full max-w-5xl">
        <section class="flex justify-center">
            <form class="w-full max-w-3xl" onsubmit={handleSearchSubmit}>
                <label class="sr-only" for="tool-search">{$messages.search}</label>
                <div class="relative">
                    <svg
                        class="pointer-events-none absolute left-4 top-1/2 size-5 -translate-y-1/2 text-gray-400 dark:text-gray-500"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        aria-hidden="true"
                    >
                        <circle cx="11" cy="11" r="7"></circle>
                        <path d="m20 20-4-4"></path>
                    </svg>
                    <input
                        id="tool-search"
                        bind:this={searchInput}
                        bind:value={query}
                        class="h-13 w-full rounded-2xl border border-gray-200 bg-white/90 pl-12 pr-14 text-sm text-gray-900 shadow-sm outline-none transition duration-200 placeholder:text-gray-400 hover:border-gray-300 hover:shadow-md focus:border-tio-500 focus:ring-4 focus:ring-tio-100/70 sm:text-base dark:border-gray-800 dark:bg-gray-900/90 dark:text-gray-100 dark:placeholder:text-gray-500 dark:hover:border-gray-700 dark:focus:border-tio-400 dark:focus:ring-tio-500/20"
                        type="text"
                        placeholder={$messages.searchPlaceholder}
                        autocomplete="off"
                    />
                    {#if query.length > 0}
                        <button
                            type="button"
                            class="absolute right-3 top-1/2 grid size-7 -translate-y-1/2 cursor-pointer place-items-center rounded-lg text-gray-400 transition-colors hover:bg-gray-100 hover:text-gray-700 focus-visible:outline-2 focus-visible:outline-tio-600 dark:hover:bg-gray-800 dark:hover:text-gray-200"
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
                            class="pointer-events-none absolute right-3.5 top-1/2 hidden -translate-y-1/2 rounded-md border border-gray-200 bg-gray-50 px-1.5 py-0.5 font-sans text-xs font-medium text-gray-400 sm:inline-block dark:border-gray-700 dark:bg-gray-800 dark:text-gray-400"
                        >⌘K</kbd>
                    {/if}
                </div>
            </form>
        </section>

        <section class="mt-8">
            <div class="flex items-center justify-between">
                <h2 class="text-sm font-medium tracking-wide text-gray-500 dark:text-gray-400">
                    {normalizedQuery ? $messages.searchResults : $messages.allTools}
                    <span class="ml-1.5 font-mono text-xs text-gray-400 dark:text-gray-500">({filteredTools.length})</span>
                </h2>
            </div>

            {#if filteredTools.length > 0}
                <div class="mt-3 grid grid-cols-[repeat(auto-fill,minmax(280px,1fr))] gap-4">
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
                <div class="mt-3 flex flex-col items-center justify-center rounded-2xl border border-dashed border-gray-200 bg-white/60 px-6 py-12 text-center dark:border-gray-800 dark:bg-gray-900/40">
                    <p class="text-sm font-medium text-gray-700 dark:text-gray-300">{$messages.searchNoResults}</p>
                    <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">{$messages.searchNoResultsHint}</p>
                    <button
                        type="button"
                        class="mt-4 cursor-pointer rounded-lg border border-gray-200 bg-white px-3 py-1.5 text-xs font-medium text-gray-700 transition-colors hover:bg-gray-50 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200 dark:hover:bg-gray-700"
                        onclick={() => {
                            query = "";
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
    </div>
</main>
