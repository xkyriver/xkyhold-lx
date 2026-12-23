<script lang="ts">
  // The keyring opens the backup, so the password is easy to forget: ask
  // for it now and then, while a new one can still be set from here.
  import { api } from '../lib/api'
  import { t } from '../lib/i18n.svelte'
  import { MIN_PASSWORD, app, explain, refresh } from '../state/app.svelte'

  let password = $state('')
  let next = $state('')
  let next2 = $state('')
  let wrong = $state(false)
  let forgot = $state(false)
  let busy = $state(false)
  let error = $state<string | null>(null)

  async function run(work: () => Promise<void>) {
    busy = true
    error = null
    try {
      await work()
    } catch (err) {
      error = explain(err)
    } finally {
      busy = false
    }
  }

  const confirm = () =>
    run(async () => {
      wrong = !(await api.confirmPassword(password))
      if (wrong) return
      app.notice = t('That is the right password. XkyHold-lx asks again in about three months.')
      await refresh()
    })

  const reset = () =>
    run(async () => {
      await api.resetPassword(next)
      app.notice = t('Password changed. Your recovery key stays the same.')
      await refresh()
    })

  const later = () =>
    run(async () => {
      await api.passwordLater()
      await refresh()
    })
</script>

<section class="card stack">
  {#if !forgot}
    <h2>{t('Do you still know your password?')}</h2>
    <p class="small muted">
      {t('This computer opens your backup without asking. If you lose the computer, only the password or the recovery key opens it.')}
    </p>
    <div>
      <label for="known">{t('Password')}</label>
      <input
        id="known"
        type="password"
        bind:value={password}
        autocomplete="off"
        onkeydown={(e) => e.key === 'Enter' && password && !busy && !app.job && confirm()}
      />
    </div>
    {#if wrong}
      <div class="banner warn" role="status">
        <span>{t('This is not the password of your backup. Try again, or set a new one now, while this computer still opens it.')}</span>
      </div>
    {/if}
    <div class="row end">
      <button class="link small" onclick={() => (forgot = true)} disabled={busy}>{t('I forgot my password')}</button>
      <button class="btn" onclick={later} disabled={busy}>{t('Not now')}</button>
      <button class="btn primary" onclick={confirm} disabled={busy || !password || !!app.job}>{t('Confirm')}</button>
    </div>
  {:else}
    <h2>{t('Set a new password')}</h2>
    <p class="small muted">{t('Your backups stay as they are, and your recovery key stays the same.')}</p>
    <div>
      <label for="fresh">{t('New password')}</label>
      <input id="fresh" type="password" bind:value={next} autocomplete="new-password" />
    </div>
    <div>
      <label for="fresh2">{t('Confirm password')}</label>
      <input id="fresh2" type="password" bind:value={next2} autocomplete="new-password" />
    </div>
    {#if next && next.length < MIN_PASSWORD}
      <p class="small muted">{t('Use at least {n} characters.', { n: MIN_PASSWORD })}</p>
    {:else if next2 && next !== next2}
      <p class="small muted">{t('The two passwords are different.')}</p>
    {/if}
    <div class="row end">
      <button class="btn" onclick={() => (forgot = false)} disabled={busy}>{t('Cancel')}</button>
      <button class="btn primary" onclick={reset} disabled={busy || !!app.job || next.length < MIN_PASSWORD || next !== next2}>
        {t('Change password')}
      </button>
    </div>
  {/if}
  {#if error}<div class="banner warn" role="status"><span>{error}</span></div>{/if}
</section>
