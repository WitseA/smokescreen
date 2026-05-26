<script lang="ts">
  import { createEventDispatcher } from 'svelte';

  export let value = '';
  export let length = 6;
  export let placeholder = '______';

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
    background: var(--bg-elev);
    border: 1px solid var(--smoke);
    color: var(--text);
    padding: 14px 18px;
    border-radius: var(--radius);
    font-family: 'JetBrains Mono', 'Menlo', monospace;
    font-size: 1.4rem;
    letter-spacing: 0.4em;
    text-align: center;
    width: 100%;
    min-height: 48px;
    transition: border-color 0.18s ease, box-shadow 0.18s ease;
    text-transform: uppercase;
  }

  .code::placeholder {
    color: var(--text-mute);
    letter-spacing: 0.4em;
  }

  .code:focus {
    outline: none;
    border-color: var(--ember);
    box-shadow: 0 0 0 4px var(--ember-soft);
  }
</style>
