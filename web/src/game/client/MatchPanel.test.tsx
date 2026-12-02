import { MantineProvider } from '@mantine/core'
import { fireEvent, render, screen } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'
import i18n from '../../i18n'
import { initialGameClientState } from './client'
import { GamePanelView, type GameActions } from './GamePanel'
import { room, snapshot } from './testSupport'

vi.mock('../arena/GameArena', () => ({ GameArena: () => <div /> }))

const actions: GameActions = {
  admit: vi.fn(() => true), ready: vi.fn(() => true), updateSettings: vi.fn(() => true),
  rematch: vi.fn(() => true), movement: vi.fn(() => true), placeBomb: vi.fn(() => true),
  leave: vi.fn(() => true),
}

beforeEach(async () => i18n.changeLanguage('en'))

it.each([
  ['en', 1, 'Player one wins the match with one round win.'],
  ['en', 3, 'Player one wins the match with 3 round wins.'],
  ['en', 9, 'Player one wins the match with 9 round wins.'],
  ['pl', 1, 'Gracz pierwszy wygrywa mecz po jednej wygranej rundzie.'],
  ['pl', 3, 'Gracz pierwszy wygrywa mecz (wygrane rundy: 3).'],
  ['pl', 9, 'Gracz pierwszy wygrywa mecz (wygrane rundy: 9).'],
] as const)('reports the configured winning target in %s at %s wins', async (language, wins, text) => {
  await i18n.changeLanguage(language)
  const current = snapshot(200)
  current.room = room(200, {
    type: 'matchResult', endedAt: 20, rematchAt: 200,
    result: { type: 'winner', seat: 'one', reason: 'roundWins' },
  }, wins)
  current.room.settings.winsToFinish = wins
  current.room.scores[0]!.wins = wins
  current.state.remainingTicks = 0
  render(<MantineProvider env="test"><GamePanelView state={{
    ...initialGameClientState(), connection: 'authenticated', room: current.room,
    snapshot: current, youSeat: 'one',
  }} actions={actions} /></MantineProvider>)
  fireEvent.click(screen.getByRole('button', {
    name: language === 'pl' ? 'Otwórz panel meczu' : 'Open match panel',
  }))
  expect(screen.getByRole('status')).toHaveTextContent(text)
})
