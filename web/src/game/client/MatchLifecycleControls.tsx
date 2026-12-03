import { useEffect, useRef, useState } from 'react'
import type { GameClientState } from './client'
import type { GameCopy } from './locale'

type LifecycleActions = {
  leave(): boolean
  restart(): boolean
}

export function MatchLifecycleControls({ state, actions, copy, onConfirmingChange }: {
  state: GameClientState
  actions: LifecycleActions
  copy: GameCopy
  onConfirmingChange?: ((opened: boolean) => void) | undefined
}) {
  const [confirmation, setConfirmation] = useState<'leave' | 'restart' | null>(null)
  const dialog = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    if (confirmation && !dialog.current?.open) dialog.current?.showModal()
  }, [confirmation])
  const room = state.room
  if (!room) return null
  if (!['countdown', 'running', 'result'].includes(room.phase.type)) return null
  const busy = state.connection !== 'authenticated' || state.admissionPending || state.leavePending
  const open = (kind: 'leave' | 'restart') => {
    if (busy) return
    setConfirmation(kind)
    onConfirmingChange?.(true)
  }
  const content = confirmation && {
    title: copy.lifecycle[confirmation], description: copy.lifecycle[`${confirmation}Effect`],
  }
  return <div className="lifecycle-quick-actions">
    <button type="button" className="lifecycle-action lifecycle-restart compact-toolbar-action"
      aria-label={copy.lifecycle.restart}
      disabled={busy}
      onClick={() => open('restart')}><span className="compact-action-icon" aria-hidden="true">↻</span>
      <span className="compact-action-label">{copy.lifecycle.restart}</span></button>
    <button type="button" className="lifecycle-action lifecycle-leave compact-toolbar-action"
      aria-label={copy.lifecycle.leave}
      disabled={busy}
      onClick={() => open('leave')}><span className="compact-action-icon" aria-hidden="true">×</span>
      <span className="compact-action-label">{copy.lifecycle.leave}</span></button>
    <dialog ref={dialog} className="lifecycle-dialog"
      aria-labelledby={confirmation ? `${confirmation}-match-title` : undefined}
      onClose={() => { setConfirmation(null); onConfirmingChange?.(false) }}>
      {confirmation && content && <>
        <h1 id={`${confirmation}-match-title`}>{content.title}</h1>
        <p>{content.description}</p>
        <form method="dialog"><div className="lifecycle-dialog-actions">
          <button type="submit" value="cancel" autoFocus>{copy.lifecycle.cancel}</button>
          <button type="submit" value={confirmation} className="lifecycle-confirm" disabled={busy}
            onClick={() => { if (!busy) actions[confirmation]() }}>{content.title}</button>
        </div></form>
      </>}
    </dialog>
  </div>
}
