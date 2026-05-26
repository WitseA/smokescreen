<script lang="ts">
  export let variant: 'primary' | 'secondary' | 'ghost' = 'primary';
  export let type: 'button' | 'submit' = 'button';
  export let href: string | undefined = undefined;
  export let disabled = false;
</script>

{#if href}
  <a class="btn {variant}" class:disabled href={disabled ? undefined : href} role="button">
    <span class="label"><slot /></span>
    <span class="arrow" aria-hidden="true">→</span>
  </a>
{:else}
  <button class="btn {variant}" {type} {disabled} on:click>
    <span class="label"><slot /></span>
    <span class="arrow" aria-hidden="true">→</span>
  </button>
{/if}

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    padding: 14px 18px;
    border: 3px solid var(--ink);
    background: var(--paper);
    color: var(--ink);
    font-family: var(--font-display);
    font-weight: 900;
    font-size: 1rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    text-align: left;
    text-decoration: none;
    cursor: pointer;
    box-shadow: 4px 4px 0 var(--ink);
    transition: transform 0.12s ease, box-shadow 0.12s ease, background 0.12s ease, color 0.12s ease;
    min-height: 52px;
    user-select: none;
  }

  .btn:hover:not(.disabled):not(:disabled) {
    transform: translate(-2px, -2px);
    box-shadow: 6px 6px 0 var(--ink);
  }
  .btn:active:not(.disabled):not(:disabled) {
    transform: translate(2px, 2px);
    box-shadow: 1px 1px 0 var(--ink);
  }

  .primary {
    background: var(--riso-red);
    color: var(--paper);
  }
  .primary:hover:not(.disabled):not(:disabled) {
    background: var(--ink);
  }

  .secondary {
    background: var(--riso-blue);
    color: var(--paper);
  }
  .secondary:hover:not(.disabled):not(:disabled) {
    background: var(--ink);
  }

  .ghost {
    background: var(--paper);
    color: var(--ink);
  }
  .ghost:hover:not(.disabled):not(:disabled) {
    background: var(--riso-yellow);
  }

  .arrow {
    flex: 0 0 auto;
    font-size: 1.1rem;
    line-height: 1;
  }

  .btn:disabled,
  .btn.disabled {
    opacity: 0.45;
    cursor: not-allowed;
    pointer-events: none;
    box-shadow: 2px 2px 0 var(--ink);
  }

  @media (min-width: 500px) {
    .btn {
      padding: 16px 20px;
      font-size: 1.05rem;
      box-shadow: 5px 5px 0 var(--ink);
    }
    .btn:hover:not(.disabled):not(:disabled) {
      box-shadow: 7px 7px 0 var(--ink);
    }
  }
</style>
