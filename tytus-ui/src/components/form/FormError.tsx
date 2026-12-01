import { InlineNotification } from '@carbon/react'

export function FormError({ message }: { message?: string }) {
  if (!message) {
    return null
  }
  return (
    <InlineNotification
      kind="error"
      title="Error"
      subtitle={message}
      lowContrast
      hideCloseButton
    />
  )
}
