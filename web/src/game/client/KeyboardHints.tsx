import type { ControlAction, KeyboardBindings } from '../arena/bindings'
import { keyLabel } from './controlLabels'
import type { GameCopy } from './locale'

const MOVEMENT_ACTIONS = ['north', 'west', 'south', 'east'] as const satisfies readonly ControlAction[]
const ARROW_SYMBOLS: Readonly<Record<string, string>> = {
  ArrowUp: '↑', ArrowLeft: '←', ArrowDown: '↓', ArrowRight: '→',
}

function KeyHint({ code, copy }: { code: string | undefined; copy: GameCopy }) {
  if (!code) return null
  const label = keyLabel(code, copy)
  return <kbd>{ARROW_SYMBOLS[code] ?? label}</kbd>
}

export function KeyboardHints({ bindings, copy }: { bindings: KeyboardBindings; copy: GameCopy }) {
  return (
    <div className="arena-key-hints" aria-hidden="true">
      <span className="key-hint-group">
        <span>{copy.controls.move}</span>
        {MOVEMENT_ACTIONS.map((action) => <KeyHint key={action} code={bindings[action][0]} copy={copy} />)}
      </span>
      <span className="key-hint-group">
        <span>{copy.controls.actions.bomb}</span>
        <KeyHint code={bindings.bomb[0]} copy={copy} />
      </span>
    </div>
  )
}
