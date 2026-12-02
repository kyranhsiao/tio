<script lang="ts">
    import type { Snippet } from "svelte";
    import { resolve } from "$app/paths";
    import { messages } from "$lib/i18n";

    type Props = {
        title: string;
        description: string;
        children: Snippet;
    };

    let { title, description, children }: Props = $props();
</script>

<main class="flex-1 bg-[#f6f7fa] px-4 py-6 text-gray-900 sm:px-8 sm:py-8 dark:bg-gray-950 dark:text-gray-100">
    <div class="mx-auto max-w-6xl">
        <a
            href={resolve("/")}
            class="inline-flex min-h-8 items-center gap-1.5 rounded-md px-1 -ml-1 text-sm font-medium text-gray-600 transition-colors hover:text-tio-700 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-tio-600 dark:text-gray-400 dark:hover:text-tio-400"
        >
            <svg class="size-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m12 19-7-7 7-7m-7 7h14" />
            </svg>
            {$messages.backToToolbox}
        </a>

        <h1 class="mt-3 text-[28px] leading-9 font-semibold tracking-tight text-gray-900 sm:text-[34px] sm:leading-10 dark:text-gray-50">{title}</h1>
        <p class="mt-1.5 text-sm leading-6 text-gray-600 dark:text-gray-400">{description}</p>

        {@render children()}
    </div>
</main>
