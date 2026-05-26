<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let value = '';
  export let length = 6;
  export let placeholder = '------';

  const dispatch = createEventDispatcher<{ complete: { value: string }; change: { value: string } }>();
  const ALPHABET = /^[A-HJ-NP-Z2-9]*$/;

  function onInput(e: Event) {
    const target = e.target as HTMLInputElement;
    let cleaned = target.value
      .toUpperCase()
      .replace(/\s+/g, '')
      .replace(/[^A-Z0-9]/g, '');
    cleaned = cleaned.slice(0, length);
    if (!ALPHABET.test(cleaned)) {
      cleaned = Array.from(cleaned).filter((c) => ALPHABET.test(c)).join('');
    }
    value = cleaned;
    target.value = cleaned;
    dispatch('change', { value });
    if (value.length === length) {
      dispatch('complete', { value });
    }
  }
</script>

<input
  class="code"
  type="text"
  inputmode="text"
  autocomplete="one-time-code"
  autocapitalize="characters"
  spellcheck="false"
  maxlength={length}
  {placeholder}
  bind:value
  on:input={onInput}
  aria-label="Lobby code"
/>

<style>
  .code {
    width: 100%;
    background: var(--paper-warm);
    border: 3px solid var(--ink);
    color: var(--ink);
    padding: 14px 12px;
    font-family: var(--font-body);
    font-weight: 500;
    font-size: 1.25rem;
    letter-spacing: 0.32em;
    text-align: center;
    text-transform: uppercase;
    min-height: 52px;
    box-shadow: 4px 4px 0 var(--ink);
    transition: background 0.15s, box-shadow 0.12s, transform 0.12s;
  }

  .code::placeholder {
    color: rgba(24, 22, 18, 0.3);
    letter-spacing: 0.32em;
  }

  .code:focus {
    outline: none;
    background: var(--riso-yellow);
    transform: translate(-1px, -1px);
    box-shadow: 5px 5px 0 var(--ink);
  }

  @media (min-width: 500px) {
    .code {
      font-size: 1.5rem;
      letter-spacing: 0.45em;
      padding: 16px;
      box-shadow: 5px 5px 0 var(--ink);
    }
    .code::placeholder { letter-spacing: 0.45em; }
  }
</style>
