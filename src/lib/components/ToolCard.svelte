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

    let isReady = $derived(tool.availability === "bundled" || installed);
</script>

<article
    class="tio-card group relative flex h-full flex-col p-3 min-[53rem]:p-5"
>
    <div class="flex items-start justify-between gap-3">
        <div class="tio-icon-tile size-9 min-[53rem]:size-11">
            <img
                class="tio-tool-icon size-6"
                src={tool.icon}
                alt=""
                draggable="false"
            />
        </div>

        <div class="flex items-center gap-1.5">
            <span class="inline-flex min-h-7 items-center gap-1.5 text-xs font-medium text-muted">
                <span
                    class={[
                        "size-2 rounded-full border",
                        isReady ? "border-tio-600 bg-tio-500 dark:border-tio-400 dark:bg-tio-400" : "border-muted"
                    ]}
                    aria-hidden="true"
                ></span>
                {badgeLabel}
            </span>
            {#if availabilityAction}
                <div class="relative z-10">{@render availabilityAction()}</div>
            {/if}
        </div>
    </div>

    <div class="mt-3 pb-3 min-[53rem]:mt-4 min-[53rem]:pb-4">
        <h3 class="text-base leading-5 font-semibold text-ink min-[53rem]:leading-6">
            {#if tool.href}
                <a
                    href={resolve(tool.href)}
                    class="focus-visible:outline-none after:absolute after:inset-0 after:rounded-2xl focus-visible:after:outline-2 focus-visible:after:outline-offset-2 focus-visible:after:outline-(--tio-focus)"
                >{tool.name[$locale]}</a>
            {:else}
                {tool.name[$locale]}
            {/if}
        </h3>
        <p class="mt-1 text-sm leading-5 text-secondary min-[53rem]:leading-6">{tool.description[$locale]}</p>
    </div>

    <div class="mt-auto flex items-center justify-between border-t border-hairline pt-2 text-xs text-muted min-[53rem]:pt-3">
        <span class="font-medium">{$messages.categories[tool.category]}</span>
        <span class="flex items-center gap-1">
            {#if tool.downloadSize}
                <span>{tool.downloadSize}</span>
            {:else if isReady}
                <span>{$messages.ready}</span>
            {/if}
            {#if tool.href}
                <svg
                    class="size-3.5 group-hover:text-accent motion-safe:transition-[color,translate] motion-safe:duration-150 motion-safe:group-hover:translate-x-0.5"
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
