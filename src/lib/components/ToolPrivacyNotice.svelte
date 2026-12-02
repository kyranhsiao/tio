<script lang="ts">
    let { message }: { message: string } = $props();
</script>

<p class="flex min-h-10 items-center gap-2 border-t border-gray-200 bg-gray-50/90 px-4 py-2 text-xs leading-4 text-gray-600 sm:px-5 dark:border-gray-800 dark:bg-gray-900/60 dark:text-gray-400">
    <svg class="size-4 shrink-0 text-gray-500 dark:text-gray-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <rect x="5" y="10" width="14" height="11" rx="2" />
        <path d="M8 10V7a4 4 0 1 1 8 0v3m-4 5v2" />
    </svg>
    {message}
</p>
