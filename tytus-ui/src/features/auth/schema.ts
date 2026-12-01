import { z } from 'zod'

export const MIN_PASSPHRASE_LENGTH = 15
const MAX_PASSPHRASE_LENGTH = 1024

function countCharacters(passphrase: string): number {
  return [...passphrase.normalize('NFC')].length
}

const newPassphraseSchema = z
  .object({
    passphrase: z
      .string()
      .refine(
        (passphrase) => countCharacters(passphrase) >= MIN_PASSPHRASE_LENGTH,
        `Use at least ${MIN_PASSPHRASE_LENGTH} characters`,
      )
      .refine(
        (passphrase) => countCharacters(passphrase) <= MAX_PASSPHRASE_LENGTH,
        `Use at most ${MAX_PASSPHRASE_LENGTH} characters`,
      ),
    confirmation: z.string(),
  })
  .refine(
    (newPassphrase) => newPassphrase.passphrase === newPassphrase.confirmation,
    'The passphrases do not match',
  )

export function validateNewPassphrase(
  passphrase: string,
  confirmation: string,
): string | undefined {
  const validationResult = newPassphraseSchema.safeParse({
    passphrase,
    confirmation,
  })
  return validationResult.success
    ? undefined
    : validationResult.error.issues[0]?.message
}
