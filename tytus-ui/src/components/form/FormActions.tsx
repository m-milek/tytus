import type { ReactNode } from 'react'
import './FormActions.scss'

export function FormActions({ children }: { children: ReactNode }) {
  return <div className="form-actions">{children}</div>
}
