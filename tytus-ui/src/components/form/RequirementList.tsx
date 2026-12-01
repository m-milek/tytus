import { preview__IconIndicator as IconIndicator } from '@carbon/react'

import './RequirementList.scss'

export interface Requirement {
  label: string
  isMet: boolean
}

export function RequirementList({
  requirements,
}: {
  requirements: Requirement[]
}) {
  return (
    <ul className="requirement-list" aria-live="polite">
      {requirements.map((requirement) => (
        <li key={requirement.label}>
          <IconIndicator
            kind={requirement.isMet ? 'succeeded' : 'not-started'}
            label={requirement.label}
            size={16}
          />
        </li>
      ))}
    </ul>
  )
}
