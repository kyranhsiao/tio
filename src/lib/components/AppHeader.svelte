<script lang="ts">
    import { locale, messages, setLocale } from "$lib/i18n";
</script>

<header class="shrink-0 border-b border-gray-200/80 bg-white/90">
    <div class="flex h-14 items-center gap-3 px-5 sm:px-6">
        <a
            href="/"
            class="shrink-0 rounded-lg transition duration-200
                hover:opacity-80
                focus-visible:outline-none focus-visible:ring-2
                focus-visible:ring-tio-500 focus-visible:ring-offset-2"
            aria-label={$messages.home}
        >
            <img
                class="size-9 transition duration-200 group-hover:scale-105"
                src="/favicon.png"
                alt=""
                draggable="false"
            />
        </a>

        <span class="min-w-0 select-none text-lg font-semibold tracking-tight text-gray-900 sm:text-2xl">
            {$messages.appName}
        </span>

        <div
            class="ml-auto flex shrink-0 gap-1 rounded-lg border border-gray-200 bg-gray-50 p-1"
            role="group"
            aria-label={$messages.language}
        >
            <button
                type="button"
                lang="zh-CN"
                aria-pressed={$locale === "zh-CN"}
                class="rounded-md px-2 py-1 text-sm font-medium text-gray-500 transition hover:text-tio-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 aria-pressed:bg-white aria-pressed:text-tio-700 aria-pressed:shadow-sm"
                onclick={() => setLocale("zh-CN")}
            >中文</button>
            <button
                type="button"
                lang="en"
                aria-pressed={$locale === "en"}
                class="rounded-md px-2 py-1 text-sm font-medium text-gray-500 transition hover:text-tio-700 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-tio-500 aria-pressed:bg-white aria-pressed:text-tio-700 aria-pressed:shadow-sm"
                onclick={() => setLocale("en")}
            >EN</button>
        </div>
    </div>
</header>
