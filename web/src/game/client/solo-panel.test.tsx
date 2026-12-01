import { MantineProvider } from '@mantine/core'
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import i18n from '../../i18n'
import type { GameClientState } from './client'
import { initialGameClientState } from './client'
import { GamePanelView, type GameActions } from './GamePanel'
import { room } from './testSupport'
import type { Difficulty } from '../v21/schema'

vi.mock('../arena/GameArena', () => ({ GameArena: () => <div /> }))

const actions = (): GameActions => ({
  admit: vi.fn(() => true), ready: vi.fn(() => true), updateSettings: vi.fn(() => true),
  rematch: vi.fn(() => true), movement: vi.fn(() => true), placeBomb: vi.fn(() => true),
  leave: vi.fn(() => true),
})

function soloState(difficulty: Difficulty = 'standard'): GameClientState {
  const current = room(200, {
    type: 'matchResult', endedAt: 20, rematchAt: 200,
    result: { type: 'winner', seat: 'two', reason: 'roundWins' },
  })
  current.configuration = { controllers: ['human', 'cpu'], cpuDifficulty: difficulty,
    board: { width: 15, height: 13 },
    environment: { stormCloud: true, lairs: { enabled: true, spawnSeconds: 10, maxLivingMobs: 1 },
      spikePits: { enabled: true, warningTicks: 36, raisedTicks: 180 } } }
  current.scores[1]!.wins = 3
  current.settings.winsToFinish = 3
  current.roundNumber = 3
  current.seats[1] = {
    seat: 'two', controller: { type: 'cpu', difficulty }, occupied: true,
    ready: false, rematchReady: true, connection: { type: 'serverControlled' },
  }
  return { ...initialGameClientState(), connection: 'authenticated', room: current, youSeat: 'one' }
}

beforeEach(async () => { localStorage.clear(); await i18n.changeLanguage('en') })
afterEach(cleanup)

it('defaults solo admission to Standard, offers every v20 tier, and disables the selector while busy', () => {
  const controls = actions()
  const state = initialGameClientState()
  const view = render(<MantineProvider env="test"><GamePanelView state={state} actions={controls} /></MantineProvider>)
  const difficulty = screen.getByRole('combobox', { name: 'CPU difficulty' })
  fireEvent.change(difficulty, { target: { value: 'unsupported' } })
  fireEvent.click(screen.getByRole('button', { name: 'Play solo against CPU' }))
  expect(controls.admit).toHaveBeenCalledWith({ type: 'create', mode: { type: 'solo', difficulty: 'standard' } })
  fireEvent.change(difficulty, { target: { value: 'easy' } })
  fireEvent.click(screen.getByRole('button', { name: 'Play solo against CPU' }))
  expect(controls.admit).toHaveBeenLastCalledWith({ type: 'create', mode: { type: 'solo', difficulty: 'easy' } })
  fireEvent.change(difficulty, { target: { value: 'hard' } })
  fireEvent.click(screen.getByRole('button', { name: 'Play solo against CPU' }))
  expect(controls.admit).toHaveBeenLastCalledWith({ type: 'create', mode: { type: 'solo', difficulty: 'hard' } })
  for (const pending of [
    { admissionPending: true },
    { connection: 'connecting' as const },
    { connection: 'authenticating' as const },
    { connection: 'reconnecting' as const },
  ]) {
    view.rerender(<MantineProvider env="test"><GamePanelView state={{ ...state, ...pending }} actions={controls} /></MantineProvider>)
    expect(screen.getByRole('combobox', { name: 'CPU difficulty' })).toBeDisabled()
    expect(screen.getByRole('button', { name: 'Play solo against CPU' })).toBeDisabled()
  }
})

it.each([
  ['en', 'easy', 'Private solo match · Easy CPU', 'CPU opponent'],
  ['en', 'standard', 'Private solo match · Standard CPU', 'CPU opponent'],
  ['en', 'hard', 'Private solo match · Hard CPU', 'CPU opponent'],
  ['pl', 'easy', 'Prywatny mecz solo · Łatwy komputer', 'Komputer'],
  ['pl', 'standard', 'Prywatny mecz solo · Standardowy komputer', 'Komputer'],
  ['pl', 'hard', 'Prywatny mecz solo · Trudny komputer', 'Komputer'],
] as const)('renders the server-provided %s %s difficulty', async (language, difficulty, label, cpu) => {
  await i18n.changeLanguage(language)
  render(<MantineProvider env="test"><GamePanelView state={soloState(difficulty)} actions={actions()} /></MantineProvider>)
  fireEvent.click(screen.getByRole('button', {
    name: language === 'en' ? 'Open match panel' : 'Otwórz panel meczu',
  }))
  expect(screen.getByText(label)).toBeVisible()
  expect(screen.getByRole('list', { name: language === 'en' ? 'Players' : 'Gracze' })).toHaveTextContent(cpu)
})

it.each([
  ['en', 'Solo match', 'CPU opponent wins the match with 3 round wins.', 'Play again'],
  ['pl', 'Mecz solo', 'Komputer wygrywa mecz (wygrane rundy: 3).', 'Zagraj ponownie'],
])('labels the CPU result and enables human rematch in %s without offering an invitation', async (language, label, outcome, rematch) => {
  await i18n.changeLanguage(language)
  const controls = actions()
  render(<MantineProvider env="test"><GamePanelView state={soloState()} actions={controls} /></MantineProvider>)
  expect(screen.getByRole('region', { name: label })).toBeVisible()
  fireEvent.click(screen.getByRole('button', {
    name: language === 'en' ? 'Open match panel' : 'Otwórz panel meczu',
  }))
  expect(screen.getByText(outcome)).toBeVisible()
  expect(screen.queryByText('ABCDEFGH')).not.toBeInTheDocument()
  fireEvent.click(screen.getByRole('button', { name: rematch }))
  expect(controls.rematch).toHaveBeenCalledWith(true)
})
