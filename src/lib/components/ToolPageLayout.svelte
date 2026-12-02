<script lang="ts">
    import type { Snippet } from "svelte";
    import { resolve } from "$app/paths";
    import { messages } from "$lib/i18n";

    type Props = {
        title: string;
        description: string;
        icon?: string;
        children: Snippet;
    };

    let { title, description, icon, children }: Props = $props();
</script>

<main class="flex-1 pt-4 pb-6 sm:pt-5 sm:pb-8">
    <div class="tio-shell-width">
        <a
            href={resolve("/")}
            class="tio-button tio-ghost -ml-2 inline-flex min-h-8 items-center gap-2 rounded-full px-2 text-sm font-medium"
        >
            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 19-7-7 7-7m-7 7h14" />
            </svg>
            {$messages.backToToolbox}
        </a>

        <div class="mt-3 flex items-start gap-3">
            {#if icon}
                <span class="tio-icon-tile size-10">
                    <img class="tio-tool-icon size-6" src={icon} alt="" draggable="false" />
                </span>
            {/if}
            <div class="min-w-0">
                <h1 class="text-[26px] leading-8 font-semibold tracking-tight sm:text-[30px] sm:leading-9">{title}</h1>
                <p class="mt-1 text-sm leading-6 text-secondary">{description}</p>
            </div>
        </div>

        {@render children()}
    </div>
</main>
