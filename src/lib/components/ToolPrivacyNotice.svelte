<script lang="ts">
    let { message }: { message: string } = $props();
</script>

<p class="flex min-h-10 items-center gap-2 border-t border-hairline bg-recessed px-4 py-2 text-xs leading-4 text-muted sm:px-5">
    <svg class="size-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <rect x="5" y="10" width="14" height="11" rx="2" />
        <path d="M8 10V7a4 4 0 1 1 8 0v3m-4 5v2" />
    </svg>
    {message}
</p>
