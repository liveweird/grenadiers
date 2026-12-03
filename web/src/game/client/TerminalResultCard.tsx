import { Button, Text } from '@mantine/core'
import type { ReactNode } from 'react'
import type { GameClientState } from './client'
import type { GameActions } from './GamePanel'
import type { GameCopy } from './locale'
import { controllersAvailable } from './roomControllers'

export function TerminalResultCard({ state, actions, copy, outcome }: {
  state: GameClientState; actions: GameActions; copy: GameCopy; outcome: ReactNode
}) {
  const room = state.room
  if (room?.phase.type !== 'matchResult') return null
  const own = room.seats.find((seat) => seat.seat === state.youSeat)
  const unavailable = !controllersAvailable(room) ? copy.rematch.needsPlayers
    : room.tick < room.phase.rematchAt ? copy.rematch.locked : null
  return <section className="terminal-result-card">
    {outcome}
    {unavailable && <Text size="sm">{unavailable}</Text>}
    <div className="terminal-result-actions">
      {own && <Button disabled={Boolean(unavailable) || state.connection !== 'authenticated'
        || state.leavePending || state.admissionPending} onClick={() => actions.rematch(!own.rematchReady)}>
        {own.rematchReady ? copy.rematch.withdraw : copy.rematch.ready}</Button>}
      <Button variant="light" disabled={state.connection !== 'authenticated' || state.admissionPending}
        loading={state.leavePending} onClick={() => actions.leave()}>{copy.lifecycle.mainMenu}</Button>
    </div>
  </section>
}
