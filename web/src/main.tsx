import '@mantine/core/styles/baseline.css'
import '@mantine/core/styles/default-css-variables.css'
import '@mantine/core/styles/global.css'
import '@mantine/core/styles/ScrollArea.css'
import '@mantine/core/styles/UnstyledButton.css'
import '@mantine/core/styles/VisuallyHidden.css'
import '@mantine/core/styles/Paper.css'
import '@mantine/core/styles/Overlay.css'
import '@mantine/core/styles/Loader.css'
import '@mantine/core/styles/CloseButton.css'
import '@mantine/core/styles/Group.css'
import '@mantine/core/styles/ModalBase.css'
import '@mantine/core/styles/Input.css'
import '@mantine/core/styles/FloatingIndicator.css'
import '@mantine/core/styles/Alert.css'
import '@mantine/core/styles/Text.css'
import '@mantine/core/styles/Combobox.css'
import '@mantine/core/styles/InlineInput.css'
import '@mantine/core/styles/Checkbox.css'
import '@mantine/core/styles/Badge.css'
import '@mantine/core/styles/Button.css'
import '@mantine/core/styles/Modal.css'
import '@mantine/core/styles/SegmentedControl.css'
import '@mantine/core/styles/SimpleGrid.css'
import '@mantine/core/styles/Stack.css'
import '@mantine/core/styles/Title.css'
import { createTheme, MantineProvider } from '@mantine/core'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './i18n'
import { App } from './App'
import { ErrorBoundary } from './ErrorBoundary'

const theme = createTheme({
  colors: {
    courtyardGold: ['#fff8e6', '#f8ebca', '#efdaa2', '#e6c77e', '#e6ba68', '#d9a64d', '#c18e35', '#9c7027', '#78541d', '#543b18'],
    dark: ['#f0eee6', '#bdc9d2', '#a4b4c1', '#718695', '#3a4e5e', '#2c4052', '#253747', '#1c2a38', '#15222f', '#111b26'],
  },
  primaryColor: 'courtyardGold',
  primaryShade: 4,
  fontFamily: '"Avenir Next", "Segoe UI", sans-serif',
  headings: { fontFamily: '"Avenir Next", "Segoe UI", sans-serif', fontWeight: '700' },
  defaultRadius: 'sm',
  autoContrast: true,
  luminanceThreshold: 0.179,
})

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <ErrorBoundary>
      <MantineProvider theme={theme} forceColorScheme="dark">
        <App />
      </MantineProvider>
    </ErrorBoundary>
  </StrictMode>,
)
