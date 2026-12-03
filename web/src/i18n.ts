import i18n from 'i18next'
import LanguageDetector from 'i18next-browser-languagedetector'
import { initReactI18next } from 'react-i18next'
import enApp from './locales/en/app.json'
import enGame from './locales/en/game.json'
import plApp from './locales/pl/app.json'
import plGame from './locales/pl/game.json'
import plAppUrl from './locales/pl/app.json?url&no-inline'
import plGameUrl from './locales/pl/game.json?url&no-inline'
import { fetchLocalePair, requestsPolish } from './localeLoader'

/** @public Used by the i18next type augmentation. */
export const en = { app: enApp, game: enGame }
const testPolish = import.meta.env.MODE === 'test' ? { app: plApp, game: plGame } : null
export const resources = { en: { translation: en }, pl: { translation: testPolish ?? { ...en } } }

void i18n.use(LanguageDetector).use(initReactI18next).init({
  resources: testPolish ? resources : { en: resources.en },
  fallbackLng: 'en',
  supportedLngs: ['en', 'pl'],
  nonExplicitSupportedLngs: true,
  interpolation: { escapeValue: false },
  detection: { order: ['localStorage', 'navigator'], caches: ['localStorage'], lookupLocalStorage: 'grenadiers.lang' },
})

function syncDocumentLanguage(): void {
  document.documentElement.lang = i18n.resolvedLanguage ?? 'en'
}

syncDocumentLanguage()
i18n.on('languageChanged', syncDocumentLanguage)

let polishLoaded = Boolean(testPolish)
let polishLoading: Promise<boolean> | null = null
async function loadPolishLocale(): Promise<boolean> {
  if (polishLoaded) return true
  if (polishLoading) return polishLoading
  polishLoading = fetchLocalePair(plAppUrl, plGameUrl, en).then(async (loaded) => {
    if (!loaded) return false
    Object.assign(resources.pl.translation, loaded)
    i18n.addResourceBundle('pl', 'translation', loaded, true, true)
    polishLoaded = true
    if (requestsPolish(i18n.language)) await i18n.changeLanguage('pl')
    return true
  }).catch(() => false).finally(() => { polishLoading = null })
  return polishLoading
}

let requestedLanguage = i18n.resolvedLanguage ?? 'en'
export async function changeAppLanguage(language: string,
  loadPolish: () => Promise<boolean> = loadPolishLocale): Promise<void> {
  requestedLanguage = language
  if (language === 'pl') await loadPolish()
  if (requestedLanguage === language) await i18n.changeLanguage(language)
}

void loadPolishLocale().catch(() => undefined)

export default i18n
