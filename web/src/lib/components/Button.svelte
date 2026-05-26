<script lang="ts">
  export let variant: 'primary' | 'ghost' = 'primary';
  export let type: 'button' | 'submit' = 'button';
  export let href: string | undefined = undefined;
  export let disabled = false;
</script>

{#if href}
  <a class="btn {variant}" class:disabled href={disabled ? undefined : href} role="button">
    <slot />
  </a>
{:else}
  <button class="btn {variant}" {type} {disabled} on:click>
    <slot />
  </button>
{/if}

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.5em;
    padding: 14px 22px;
    border-radius: var(--radius);
    font-weight: 600;
    font-size: 1rem;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    cursor: pointer;
    transition: transform 0.12s ease, background 0.18s ease, border-color 0.18s ease, box-shadow 0.18s ease;
    text-decoration: none;
    user-select: none;
    min-height: 48px;
    border: 1px solid transparent;
  }

  .btn.primary {
    background: var(--ember);
    color: var(--text);
    box-shadow: 0 0 0 0 var(--ember-soft), 0 6px 24px -8px rgba(220, 38, 38, 0.6);
  }
  .btn.primary:hover:not(.disabled):not(:disabled) {
    background: var(--ember-glow);
    box-shadow: 0 0 0 6px var(--ember-soft), 0 8px 30px -8px rgba(239, 68, 68, 0.7);
    transform: translateY(-1px);
  }

  .btn.ghost {
    background: transparent;
    color: var(--text);
    border-color: var(--smoke);
  }
  .btn.ghost:hover:not(.disabled):not(:disabled) {
    border-color: var(--text-dim);
    background: var(--smoke-soft);
  }

  .btn:active:not(.disabled):not(:disabled) {
    transform: translateY(0);
  }

  .btn:disabled,
  .btn.disabled {
    opacity: 0.5;
    cursor: not-allowed;
    pointer-events: none;
  }
</style>
