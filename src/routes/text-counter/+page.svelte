<script lang="ts">
    import { isTauri } from "@tauri-apps/api/core";
    import { writeText } from "@tauri-apps/plugin-clipboard-manager";
    import ToolPageLayout from "$lib/components/ToolPageLayout.svelte";
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import { textCounterTool } from "$lib/data/tools";
    import { locale, messages } from "$lib/i18n";
    import { countText } from "$lib/text-counter";

    const example = "你好，世界！\nHello, world! 👋\n\n中英文可以一起统计。";
    const metrics = ["nonWhitespace", "words", "lines", "paragraphs", "utf8Bytes"] as const;

    let input = $state("");
    let editor: HTMLTextAreaElement | undefined = $state();
    let statsCopied = $state(false);
    let copyTimer: ReturnType<typeof setTimeout> | undefined;

    let copy = $derived($messages.textCounter);
    let stats = $derived(countText(input));
    let number = $derived(new Intl.NumberFormat($locale));
    let hasInput = $derived(input.length > 0);

    /** Replace the editor text and return focus to the editor. */
    function setInput(value: string): void {
        input = value;
        editor?.focus();
    }

    async function copyStatistics(): Promise<void> {
        const lines = [
            `${copy.characters}: ${number.format(stats.characters)}`,
            ...metrics.map((metric) => `${copy[metric]}: ${number.format(stats[metric])}`),
        ].join("\n");

        try {
            if (isTauri()) {
                await writeText(lines);
            } else {
                await navigator.clipboard.writeText(lines);
            }
            statsCopied = true;
            clearTimeout(copyTimer);
            copyTimer = setTimeout(() => {
                statsCopied = false;
            }, 1800);
        } catch {
            // Clipboard access may be unavailable in restricted contexts.
        }
    }
</script>

<svelte:head>
    <title>{textCounterTool.name[$locale]} · TIO</title>
    <meta name="description" content={textCounterTool.description[$locale]} />
</svelte:head>

<ToolPageLayout title={textCounterTool.name[$locale]} description={textCounterTool.description[$locale]}>
    <div class="mt-6 grid gap-4 md:grid-cols-[minmax(0,1.7fr)_minmax(0,1fr)] md:items-start">
        <section
            class="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-gray-200 bg-white shadow-xs dark:border-gray-800 dark:bg-gray-900"
            aria-labelledby="text-input-label"
        >
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b border-gray-200 px-4 py-2 sm:px-5 dark:border-gray-800">
                <label id="text-input-label" for="counter-editor" class="py-2 text-sm leading-5 font-medium text-gray-900 dark:text-gray-100">{copy.input}</label>
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        class="min-h-8 rounded-lg border border-gray-200 bg-white px-3 text-xs font-medium text-gray-700 transition-colors enabled:cursor-pointer enabled:hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:cursor-not-allowed disabled:opacity-45 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200 dark:enabled:hover:bg-gray-700"
                        disabled={hasInput}
                        onclick={() => setInput(example)}
                    >{copy.example}</button>
                    <button
                        type="button"
                        class="min-h-8 rounded-lg px-3 text-xs font-medium text-gray-700 transition-colors enabled:cursor-pointer enabled:hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:cursor-not-allowed disabled:opacity-45 dark:text-gray-300 dark:enabled:hover:bg-gray-800"
                        disabled={!hasInput}
                        onclick={() => setInput("")}
                    >{copy.clear}</button>
                </div>
            </div>

            <textarea
                id="counter-editor"
                class="block min-h-72 w-full flex-1 resize-y bg-transparent px-4 py-4 font-mono text-[15px] leading-7 text-gray-900 outline-none placeholder:text-gray-400 focus-visible:shadow-[inset_0_0_0_2px_var(--color-tio-500)] sm:px-5 dark:text-gray-100 dark:placeholder:text-gray-500"
                bind:this={editor}
                bind:value={input}
                placeholder={copy.placeholder}
                dir="auto"
                spellcheck={false}
                autocomplete="off"
            ></textarea>

            <ToolPrivacyNotice message={copy.local} />
        </section>

        <section
            class="min-w-0 rounded-2xl border border-gray-200 bg-white px-4 pt-4 pb-2 shadow-xs sm:px-5 md:sticky md:top-20 md:self-start dark:border-gray-800 dark:bg-gray-900"
            aria-labelledby="text-stats-heading"
        >
            <div class="flex items-center justify-between gap-2">
                <h2 id="text-stats-heading" class="text-sm leading-5 font-medium text-gray-900 dark:text-gray-100">{copy.results}</h2>
                <button
                    type="button"
                    class={[
                        "inline-flex min-h-7 items-center gap-1 rounded-lg border px-2.5 text-xs font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:cursor-not-allowed disabled:opacity-45",
                        statsCopied
                            ? "border-emerald-200 bg-emerald-50 text-emerald-700 dark:border-emerald-500/30 dark:bg-emerald-500/15 dark:text-emerald-300"
                            : "border-gray-200 bg-white text-gray-600 enabled:cursor-pointer enabled:hover:bg-gray-100 enabled:hover:text-gray-900 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-300 dark:enabled:hover:bg-gray-700"
                    ]}
                    disabled={!hasInput}
                    onclick={copyStatistics}
                >
                    {#if statsCopied}
                        <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <path d="M20 6 9 17l-5-5" />
                        </svg>
                        {copy.statsCopied}
                    {:else}
                        <svg class="size-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <rect x="9" y="9" width="13" height="13" rx="2" />
                            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
                        </svg>
                        {copy.copyStats}
                    {/if}
                </button>
            </div>

            <dl class="mt-3.5">
                <div class="rounded-xl bg-tio-50 px-4 py-4 dark:bg-tio-500/15" aria-live="polite" aria-atomic="true">
                    <dt class="text-xs font-medium text-tio-700 dark:text-tio-400">{copy.characters}</dt>
                    <dd
                        class={[
                            "mt-1 font-mono text-[42px] leading-12 font-semibold break-all tabular-nums transition-colors",
                            hasInput ? "text-tio-700 dark:text-tio-400" : "text-tio-700/45 dark:text-tio-400/45"
                        ]}
                    >{number.format(stats.characters)}</dd>
                </div>

                {#each metrics as metric (metric)}
                    <div class="grid min-h-10 grid-cols-[minmax(0,1fr)_auto] items-center gap-3 border-b border-gray-100 py-2 last:border-b-0 dark:border-gray-800">
                        <dt class="text-sm leading-5 text-gray-600 dark:text-gray-400">{copy[metric]}</dt>
                        <dd
                            class={[
                                "text-right font-mono text-sm leading-5 font-medium tabular-nums transition-colors",
                                stats[metric] > 0 ? "text-gray-900 dark:text-gray-100" : "text-gray-400 dark:text-gray-600"
                            ]}
                        >{number.format(stats[metric])}</dd>
                    </div>
                {/each}
            </dl>
        </section>
    </div>
</ToolPageLayout>
