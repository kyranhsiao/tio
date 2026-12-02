<script lang="ts">
    import { resolve } from "$app/paths";
    import { page } from "$app/state";
    import { locale, messages, setLocale } from "$lib/i18n";
    import { theme, toggleTheme } from "$lib/theme";

    let scrollY = $state(0);
</script>

<svelte:window bind:scrollY />

<header class="tio-header sticky top-0 z-20 shrink-0" class:tio-header-scrolled={scrollY > 8}>
    <div class="tio-shell-width flex h-(--tio-header-height) items-center justify-between gap-3">
        <a
            href={resolve("/")}
            class="tio-button tio-ghost -ml-1.5 flex min-w-0 items-center gap-2 px-1.5 py-1"
            aria-label={$messages.home}
        >
            <img class="size-8 shrink-0 drop-shadow-xs" src="/favicon.png" alt="" draggable="false" />
            {#if page.route.id !== "/"}
                <span class="truncate text-sm font-semibold text-ink select-none">
                    {$messages.appName}
                </span>
            {/if}
        </a>

        <div class="tio-header-controls flex shrink-0 items-center gap-1 p-1">
            <button
                type="button"
                class="tio-button tio-ghost grid size-7 place-items-center"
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
                class="flex items-center gap-0.5"
                role="group"
                aria-label={$messages.language}
            >
                <button
                    type="button"
                    lang="zh-CN"
                    aria-pressed={$locale === "zh-CN"}
                    class="tio-button tio-ghost min-h-7 min-w-8 px-2 text-xs font-medium"
                    onclick={() => setLocale("zh-CN")}
                >中文</button>
                <button
                    type="button"
                    lang="en"
                    aria-pressed={$locale === "en"}
                    class="tio-button tio-ghost min-h-7 min-w-8 px-2 text-xs font-medium"
                    onclick={() => setLocale("en")}
                >EN</button>
            </div>
        </div>
    </div>
</header>
