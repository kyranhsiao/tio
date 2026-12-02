<script lang="ts">
    import { resolve } from "$app/paths";
    import type { Snippet } from "svelte";
    import type { ToolDefinition } from "$lib/types/tool";
    import { locale, messages } from "$lib/i18n";

    type Props = {
        tool: ToolDefinition;
        installed?: boolean;
        availabilityAction?: Snippet;
    };

    let { tool, installed = false, availabilityAction }: Props = $props();

    let badgeLabel = $derived(
        tool.availability === "bundled"
            ? $messages.bundled
            : installed
              ? $messages.installed
              : $messages.downloadable
    );

    let badgeClasses = $derived(
        tool.availability === "bundled" || installed
            ? "rounded-full bg-emerald-50 px-2.5 py-1 text-xs font-medium text-emerald-700 dark:bg-emerald-500/15 dark:text-emerald-300"
            : "rounded-full bg-tio-50 px-2.5 py-1 text-xs font-medium text-tio-700 dark:bg-tio-500/15 dark:text-tio-400"
    );
</script>

<article
    class="group relative flex h-full flex-col rounded-2xl border border-gray-200/90 bg-white/90 p-5 shadow-xs transition-all duration-200 hover:-translate-y-0.5 hover:border-tio-400 hover:shadow-md dark:border-gray-800 dark:bg-gray-900/85 dark:hover:border-tio-500"
>
    <div class="flex items-start justify-between gap-3">
        <div class="grid size-12 shrink-0 place-items-center rounded-xl bg-tio-50 transition-colors group-hover:bg-tio-100/80 dark:bg-tio-500/15 dark:group-hover:bg-tio-500/25">
            <img
                class="size-6"
                src={tool.icon}
                alt=""
                draggable="false"
            />
        </div>

        <div class="flex items-center gap-1.5">
            <span class={badgeClasses}>{badgeLabel}</span>
            {#if availabilityAction}
                <div class="relative z-10">{@render availabilityAction()}</div>
            {/if}
        </div>
    </div>

    <div class="mt-4 pb-5">
        <h3 class="m-0 text-lg font-semibold tracking-tight text-gray-900 transition-colors group-hover:text-tio-700 dark:text-gray-100 dark:group-hover:text-tio-400">
            {#if tool.href}
                <a
                    href={resolve(tool.href)}
                    class="focus-visible:outline-none after:absolute after:inset-0 after:rounded-2xl focus-visible:after:outline-2 focus-visible:after:outline-offset-2 focus-visible:after:outline-tio-600"
                >{tool.name[$locale]}</a>
            {:else}
                {tool.name[$locale]}
            {/if}
        </h3>
        <p class="mb-0 mt-1.5 text-sm leading-6 text-gray-500 dark:text-gray-400">{tool.description[$locale]}</p>
    </div>

    <div class="mt-auto flex items-center justify-between border-t border-gray-100 pt-3.5 text-xs text-gray-400 dark:border-gray-800 dark:text-gray-500">
        <span class="font-medium">{$messages.categories[tool.category]}</span>
        <span class="flex items-center gap-1">
            {#if tool.downloadSize}
                <span>{tool.downloadSize}</span>
            {:else if tool.availability === "bundled" || installed}
                <span>{$messages.ready}</span>
            {/if}
            {#if tool.href}
                <svg
                    class="size-3.5 transition-transform duration-200 group-hover:translate-x-0.5 group-hover:text-tio-600 dark:group-hover:text-tio-400"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <path d="m9 18 6-6-6-6" />
                </svg>
            {/if}
        </span>
    </div>
</article>
