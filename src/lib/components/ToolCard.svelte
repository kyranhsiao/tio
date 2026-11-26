<script lang="ts">
    import { resolve } from "$app/paths";
    import type { Snippet } from "svelte";
    import type { ToolDefinition } from "$lib/types/tool";
    import { locale, messages } from "$lib/i18n";
    type Props = {
        tool: ToolDefinition;
        availabilityAction?: Snippet;
    };
    let { tool, availabilityAction }: Props = $props();
</script>

<article class={[
    "relative flex h-full flex-col rounded-2xl border border-gray-200 bg-white/90 p-5 shadow-sm",
    tool.href
        ? "transition-colors duration-150 hover:border-tio-500"
        : "transition-all duration-200 hover:-translate-y-1 hover:border-tio-100 hover:shadow-lg"
]}>
    <div class="flex items-start justify-between gap-4">
        <div class="grid size-12 shrink-0 place-items-center rounded-xl bg-tio-50">
            <img
                class="size-6"
                src={tool.icon}
                alt=""
                draggable="false"
            />

        </div>
        {#if availabilityAction}
            <div class="relative z-10">{@render availabilityAction()}</div>
        {:else}
            <span
                class={tool.availability === "bundled" ?
                "rounded-full bg-emerald-50 px-2.5 py-1 text-xs font-medium text-emerald-700" :
                "rounded-full bg-tio-50 px-2.5 py-1 text-xs font-medium text-tio-700"}
            >
                {tool.availability === "bundled" ? $messages.bundled : $messages.downloadable}
            </span>
        {/if}
    </div>

    <div class="mt-5">
        <h3 class="m-0 text-lg font-semibold tracking-tight text-gray-900">
            {#if tool.href}
                <a
                    href={resolve(tool.href)}
                    class="focus-visible:outline-none after:absolute after:inset-0 after:rounded-2xl focus-visible:after:outline-2 focus-visible:after:outline-offset-2 focus-visible:after:outline-tio-600"
                >{tool.name[$locale]}</a>
            {:else}
                {tool.name[$locale]}
            {/if}
        </h3>
        <p class="mb-0 mt-2 text-sm leading-6 text-gray-500">{tool.description[$locale]}</p>
    </div>

    <div class="mt-auto flex items-center justify-between border-t border-gray-100 pt-4 text-xs text-gray-400">
        <span class="font-medium">{$messages.categories[tool.category]}</span>
        {#if tool.downloadSize}
            <span>{tool.downloadSize}</span>
        {:else if tool.availability === "bundled"}
            <span>{$messages.ready}</span>
        {/if}
    </div>
</article>
