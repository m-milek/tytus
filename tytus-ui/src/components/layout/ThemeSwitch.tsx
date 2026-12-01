import { useEffect, useState } from 'react'
import { HeaderGlobalAction } from '@carbon/react'
import { Asleep, Light } from '@carbon/icons-react'

type Theme = 'white' | 'g100'

const STORAGE_KEY = 'theme'

function getInitialTheme(): Theme {
  const stored = localStorage.getItem(STORAGE_KEY)
  if (stored === 'white' || stored === 'g100') return stored
  return window.matchMedia('(prefers-color-scheme: dark)').matches
    ? 'g100'
    : 'white'
}

export function ThemeSwitch() {
  const [theme, setTheme] = useState<Theme>(getInitialTheme)

  useEffect(() => {
    document.documentElement.dataset.carbonTheme = theme
    localStorage.setItem(STORAGE_KEY, theme)
  }, [theme])

  const isDark = theme === 'g100'

  return (
    <HeaderGlobalAction
      aria-label={isDark ? 'Switch to light theme' : 'Switch to dark theme'}
      tooltipAlignment="end"
      onClick={() => setTheme(isDark ? 'white' : 'g100')}
    >
      {isDark ? <Light size={20} /> : <Asleep size={20} />}
    </HeaderGlobalAction>
  )
}
