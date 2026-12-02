<script lang="ts">
    import { resolve } from "$app/paths";
    import { locale, messages, setLocale } from "$lib/i18n";
    import { theme, toggleTheme } from "$lib/theme";
</script>

<header class="sticky top-0 z-20 shrink-0 border-b border-gray-200/80 bg-white/80 backdrop-blur-md dark:border-gray-800/80 dark:bg-gray-950/80">
    <div class="flex h-14 items-center gap-3 px-5 sm:px-6">
        <a
            href={resolve("/")}
            class="group flex min-w-0 items-center gap-2.5 rounded-lg py-1 pr-1 transition-opacity duration-200 hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-gray-950"
            aria-label={$messages.home}
        >
            <img
                class="size-8 shrink-0 transition-transform duration-200 group-hover:scale-105 sm:size-9"
                src="/favicon.png"
                alt=""
                draggable="false"
            />
            <span class="truncate select-none text-lg font-semibold tracking-tight text-gray-900 sm:text-xl dark:text-gray-100">
                {$messages.appName}
            </span>
        </a>

        <div class="ml-auto flex shrink-0 items-center gap-2">
            <button
                type="button"
                class="grid size-9 cursor-pointer place-items-center rounded-lg border border-gray-200 bg-gray-50 text-gray-600 transition-colors hover:bg-gray-100 hover:text-tio-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 dark:border-gray-800 dark:bg-gray-900 dark:text-gray-300 dark:hover:bg-gray-800 dark:hover:text-tio-400"
                onclick={toggleTheme}
                aria-label={$theme === "dark" ? $messages.switchToLight : $messages.switchToDark}
                title={$theme === "dark" ? $messages.switchToLight : $messages.switchToDark}
            >
                {#if $theme === "dark"}
                    <svg class="size-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="12" cy="12" r="4" />
                        <path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
                    </svg>
                {:else}
                    <svg class="size-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
                    </svg>
                {/if}
            </button>

            <div
                class="flex shrink-0 gap-1 rounded-lg border border-gray-200 bg-gray-50 p-1 dark:border-gray-800 dark:bg-gray-900"
                role="group"
                aria-label={$messages.language}
            >
                <button
                    type="button"
                    lang="zh-CN"
                    aria-pressed={$locale === "zh-CN"}
                    class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-gray-500 transition hover:text-tio-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 aria-pressed:bg-white aria-pressed:text-tio-700 aria-pressed:shadow-sm dark:text-gray-400 dark:hover:text-tio-400 dark:aria-pressed:bg-gray-800 dark:aria-pressed:text-tio-400"
                    onclick={() => setLocale("zh-CN")}
                >中文</button>
                <button
                    type="button"
                    lang="en"
                    aria-pressed={$locale === "en"}
                    class="cursor-pointer rounded-md px-2 py-1 text-xs font-medium text-gray-500 transition hover:text-tio-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 aria-pressed:bg-white aria-pressed:text-tio-700 aria-pressed:shadow-sm dark:text-gray-400 dark:hover:text-tio-400 dark:aria-pressed:bg-gray-800 dark:aria-pressed:text-tio-400"
                    onclick={() => setLocale("en")}
                >EN</button>
            </div>
        </div>
    </div>
</header>
