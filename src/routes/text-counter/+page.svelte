<script lang="ts">
    import { resolve } from "$app/paths";
    import ToolPrivacyNotice from "$lib/components/ToolPrivacyNotice.svelte";
    import { textCounterTool } from "$lib/data/tools";
    import { locale, messages } from "$lib/i18n";
    import { countText } from "$lib/text-counter";

    const example = "你好，世界！\nHello, world! 👋\n\n中英文可以一起统计。";
    const metrics = ["nonWhitespace", "words", "lines", "paragraphs", "utf8Bytes"] as const;

    let input = $state("");
    let editor: HTMLTextAreaElement | undefined = $state();
    let copy = $derived($messages.textCounter);
    let stats = $derived(countText(input));
    let number = $derived(new Intl.NumberFormat($locale));

    /** Replace the editor text and return focus to the editor. */
    function setInput(value: string): void {
        input = value;
        editor?.focus();
    }
</script>

<svelte:head>
    <title>{textCounterTool.name[$locale]} · TIO</title>
    <meta name="description" content={textCounterTool.description[$locale]} />
</svelte:head>

<main class="flex-1 bg-[#f6f7fa] px-4 py-6 text-gray-900 sm:px-8 sm:py-8">
    <div class="mx-auto max-w-6xl">
        <a
            href={resolve("/")}
            class="inline-flex min-h-8 items-center gap-2 rounded-sm text-sm text-gray-600 transition-colors hover:text-tio-700 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-tio-600"
        >
            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 19-7-7 7-7m-7 7h14" />
            </svg>
            {$messages.backToToolbox}
        </a>

        <h1 class="mt-3 text-[32px] leading-10 font-medium sm:text-[36px]">{textCounterTool.name[$locale]}</h1>
        <p class="mt-2 text-sm leading-5 text-gray-600">{textCounterTool.description[$locale]}</p>

        <div class="mt-6 grid gap-4 md:grid-cols-[minmax(0,1.7fr)_minmax(0,1fr)]">
            <section class="flex min-w-0 flex-col overflow-hidden rounded-2xl border border-gray-200 bg-white" aria-labelledby="text-input-label">
                <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 border-b border-gray-200 px-4 py-2 sm:px-5">
                    <label id="text-input-label" for="counter-editor" class="py-2 text-sm leading-5 font-medium">{copy.input}</label>
                    <div class="flex items-center gap-2">
                        <button
                            type="button"
                            class="min-h-9 rounded-lg border border-gray-200 px-3 text-sm font-medium text-gray-700 transition-colors enabled:cursor-pointer enabled:hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:text-gray-500"
                            disabled={input.length > 0}
                            onclick={() => setInput(example)}
                        >{copy.example}</button>
                        <button
                            type="button"
                            class="min-h-9 rounded-lg px-3 text-sm font-medium text-gray-700 transition-colors enabled:cursor-pointer enabled:hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 disabled:text-gray-500"
                            disabled={input.length === 0}
                            onclick={() => setInput("")}
                        >{copy.clear}</button>
                    </div>
                </div>

                <textarea
                    id="counter-editor"
                    class="block min-h-64 w-full flex-1 resize-y px-4 py-4 font-mono text-[15px] leading-7 text-gray-900 outline-none placeholder:text-gray-500 focus-visible:shadow-[inset_0_0_0_2px_var(--color-tio-500)] sm:px-5"
                    bind:this={editor}
                    bind:value={input}
                    placeholder={copy.placeholder}
                    dir="auto"
                    spellcheck={false}
                    autocomplete="off"
                ></textarea>

                <ToolPrivacyNotice message={copy.local} />
            </section>

            <section class="min-w-0 rounded-2xl border border-gray-200 bg-white px-4 pt-4 pb-2 sm:px-5" aria-labelledby="text-stats-heading">
                <h2 id="text-stats-heading" class="text-sm leading-5 font-medium">{copy.results}</h2>
                <dl class="mt-4">
                    <div class="rounded-lg bg-tio-50 px-4 py-4" aria-live="polite" aria-atomic="true">
                        <dt class="text-sm leading-5 text-tio-700">{copy.characters}</dt>
                        <dd class="mt-1 font-mono text-[44px] leading-12 font-medium break-all text-tio-700 tabular-nums">{number.format(stats.characters)}</dd>
                    </div>

                    {#each metrics as metric (metric)}
                        <div class="grid min-h-10 grid-cols-[minmax(0,1fr)_auto] items-center gap-3 border-b border-gray-100 py-2 last:border-b-0">
                            <dt class="text-sm leading-5 text-gray-600">{copy[metric]}</dt>
                            <dd class="text-right font-mono text-sm leading-5 tabular-nums">{number.format(stats[metric])}</dd>
                        </div>
                    {/each}
                </dl>
            </section>
        </div>
    </div>
</main>
