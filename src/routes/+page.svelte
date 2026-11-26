<script lang="ts">
    import { invalidate } from "$app/navigation";
    import { invoke } from "@tauri-apps/api/core";
    import { passwordGeneratorTool, tools } from "$lib/data/tools";
    import ToolCard from "$lib/components/ToolCard.svelte";
    import { messages } from "$lib/i18n";
    import { passwordGeneratorInstallation } from "$lib/password-generator";
    import type { PageProps } from "./$types";

    let { data }: PageProps = $props();
    let uninstalling = $state(false);
    let uninstallFailed = $state(false);

    /** Remove the local package and refresh the tool card from disk. */
    async function uninstallPasswordGenerator(): Promise<void> {
        uninstalling = true;
        uninstallFailed = false;
        try {
            await invoke("uninstall_password_generator");
            await invalidate(passwordGeneratorInstallation);
        } catch {
            uninstallFailed = true;
        } finally {
            uninstalling = false;
        }
    }
</script>

{#snippet passwordGeneratorAction()}
    <button
        type="button"
        class="min-h-7 rounded-md border border-gray-200 px-2 text-xs font-medium text-gray-700 transition-colors enabled:cursor-pointer enabled:hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:opacity-60"
        disabled={uninstalling}
        onclick={uninstallPasswordGenerator}
    >{uninstalling ? $messages.passwordGenerator.uninstalling : $messages.passwordGenerator.uninstall}</button>
{/snippet}

<svelte:head>
    <title>{$messages.appName}</title>
</svelte:head>

<main class="flex flex-1 flex-col w-full items-center justify-center p-3 bg-tio-radial">
    <div class="w-full max-w-5xl">
        <section class="flex justify-center">
            <div class="w-full max-w-4xl">
                <label class="sr-only" for="tool-search">{$messages.search}</label>
                <div class="relative">
                    <svg
                        class="pointer-events-none absolute left-4 top-1/2 size-5
                            -translate-y-1/2 text-gray-400"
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
                        class="h-14 w-full rounded-2xl border border-gray-200 bg-white/90 pl-12 pr-5 shadow-sm outline-none transition duration-200 placeholder:text-gray-400 hover:border-gray-300 hover:shadow-md focus:border-tio-500 focus:ring-4 focus:ring-tio-100/70"
                        type="search"
                        placeholder={$messages.searchPlaceholder}
                        autocomplete="off"
                    />
                </div>

            </div>
        </section>
        <section class="mt-6">
            <h2>{$messages.recentlyUsed}</h2>
            <div class="mt-2 grid grid-cols-[repeat(auto-fit,minmax(280px,1fr))] gap-4">
                {#each tools as tool (tool.id)}
                    <ToolCard
                        {tool}
                        availabilityAction={tool.id === passwordGeneratorTool.id && data.passwordGeneratorInstalled ? passwordGeneratorAction : undefined}
                    />
                {/each}
            </div>
            {#if uninstallFailed}
                <p role="status" class="mt-2 text-sm text-gray-700">{$messages.passwordGenerator.uninstallFailed}</p>
            {/if}
        </section>
    </div>

</main>
